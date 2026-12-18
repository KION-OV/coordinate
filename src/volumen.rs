//! Freie PLAN-Platten, First und Podesttreppen. Koordinaten in Metern.
use super::*;
#[path = "abschluss.rs"]
mod abschluss;
pub(super) use abschluss::Tie;
#[path = "fundament.rs"]
mod fundament;
use crate::plan::Pt;
use lieferung::Form;
#[derive(Clone, Default, Deserialize)]
pub(crate) struct Volumes {
    #[serde(default)]
    pub bodies: Vec<Free>,
    #[serde(default)]
    pub turns: Vec<Turn>,
    #[serde(default)]
    pub footings: fundament::Set,
    #[serde(default)]
    pub furniture: Vec<Piece>,
    #[serde(skip)]
    pub ceilings: Vec<Decke>,
    #[serde(default)]
    pub forms: BTreeMap<u32, Value>,
    #[serde(flatten)]
    additional: BTreeMap<String, Value>,
}
#[path = "moebel.rs"]
mod moebel;
pub(crate) use moebel::Piece;
#[path = "dachausbau.rs"]
mod dachausbau;
#[path = "dachmasse.rs"]
mod dachmasse;
pub(super) use dachmasse::Detail;
#[path = "decke.rs"]
mod decke;
pub(crate) use decke::Decke;
#[derive(Clone, Deserialize)]
pub(crate) struct Free {
    pub id: String,
    pub label: String,
    kind: String,
    level: Option<String>,
    z: Option<f64>,
    depth: Option<f64>,
    wall: Option<f64>,
    clear: Option<f64>,
    #[serde(default)]
    ring: Vec<Pt>,
    #[serde(default)]
    cuts: Vec<Cut>,
    pitch: Option<f64>,
    angle: Option<f64>,
    ridge: Option<f64>,
    gable: Option<f64>,
}
#[derive(Clone, Deserialize)]
struct Cut {
    id: String,
    lo: Pt,
    hi: Pt,
}
#[derive(Clone, Deserialize)]
pub(crate) struct Turn {
    pub id: String,
    form: String,
    host: String,
    base: Option<String>,
    cut: String,
    start_z: f64,
    pivot: Pt,
    direction: usize,
    right: bool,
    width: f64,
    count: usize,
    first: usize,
    going: f64,
    landing: f64,
    gap: f64,
    pub guard: Guard,
}
#[derive(Clone, Deserialize)]
pub(crate) struct Guard {
    pub id: String,
    height: f64,
    pub enabled: bool,
}
impl Volumes {
    pub(crate) fn identities<'a>(&self, ids: impl Iterator<Item = &'a str>) -> R<()> {
        let mut keys: HashSet<String> = ids.map(str::to_owned).collect();
        for id in self
            .bodies
            .iter()
            .flat_map(|b| std::iter::once(&b.id).chain(b.cuts.iter().map(|c| &c.id)))
            .chain(self.turns.iter().flat_map(|t| [&t.id, &t.guard.id]))
            .chain(self.footings.items.iter().map(|f| &f.id))
            .chain(self.furniture.iter().map(|f| &f.id))
        {
            if id.trim().is_empty() || !keys.insert(id.clone()) {
                return Err(format!("Doppelte oder fehlende PLAN-Kennung · {id}"));
            }
        }
        Ok(())
    }
    pub(super) fn add(&self, p: &Plan, form: &Form, m: &mut Model) -> R<()> {
        let mut levels = BTreeMap::new();
        if self.bodies.iter().filter(|b| b.gable.is_some()).count() > 1 {
            return Err("Mehrere Dachabschlüsse an derselben Dachplatte".into());
        }
        for item in &self.furniture {
            match item.geometry(p, form) {
                Ok(parts) => m.bodies.extend(parts),
                Err(e) => m
                    .skipped
                    .push(format!("{} · Möbel ungeprüft · {e}", item.id)),
            }
        }
        for d in &self.ceilings {
            match d.geometry(p, form) {
                Ok(parts) => m.bodies.extend(parts),
                Err(e) => m
                    .skipped
                    .push(format!("{} · BIM-12 ungeprüft · {e}", d.key)),
            }
        }
        for id in self.forms.keys() {
            if !p
                .teile
                .iter()
                .any(|w| w.art == "Wand" && w.local == Some(*id))
            {
                m.skipped
                    .push(format!("BIM-10 · Wand #{id} fehlt, Profil ungeprüft"));
            }
        }
        for (kind, value) in &self.additional {
            if kind == "fit" {
                dachausbau::add(self, p, form, m, value);
            } else if !value.is_null() && value != &json!([]) && value != &json!({}) {
                m.skipped.push(format!(
                    "PLAN · {kind} · zusätzliche Geometrie nicht ausgewertet"
                ))
            }
        }
        for b in &self.bodies {
            if b.kind == "basement" && (b.level.is_some() || b.z.is_some_and(|z| z >= 0.)) {
                return Err(format!(
                    "{} · Freier Keller benötigt negative Projektkote ohne Geschossbezug",
                    b.id
                ));
            }
            if b.gable.is_some()
                && (b.kind != "roof"
                    || b.level.is_none()
                    || b.level.as_ref() != p.bau.storeys.last().and_then(|v| v.as_ref()))
            {
                return Err(format!(
                    "{} · Giebel muss zum Satteldach am obersten Geschoss gehören",
                    b.id
                ));
            }
            let Some(offset) = b.z else {
                m.skipped
                    .push(format!("{} · Höhenkote fehlt, ungeprüft", b.id));
                continue;
            };
            if b.depth.is_none()
                || b.ring.len() < 3
                || b.kind == "roof" && (b.ridge.is_none() || b.angle.is_none() || b.pitch.is_none())
            {
                m.skipped.push(format!(
                    "{} · Dicke, Umriss oder Dachparameter unvollständig, ungeprüft",
                    b.id
                ));
                continue;
            }
            let z = if let Some(token) = &b.level {
                let i = p
                    .bau
                    .storeys
                    .iter()
                    .position(|v| v.as_ref() == Some(token))
                    .ok_or_else(|| format!("{} · Geschossbezug fehlt", b.id))?;
                let Some(base) = form.elevation(p, i)? else {
                    m.skipped.push(format!("{} · Höhe offen", b.id));
                    continue;
                };
                base + offset
            } else {
                offset
            };
            if !matches!(b.kind.as_str(), "slab" | "basement" | "roof") {
                m.skipped.push(format!("{} · Baukörperart unbekannt", b.id));
                continue;
            }
            if b.kind == "roof"
                && (!b.pitch.is_some_and(|v| (1.0..=80.).contains(&v))
                    || !b.angle.is_some_and(|v| (0.0..=180.).contains(&v))
                    || !b.ridge.is_some_and(|v| (0.0..=0.95).contains(&v)))
            {
                return Err(format!("{} · Ungültige Dachparameter", b.id));
            }
            if b.kind != "roof" {
                levels.insert(b.id.as_str(), z);
            }
            let detail = |e: String| format!("{} · {} · {e}", b.id, b.label);
            abschluss::validate_outline(b).map_err(detail)?;
            let mut solid = b.solid(z)?;
            if b.kind == "roof" {
                let origin = if form.details.contains_key(&format!("roof/{}", b.id)) {
                    "lokal"
                } else {
                    "PLAN"
                };
                solid.part = format!(
                    "{} · Dachdicke {:.2} mm ({origin}) · {} Ausschnitte",
                    b.label,
                    b.depth.unwrap() * 1000.,
                    b.cuts.len()
                );
            }
            m.bodies.push(solid);
            if b.kind == "basement" {
                match (b.wall, b.clear) {
                    (Some(w), Some(h)) => m
                        .bodies
                        .push(abschluss::basement(b, z, w, h).map_err(detail)?),
                    _ => m.skipped.push(detail(
                        "Kellerwand ungeprüft, Wandstärke oder lichte Höhe fehlt".into(),
                    )),
                }
            }
            if let Some(t) = b.gable {
                if let Some(plate) = p.bau.layers.iter().find(|l| l.roof) {
                    let base = form.elevation(p, plate.level)?.ok_or("Dachbezug fehlt")?;
                    m.bodies.push(
                        abschluss::gable(
                            b,
                            z,
                            t,
                            &plate.rings[0],
                            base + plate.bottom,
                            base + plate.top,
                        )
                        .map_err(detail)?,
                    )
                } else {
                    m.skipped
                        .push(detail("Giebel ungeprüft, oberste Dachplatte fehlt".into()))
                }
            }
        }
        self.footings.add(p, form, m)?;
        let mut used = HashSet::new();
        for t in &self.turns {
            let host = self
                .bodies
                .iter()
                .find(|b| b.id == t.host && b.kind == "slab")
                .ok_or("Podesttreppe ohne Austrittsplatte")?;
            let cut = host
                .cuts
                .iter()
                .find(|c| c.id == t.cut && used.insert(&c.id))
                .ok_or("Treppenöffnung fehlt oder ist doppelt belegt")?;
            let base = match &t.base {
                Some(id) => levels.get(id.as_str()).copied(),
                None => Some(t.start_z),
            };
            let (Some(low), Some(&high)) = (base, levels.get(t.host.as_str())) else {
                m.skipped
                    .push(format!("{} {} · Treppenbezug ungeprüft", t.id, t.guard.id));
                continue;
            };
            t.layout(low, high, cut, m)?;
        }
        Ok(())
    }
}
fn edge(a: V, b: V, t: f64) -> V {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}
impl Free {
    fn solid(&self, z: f64) -> R<Body> {
        let error = || format!("{} · Profil, First oder Öffnung ungültig", self.id);
        let roof = self.kind == "roof";
        let thickness = self.depth.ok_or_else(error)?;
        if self.ring.len() < 3 || !(0.02..=3.).contains(&thickness) {
            return Err(error());
        }
        let (angle, pitch, ridge) = if roof {
            (
                self.angle.ok_or_else(error)?,
                self.pitch
                    .filter(|a| (0.0..89.).contains(a))
                    .ok_or_else(error)?,
                self.ridge
                    .filter(|r| (0.0..=1.).contains(r))
                    .ok_or_else(error)?,
            )
        } else {
            (0., 0., 0.)
        };
        let (s, c) = angle.to_radians().sin_cos();
        let proj = |p: Pt| c * p.y - s * p.x;
        let (lo, hi) = self
            .ring
            .iter()
            .map(|p| proj(*p))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                (a.min(v), b.max(v))
            });
        let center = lo + (hi - lo) * ridge;
        let slope = pitch.to_radians().tan();
        let peak = z + slope * (center - lo).max(hi - center);
        let depth = thickness / pitch.to_radians().cos();
        let mut rings = vec![self.ring.clone()];
        for cut in &self.cuts {
            let (a, b) = (cut.lo, cut.hi);
            if a.x >= b.x || a.y >= b.y {
                return Err(error());
            }
            rings.push(vec![a, Pt { x: b.x, y: a.y }, b, Pt { x: a.x, y: b.y }]);
        }
        let mut coords = vec![];
        let mut holes = vec![];
        let mut faces = vec![];
        let local = |p: Pt| [p.x, p.y, if roof { proj(p) - center } else { 0. }];
        let world = |p: V, d: f64| {
            [
                p[0] * 1000.,
                p[1] * 1000.,
                (peak - p[2].abs() * slope - d) * 1000.,
            ]
        };
        let cross = |a: V, b: V| a[2] * b[2] < 0. && a[2].abs().min(b[2].abs()) > 1e-9;
        let mid = |a: V, b: V| edge(a, b, a[2] / (a[2] - b[2]));
        let mut expected = 0.;
        for (i, ring) in rings.iter().enumerate() {
            if i > 0 {
                holes.push(coords.len() / 2)
            }
            let mut area = 0.;
            for (&p, &q) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                coords.extend([p.x, p.y]);
                area += p.x * q.y - q.x * p.y;
                let (a, b) = (local(p), local(q));
                let mut side = |a, b| {
                    let (u, v, x, y) =
                        (world(a, 0.), world(b, 0.), world(a, depth), world(b, depth));
                    faces.extend([[u, x, y], [u, y, v]]);
                };
                if cross(a, b) {
                    let m = mid(a, b);
                    side(a, m);
                    side(m, b)
                } else {
                    side(a, b)
                }
            }
            expected += if i == 0 { area.abs() } else { -area.abs() };
        }
        let mut actual = 0.;
        for tri in earcutr::earcut(&coords, &holes, 2)
            .map_err(|_| error())?
            .chunks_exact(3)
        {
            let t = [tri[0], tri[1], tri[2]].map(|i| {
                local(Pt {
                    x: coords[2 * i],
                    y: coords[2 * i + 1],
                })
            });
            let [a, b, c] = t;
            actual += ((a[0] - b[0]) * (c[1] - b[1]) - (a[1] - b[1]) * (c[0] - b[0])).abs();
            for sign in [1., -1.] {
                let mut polygon = vec![];
                for i in 0..3 {
                    let (a, b) = (t[i], t[(i + 1) % 3]);
                    if a[2] * sign >= -1e-9 {
                        polygon.push(a)
                    }
                    if cross(a, b) {
                        polygon.push(mid(a, b))
                    }
                }
                for i in 2..polygon.len() {
                    let [a, b, c] = [polygon[0], polygon[i - 1], polygon[i]];
                    faces.extend([
                        [world(a, 0.), world(b, 0.), world(c, 0.)],
                        [world(c, depth), world(b, depth), world(a, depth)],
                    ]);
                }
                if !roof {
                    break;
                }
            }
        }
        if expected <= 0.
            || (actual - expected).abs() > 1e-7 * expected
            || !crate::geometrie::closed(&faces)
        {
            return Err(error());
        }
        let mut body = crate::geometrie::body(
            self.id.clone(),
            if roof {
                "ROOF"
            } else if self.kind == "basement" {
                "BASEMENTSLAB"
            } else {
                "FREEPLATE"
            }
            .into(),
            faces,
        );
        body.part = if self.kind == "basement" {
            format!("Kellerplatte · {}", self.label)
        } else {
            self.label.clone()
        };
        Ok(body)
    }
}

// Vertikaler Rechteckquerschnitt entlang einer beliebigen Grundrissachse.
// Endpunkte liegen mittig auf der Oberkante.
pub(super) fn beam(
    id: &str,
    kind: &str,
    part: String,
    a: V,
    b: V,
    width: f64,
    depth: f64,
    extension: f64,
) -> R<Body> {
    let [dx, dy, _] = sub(b, a);
    let len = dx.hypot(dy);
    if len < 0.001 || width < 0.001 || depth < 0.001 {
        return Err("Länge, Breite und Höhe müssen mindestens 1 mm betragen.".into());
    }
    let mut body = block(
        id,
        kind,
        part,
        [0., -width / 2., -depth],
        [len + extension * 2., width / 2., 0.],
    );
    let at = |[x, y, z]: V| {
        let x = x / 1000.;
        let y = y / 1000.;
        [
            (a[0] + ((x - extension) * dx - y * dy) / len) * 1000.,
            (a[1] + ((x - extension) * dy + y * dx) / len) * 1000.,
            (a[2] + x / (len + extension * 2.) * (b[2] - a[2])) * 1000. + z,
        ]
    };
    if (dx == 0. || dy == 0.) && a[2] == b[2] {
        let (l, h) = (at(body.lo), at(body.hi));
        body.lo = std::array::from_fn(|i| l[i].min(h[i]));
        body.hi = std::array::from_fn(|i| l[i].max(h[i]));
    } else {
        let mut rotated = crate::geometrie::body(
            id.into(),
            kind.into(),
            crate::geometrie::faces(&body)
                .into_iter()
                .map(|f| f.map(at))
                .collect(),
        );
        rotated.part = body.part;
        body = rotated;
    }
    if !valid(&body) {
        return Err("Ungültige Körpermaße".into());
    }
    Ok(body)
}
pub(super) fn block(id: &str, kind: &str, part: String, lo: V, hi: V) -> Body {
    Body {
        id: id.into(),
        kind: kind.into(),
        part,
        lo: lo.map(|x| x * 1000.),
        hi: hi.map(|x| x * 1000.),
        mesh: Default::default(),
        open: false,
    }
}

impl Turn {
    fn layout(&self, low: f64, high: f64, cut: &Cut, m: &mut Model) -> R<()> {
        let l = self.form == "L";
        if (!l && self.form != "U")
            || self.direction > 3
            || !(6..=60).contains(&self.count)
            || !(3..=self.count - 3).contains(&self.first)
            || !(0.4..=3.).contains(&self.width)
            || !(0.11..=0.6).contains(&self.going)
            || !(self.width..=4.).contains(&self.landing)
            || !(0.0..=2.).contains(&self.gap)
            || !(0.5..=12.).contains(&(high - low))
            || self.guard.enabled && !(0.3..=2.).contains(&self.guard.height)
        {
            return Err(format!("{} · Ungültige Podesttreppe", self.id));
        }
        let at = |x: f64, y: f64| {
            let [u, v, _] = rot(
                [x, if self.right { y } else { -y }, 0.],
                self.direction as i32,
            );
            Pt {
                x: self.pivot.x + u,
                y: self.pivot.y + v,
            }
        };
        let w = self.width / 2.;
        let g = self.going;
        let mid = self.width + self.gap;
        let a = (self.first - 1) as f64 * g;
        let c = (self.count - self.first - 1) as f64 * g;
        let rise = (high - low) / self.count as f64;
        let z = |i: usize| low + rise * i as f64;
        let extent = if l { w } else { mid + w };
        let (u, v) = if l {
            (-a - 0.05, w + c)
        } else {
            (-c, extent + 0.05)
        };
        let (x, y) = (at(u, -w - 0.05), at(self.landing + 0.05, v));
        if [
            x.x.min(y.x) - cut.lo.x,
            x.y.min(y.y) - cut.lo.y,
            x.x.max(y.x) - cut.hi.x,
            x.y.max(y.y) - cut.hi.y,
        ]
        .iter()
        .any(|d| d.abs() > 1e-7)
        {
            return Err(format!(
                "{} · Treppenöffnung stimmt nicht mit der Platte überein",
                self.id
            ));
        }
        let mut step = |i, p: Pt, q: Pt| {
            let (part, d) = if i == self.first {
                ("Podest".to_owned(), 0.16)
            } else {
                (format!("Stufe {i}"), rise + 0.035)
            };
            m.bodies.push(block(
                &self.id,
                "TURNSTAIR",
                part,
                [p.x.min(q.x), p.y.min(q.y), z(i) - d],
                [p.x.max(q.x), p.y.max(q.y), z(i)],
            ));
        };
        for j in 1..self.first {
            let x = (j - 1) as f64 * g - a;
            step(j, at(x, -w), at(x + g, w))
        }
        step(self.first, at(0., -w), at(self.landing, extent));
        for j in 1..self.count - self.first {
            let d = (j - 1) as f64 * g;
            if l {
                step(
                    self.first + j,
                    at(self.landing - self.width, w + d),
                    at(self.landing, w + d + g),
                )
            } else {
                step(self.first + j, at(-d - g, mid - w), at(-d, mid + w))
            }
        }
        if !self.guard.enabled {
            return Ok(());
        }
        let mut posts = HashSet::new();
        let h = self.guard.height;
        let id = &self.guard.id;
        let pod = z(self.first);
        let mut part = 0;
        let mut segment = |a: Pt, b: Pt, x: f64, y: f64| -> R<()> {
            let len = (a.x - b.x).hypot(a.y - b.y);
            if len < 1e-6 {
                return Ok(());
            }
            part += 1;
            m.bodies.push(beam(
                id,
                "HANDRAIL",
                format!("Handlauf {part} · Treppe {}", self.id),
                [a.x, a.y, x + h],
                [b.x, b.y, y + h],
                0.042,
                0.045,
                0.021,
            )?);
            let n = len.ceil() as usize;
            for i in 0..=n {
                let [u, v, z] = edge([a.x, a.y, x], [b.x, b.y, y], i as f64 / n as f64);
                if posts.insert(((u * 1e7).round() as i64, (v * 1e7).round() as i64)) {
                    m.bodies.push(block(
                        id,
                        "RAILING",
                        format!("Pfosten {} · Treppe {}", posts.len(), self.id),
                        [u - 0.021, v - 0.021, z],
                        [u + 0.021, v + 0.021, z + h],
                    ));
                }
            }
            Ok(())
        };
        for side in [-w, w] {
            segment(at(-a, side), at(0., side), z(1), pod)?;
            if l {
                let x = self.landing - w + side;
                segment(at(x, w), at(x, w + c), z(self.first + 1), high)?
            } else {
                segment(
                    at(0., mid + side),
                    at(-c, mid + side),
                    z(self.first + 1),
                    high,
                )?
            }
        }
        segment(at(0., -w), at(self.landing, -w), pod, pod)?;
        segment(at(self.landing, -w), at(self.landing, extent), pod, pod)?;
        if !l {
            segment(at(self.landing, extent), at(0., extent), pod, pod)?
        }
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn podesttreppe_mit_gelaender() -> R<()> {
    let mut t:Turn=serde_json::from_value(json!({"id":"turn-1","form":"U","host":"slab-1","cut":"hole-1","start_z":0.0,"pivot":{"x":0.0,"y":0.0},"direction":0,"right":true,"width":1.0,"count":18,"first":9,"going":0.25,"landing":1.1,"gap":0.2,"guard":{"id":"rail-1","enabled":true,"height":1.0}})).unwrap();
    let p = Plan::beispiel();
    let mut model = empty_plan(&p, [[0.; 3]; 2])?;
    let cut = Cut {
        id: "hole-1".into(),
        lo: Pt { x: -2., y: -0.55 },
        hi: Pt { x: 1.15, y: 1.75 },
    };
    t.layout(0., 3.24, &cut, &mut model)?;
    assert_eq!(
        model
            .bodies
            .iter()
            .filter(|b| b.id == "rail-1" && b.kind == "HANDRAIL")
            .count(),
        7
    );
    let rail = model.bodies.iter().find(|b| b.kind == "HANDRAIL").unwrap();
    assert!((rail.hi[2] - 2620.).abs() < 1e-6);
    let probe = block(
        "probe",
        "IFCPIPESEGMENT",
        "".into(),
        [-1.95, -0.51, 2.4],
        [-1.9, -0.49, 2.5],
    );
    assert!(bounds(rail, &probe).1 < 0. && measure(rail, &probe).1 > 500.);
    t.right = false;
    assert!(t.layout(0., 3.24, &cut, &mut model).is_err());
    Ok(())
}
impl Volumes {
    pub(super) fn inventory(&self, m: &Model) -> Vec<Value> {
        let mut classes = BTreeMap::<&str, std::collections::BTreeSet<&str>>::new();
        for b in m.bodies.iter().filter(|b| b.manual_key().is_none()) {
            classes.entry(&b.id).or_default().insert(&b.kind);
        }
        let mut notes = BTreeMap::<&str, Vec<&str>>::new();
        for msg in &m.skipped {
            for key in msg.split_whitespace() {
                notes.entry(key).or_default().push(msg)
            }
        }
        let mut rows = Vec::new();
        let mut add = |id: &str, name: &str, reference: &str, cuts: Vec<&str>| {
            rows.push(
                json!({"id":id,"name":name,"reference":reference,"cuts":cuts,
                "classes":classes.get(id).cloned().unwrap_or_default(),
                "unchecked":notes.get(id).cloned().unwrap_or_default()}),
            );
        };
        for b in &self.bodies {
            add(
                &b.id,
                &b.label,
                b.level.as_deref().unwrap_or("Projektnull"),
                b.cuts.iter().map(|c| c.id.as_str()).collect(),
            );
        }
        let mut heads = HashSet::new();
        for b in &m.bodies {
            if b.kind == "LANDING" {
                add(&b.id, "Podest", &b.part, vec![])
            }
            if b.kind == "WAND" && b.part.contains(" · Dach ") && heads.insert(&b.id) {
                add(&b.id, "Dachgebundene Wand", &b.part, vec![])
            }
        }
        for f in &self.footings.items {
            add(&f.id, &f.label, f.reference(), vec![])
        }
        for t in &self.turns {
            add(&t.id, "Podesttreppe", &t.host, vec![&t.cut]);
            if t.guard.enabled {
                add(&t.guard.id, "Geländer", &t.id, vec![])
            }
        }
        for item in &self.furniture {
            add(&item.id, "Möbel", &item.level, vec![])
        }
        for d in &self.ceilings {
            add(&d.key, "BIM-12", &d.label(), vec![])
        }
        rows
    }
}
