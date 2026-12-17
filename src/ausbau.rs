//! PLAN-Maße in m. Konstruktion nach dem IFC-Export, Schwenkfläche nach Item::leaf.
use super::*;
use crate::plan::Pt;

struct Frame<'a> {
    token: &'a str,
    base: Pt,
    axis: [f64; 2],
    z: f64,
}
impl Frame<'_> {
    fn world(&self, [x, y, z]: V) -> V {
        let [u, v] = self.axis;
        [
            self.base.x + x * u - y * v,
            self.base.y + x * v + y * u,
            z + self.z,
        ]
        .map(|n| 1000. * n)
    }
    fn block(&self, kind: &str, part: &str, lo: V, hi: V) -> Body {
        let mut b = Body {
            id: self.token.into(),
            kind: kind.into(),
            part: part.into(),
            lo,
            hi,
            open: false,
            mesh: Default::default(),
        };
        if self.axis.contains(&0.) {
            let (a, c) = (self.world(lo), self.world(hi));
            b.lo = std::array::from_fn(|i| a[i].min(c[i]));
            b.hi = std::array::from_fn(|i| a[i].max(c[i]));
        } else {
            b = crate::geometrie::body(
                self.token.into(),
                kind.into(),
                crate::geometrie::faces(&b)
                    .into_iter()
                    .map(|t| t.map(|p| self.world(p)))
                    .collect(),
            );
            b.part = part.into();
        }
        b
    }
    // Beide Profile sind konvex. Der Fächer enthält keine Hüllbox im freien Raum.
    fn prism(&self, kind: &str, part: &str, ring: &[[V; 2]]) -> R<Body> {
        let mut faces = Vec::new();
        for (i, (a, b)) in ring.iter().zip(ring.iter().cycle().skip(1)).enumerate() {
            faces.extend([[a[0], b[0], b[1]], [a[0], b[1], a[1]]]);
            if i > 0 && i + 1 < ring.len() {
                faces.extend([[ring[0][0], b[0], a[0]], [ring[0][1], a[1], b[1]]]);
            }
        }
        let mut b = crate::geometrie::body(
            self.token.into(),
            kind.into(),
            faces
                .into_iter()
                .map(|t| t.map(|p| self.world(p)))
                .collect(),
        );
        b.part = part.into();
        if !valid(&b) || !crate::geometrie::closed(&b.mesh) {
            return Err(format!("{} · {part} nicht geschlossen", self.token));
        }
        Ok(b)
    }
}
pub(super) fn stairs(p: &Plan, token: &str, z: f64, top: f64) -> R<Vec<Body>> {
    let s = p.bau.stairs.get(token).ok_or("Treppenbezug fehlt")?;
    let (x, y) = (s.end.x - s.start.x, s.end.y - s.start.y);
    let len = x.hypot(y);
    let f = Frame {
        token,
        base: s.start,
        axis: [x / len, y / len],
        z,
    };
    let height = top - z;
    let rise = height / s.rises as f64;
    let run = len / (s.rises - 1) as f64;
    if !(0.03..=1.5).contains(&rise)
        || p.bau.clear[s.lower].is_some_and(|c| c <= rise * s.covered as f64)
    {
        return Err(format!("{token} · Geschossbezug und Treppenöffnung prüfen"));
    }
    let half = (s.width - 0.09) / 2.;
    let timber = 0.04_f64.min(rise * 0.48);
    let mut parts = vec![];
    for j in 0..s.rises - 1 {
        let x = run * j as f64;
        let h = rise * j as f64;
        parts.push(f.block(
            "STAIR",
            &format!("Trittstufe {}", j + 1),
            [x, -half, h + rise - timber],
            [x + run, half, h + rise],
        ));
        parts.push(f.block(
            "STAIR",
            &format!("Setzstufe {}", j + 1),
            [x, -half, h],
            [x + 0.02, half, h + rise - timber],
        ));
    }
    parts.push(f.block(
        "STAIR",
        "Austritt",
        [len - 0.02, -half, height - rise],
        [len, half, height],
    ));
    let toe = 0.10 * run / rise;
    let mut profile = vec![(0., 0.)];
    if toe < len - 1e-8 {
        profile.push((toe, 0.))
    }
    profile.extend([
        (len, (height - rise - 0.10).max(0.)),
        (len, height),
        (0., rise),
    ]);
    for (name, y) in [
        ("Wange A", s.width / 2.),
        ("Wange B", -s.width / 2. + 0.045),
    ] {
        let ring = profile
            .iter()
            .map(|&(x, h)| [[x, y, h], [x, y - 0.045, h]])
            .collect::<Vec<_>>();
        parts.push(f.prism("STAIR", name, &ring)?);
    }
    Ok(parts)
}

pub(super) fn door(
    p: &Plan,
    w: &crate::plan::Bauteil,
    token: &str,
    z: f64,
    [a, b, c, d]: [f64; 4],
) -> R<Vec<Body>> {
    let &(reversed, back) = p.bau.doors.get(token).ok_or("Türanschlag fehlt")?;
    let len = w.laenge();
    let (u, v) = ((w.b.x - w.a.x) / len, (w.b.y - w.a.y) / len);
    let hinge = if reversed { b } else { a };
    let axis = if reversed { [-u, -v] } else { [u, v] };
    let f = Frame {
        token,
        base: Pt {
            x: w.a.x + u * hinge,
            y: w.a.y + v * hinge,
        },
        axis,
        z: z + c,
    };
    let (width, h) = (b - a, d - c);
    let rim = 0.065_f64.min(width * 0.2).min(h * 0.19);
    let t = w.dicke.min(0.11) / 2.;
    let leaf = t.min(0.024);
    let mut out = vec![
        f.block("DOORFRAME", "Zarge · Bandseite", [0., -t, 0.], [rim, t, h]),
        f.block(
            "DOORFRAME",
            "Zarge · Schlossseite",
            [width - rim, -t, 0.],
            [width, t, h],
        ),
        f.block(
            "DOORFRAME",
            "Zarge · oben",
            [rim, -t, h - rim],
            [width - rim, t, h],
        ),
        f.block(
            "DOORLEAF",
            "Türblatt · geschlossen",
            [rim, -leaf, 0.],
            [width - rim, leaf, h - rim],
        ),
    ];
    // CAD-Viertelkreis mit maximal 0,1 mm Sehnenabweichung bei üblichen Türmaßen.
    let n = ((std::f64::consts::FRAC_PI_4 / (1. - 0.0001 / width).clamp(0., 1.).acos()).ceil()
        as usize)
        .clamp(12, 512);
    let sign = if back { -1. } else { 1. };
    let pair = |x, y| [[x, y, 0.], [x, y, h - rim]];
    let mut ring = vec![pair(0., 0.)];
    for i in 0..=n {
        let (s, c) = (std::f64::consts::FRAC_PI_2 * i as f64 / n as f64).sin_cos();
        ring.push(pair(c * width, sign * s * width));
    }
    out.push(f.prism("DOORSWING", "Tür · Schwenkbereich 90°", &ring)?);
    Ok(out)
}
