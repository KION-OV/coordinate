//! Millimeter, XYZ, Z nach oben. Der Baum schränkt nur die Kandidaten ein.
use crate::koord::{Body, V};
use glam::DVec3 as P;
use std::collections::BTreeMap;
pub type Face = [V; 3];
type T = [P; 3];
const EPS: f64 = 1e-6;
pub fn body(id: String, kind: String, faces: Vec<Face>) -> Body {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in faces.iter().flatten() {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i])
        }
    }
    Body {
        part: String::new(),
        open: false,
        id,
        kind,
        lo,
        hi,
        mesh: faces.into(),
    }
}
pub fn faces(b: &Body) -> Vec<Face> {
    if !b.mesh.is_empty() {
        return b.mesh.to_vec();
    }
    let p = |i: usize| std::array::from_fn(|j| if i & (1 << j) == 0 { b.lo[j] } else { b.hi[j] });
    [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ]
    .into_iter()
    .flat_map(|[a, b, c, d]| [[p(a), p(b), p(c)], [p(a), p(c), p(d)]])
    .collect()
}
pub fn closed(f: &[Face]) -> bool {
    let key = |a: V| a.map(|x| (x * 1000.).round() as i64);
    let mut edges = BTreeMap::new();
    for t in f {
        for i in 0..3 {
            let (a, b) = (key(t[i]), key(t[(i + 1) % 3]));
            if a != b {
                *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1
            }
        }
    }
    !edges.is_empty() && edges.values().all(|n| *n == 2)
}
fn segments([a, b, c]: T) -> [(P, P); 3] {
    [(a, b), (b, c), (c, a)]
}
fn project(p: P, a: P, b: P) -> P {
    let d = b - a;
    a + d * ((p - a).dot(d) / d.length_squared().max(1e-30)).clamp(0., 1.)
}
fn triangle(p: P, t: T) -> P {
    let [a, b, c] = t;
    let n = (b - a).cross(c - a);
    if n.length_squared() > 1e-24
        && segments(t)
            .iter()
            .all(|&(u, v)| (v - u).cross(p - u).dot(n) >= 0.)
    {
        return p - n * (p - a).dot(n) / n.length_squared();
    }
    segments(t)
        .map(|(a, b)| project(p, a, b))
        .into_iter()
        .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        .unwrap()
}
fn ray(p: P, d: P, [a, b, c]: T) -> Option<f64> {
    let e = b - a;
    let f = c - a;
    let h = d.cross(f);
    let det = e.dot(h);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = p - a;
    let u = s.dot(h) / det;
    let q = s.cross(e);
    let v = d.dot(q) / det;
    if u < -1e-10 || v < -1e-10 || u + v > 1. + 1e-10 {
        return None;
    }
    Some(f.dot(q) / det)
}
struct Tree {
    lo: P,
    hi: P,
    leaves: Vec<T>,
    children: Option<Box<[Tree; 2]>>,
}
impl Tree {
    fn new(mut a: Vec<T>) -> Self {
        let mut lo = P::splat(f64::INFINITY);
        let mut hi = -lo;
        for &v in a.iter().flatten() {
            lo = lo.min(v);
            hi = hi.max(v)
        }
        let children = if a.len() > 8 {
            let axis = (hi - lo).max_position();
            let center = |t: &T| t[0][axis] + t[1][axis] + t[2][axis];
            let n = a.len() / 2;
            a.select_nth_unstable_by(n, |x, y| center(x).total_cmp(&center(y)));
            let right = a.split_off(n);
            Some(Box::new([
                Self::new(std::mem::take(&mut a)),
                Self::new(right),
            ]))
        } else {
            None
        };
        Self {
            lo,
            hi,
            leaves: a,
            children,
        }
    }
    fn ray_hits(&self, p: P, d: P, out: &mut Vec<f64>) -> bool {
        let (a, b) = (
            (self.lo - p - P::splat(EPS)) / d,
            (self.hi - p + P::splat(EPS)) / d,
        );
        if a.min(b).max_element() > a.max(b).min_element().min(f64::MAX)
            || a.max(b).min_element() < 0.
        {
            return false;
        }
        if let Some(c) = &self.children {
            return c[0].ray_hits(p, d, out) || c[1].ray_hits(p, d, out);
        }
        for &t in &self.leaves {
            if triangle(p, t).distance_squared(p) <= EPS * EPS {
                return true;
            }
            if let Some(r) = ray(p, d, t) {
                if r > EPS {
                    out.push(r)
                }
            }
        }
        false
    }
    fn contains(&self, p: P) -> bool {
        if p.cmple(self.lo).any() || p.cmpge(self.hi).any() {
            return false;
        }
        let mut hits = vec![];
        if self.ray_hits(p, P::new(1., 0.387147, 0.217893), &mut hits) {
            return false;
        }
        hits.sort_by(f64::total_cmp);
        hits.dedup_by(|a, b| (*a - *b).abs() < EPS);
        hits.len() % 2 == 1
    }
    fn pair(&self, b: &Tree, best: &mut Best) {
        let lower = (self.lo - b.hi)
            .max(b.lo - self.hi)
            .max(P::ZERO)
            .length_squared();
        if best.cross || lower > best.d2 {
            return;
        }
        if let Some(c) = &self.children {
            for t in c.iter() {
                t.pair(b, best)
            }
            return;
        }
        if let Some(c) = &b.children {
            for t in c.iter() {
                self.pair(t, best)
            }
            return;
        }
        for &x in &self.leaves {
            for &y in &b.leaves {
                for (s, t) in [(x, y), (y, x)] {
                    for (p, q) in segments(s) {
                        let d = q - p;
                        if let Some(r) = ray(p, d, t).filter(|r| (0.0..=1.0).contains(r)) {
                            let pt = p + d * r;
                            best.update(pt, pt);
                            let offset = d.normalize_or_zero() * 0.0001;
                            if (r > 0. && best.inside(t, pt - offset))
                                || (r < 1. && best.inside(t, pt + offset))
                            {
                                best.cross = true;
                                best.point = pt;
                                return;
                            }
                        }
                        best.update(p, triangle(p, t));
                    }
                }
                for (p, q) in segments(x) {
                    for (u, v) in segments(y) {
                        let (a, b) = (q - p, v - u);
                        let w = a.cross(b);
                        let n = w.length_squared();
                        if n < 1e-20 {
                            continue;
                        }
                        let r = (u - p).cross(b).dot(w) / n;
                        let s = (u - p).cross(a).dot(w) / n;
                        if (0.0..=1.0).contains(&r) && (0.0..=1.0).contains(&s) {
                            best.update(p + a * r, u + b * s)
                        }
                    }
                }
            }
        }
    }
}
struct Best<'a> {
    d2: f64,
    point: P,
    cross: bool,
    surfaces: bool,
    a: &'a Tree,
    b: &'a Tree,
}
impl Best<'_> {
    fn update(&mut self, a: P, b: P) {
        let d = a.distance_squared(b);
        if d < self.d2 {
            self.d2 = d;
            self.point = (a + b) * 0.5
        }
    }
    fn inside(&self, t: T, p: P) -> bool {
        if self.surfaces {
            return false;
        }
        let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero() * 0.00001;
        [p + n, p - n]
            .into_iter()
            .any(|q| self.a.contains(q) && self.b.contains(q))
    }
}
pub fn measure(a: &Body, b: &Body) -> (V, f64) {
    let tris = |s: &Body| {
        faces(s)
            .into_iter()
            .map(|t| t.map(P::from_array))
            .collect::<Vec<_>>()
    };
    let (x, y) = (tris(a), tris(b));
    let (l, r) = (Tree::new(x.clone()), Tree::new(y.clone()));
    let mut best = Best {
        d2: f64::INFINITY,
        point: P::ZERO,
        cross: false,
        a: &l,
        b: &r,
        surfaces: a.open || b.open,
    };
    l.pair(&r, &mut best);
    if best.surfaces {
        if !a.open && y.iter().flatten().any(|&v| l.contains(v))
            || !b.open && x.iter().flatten().any(|&v| r.contains(v))
        {
            return (best.point.to_array(), 0.);
        }
        return (best.point.to_array(), best.d2.sqrt());
    }
    // Überdeckung ist für allgemeine Netze ein Volumenbefund ohne erfundene Eindringtiefe.
    if !best.cross {
        'outer: for (set, other) in [(&x, &r), (&y, &l)] {
            for &t in set {
                if other.contains(t[0]) {
                    best.cross = true;
                    best.point = t[0];
                    break 'outer;
                }
                let p = (t[0] + t[1] + t[2]) / 3.;
                if best.inside(t, p) {
                    best.cross = true;
                    best.point = p;
                    break 'outer;
                }
            }
        }
    }
    (
        best.point.to_array(),
        if best.cross { -EPS } else { best.d2.sqrt() },
    )
}

// Zusammenhängende Schalen unabhängig von der Dreiecksreihenfolge bilden.
// Eingeschlossene Schalen verbleiben am äußeren Netz (Hohlräume).
pub fn components(id: &str, kind: &str, mut triangles: Vec<Face>) -> (Vec<Body>, usize) {
    let before = triangles.len();
    triangles.retain(|f| {
        let [a, b, c] = f.map(P::from_array);
        a.is_finite()
            && b.is_finite()
            && c.is_finite()
            && (b - a).cross(c - a).length_squared() > 1e-20
    });
    let ignored = before - triangles.len();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i]
        }
        i
    }
    let mut parent: Vec<usize> = (0..triangles.len()).collect();
    let mut vertices = std::collections::HashMap::new();
    for (i, t) in triangles.iter().enumerate() {
        for p in t {
            let key = p.map(|x| (x * 1000.).round() as i64);
            if let Some(j) = vertices.insert(key, i) {
                let a = root(&mut parent, i);
                let b = root(&mut parent, j);
                parent[a.max(b)] = a.min(b)
            }
        }
    }
    let mut parts = BTreeMap::<usize, Vec<Face>>::new();
    for (i, t) in triangles.into_iter().enumerate() {
        parts.entry(root(&mut parent, i)).or_default().push(t)
    }
    let mut bodies = vec![];
    for (_, mut f) in parts {
        f.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let mut b = body(id.into(), kind.into(), f);
        b.open = !closed(&b.mesh);
        bodies.push(b)
    }
    bodies.sort_by(|a, b| {
        let v = |m: &Body| P::from_array(m.hi).distance_squared(P::from_array(m.lo));
        v(b).total_cmp(&v(a)).then(a.lo.partial_cmp(&b.lo).unwrap())
    });
    let mut out: Vec<Body> = vec![];
    for b in bodies {
        if !b.open {
            if let Some(outer) = out
                .iter_mut()
                .find(|o| !o.open && (0..3).all(|k| o.lo[k] < b.lo[k] && o.hi[k] > b.hi[k]))
            {
                std::sync::Arc::make_mut(&mut outer.mesh).extend_from_slice(&b.mesh);
                continue;
            }
        }
        out.push(b)
    }
    (out, ignored)
}
