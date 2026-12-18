//! Kellerwand und Dachabschluss nach PLAN c419123. Sämtliche Eingaben in Metern.
use super::*;
use glam::DVec2 as P;
type Face = crate::geometrie::Face;
const EPS: f64 = 1e-8;
pub(super) fn xy(p: &Pt) -> P {
    P::new(p.x, p.y)
}
pub(super) fn xyz(p: P, h: f64) -> V {
    [p.x * 1000., p.y * 1000., h * 1000.]
}
pub(super) fn edges(p: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    p.iter().copied().zip(p.iter().copied().cycle().skip(1))
}
fn on(a: P, b: P, x: P) -> bool {
    let v = b - a;
    (x - a).perp_dot(v).abs() <= EPS * v.length() && (x - a).dot(x - b) <= EPS * EPS
}
fn meet(a: P, b: P, x: P, y: P) -> bool {
    let side = |a: P, b: P, c: P| (b - a).perp_dot(c - a);
    on(a, b, x)
        || on(a, b, y)
        || on(x, y, a)
        || on(x, y, b)
        || (side(a, b, x) * side(a, b, y) < 0. && side(x, y, a) * side(x, y, b) < 0.)
}
pub(super) fn inside(poly: &[P], p: P) -> bool {
    let mut yes = false;
    for (a, b) in edges(poly) {
        if on(a, b, p) {
            return false;
        }
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            yes = !yes
        }
    }
    yes
}
pub(super) fn intersect(a: &[P], b: &[P]) -> bool {
    edges(a).any(|(x, y)| edges(b).any(|(p, q)| meet(x, y, p, q)))
}
pub(super) fn contains(outer: &[P], inner: &[P]) -> bool {
    !intersect(outer, inner) && inside(outer, inner[0])
}
pub(super) fn signed_area(r: &[P]) -> f64 {
    edges(r)
        .map(|(a, b)| (a - r[0]).perp_dot(b - r[0]))
        .sum::<f64>()
        * 0.5
}
pub(super) fn check(r: &[P]) -> R<()> {
    if !(3..=128).contains(&r.len()) || signed_area(r).abs() < EPS {
        return Err("Umriss unvollständig".into());
    }
    for (i, (a, b)) in edges(r).enumerate() {
        if a.distance(b) < EPS
            || edges(r)
                .enumerate()
                .any(|(j, (c, d))| j > i + 1 && (i != 0 || j + 1 != r.len()) && meet(a, b, c, d))
        {
            return Err("Umriss mit Nullkante oder Selbstschnitt".into());
        }
    }
    Ok(())
}
fn ring(points: &[Pt]) -> R<Vec<P>> {
    let mut r: Vec<_> = points.iter().map(xy).collect();
    check(&r)?;
    if signed_area(&r) < 0. {
        r.reverse()
    }
    Ok(r)
}
fn offset(r: &[P], d: f64, limit: f64) -> R<Vec<P>> {
    let mut out = Vec::new();
    for (i, &p) in r.iter().enumerate() {
        let a = (p - r[(i + r.len() - 1) % r.len()]).normalize().perp();
        let b = (r[(i + 1) % r.len()] - p).normalize().perp();
        let f = 1. + a.dot(b);
        if f < limit {
            return Err("Zu spitze Wandgehrung".into());
        }
        out.push(p + (a + b) * (d / f));
    }
    check(&out)?;
    if edges(r)
        .zip(edges(&out))
        .any(|((a, b), (x, y))| (b - a).dot(y - x) <= EPS)
        || !(if d > 0. {
            contains(r, &out)
        } else {
            contains(&out, r)
        })
    {
        return Err("Wandstärke und Umriss widersprechen sich".into());
    }
    Ok(out)
}
impl Cut {
    fn polygon(&self) -> [P; 4] {
        let (a, b) = (xy(&self.lo), xy(&self.hi));
        [a, P::new(b.x, a.y), b, P::new(a.x, b.y)]
    }
}
pub(super) fn validate_outline(b: &Free) -> R<()> {
    let shell = ring(&b.ring)?;
    for (i, h) in b.cuts.iter().enumerate() {
        if h.lo.x >= h.hi.x
            || h.lo.y >= h.hi.y
            || !contains(&shell, &h.polygon())
            || b.cuts[..i].iter().any(|a| {
                a.hi.x >= h.lo.x && h.hi.x >= a.lo.x && a.hi.y >= h.lo.y && h.hi.y >= a.lo.y
            })
        {
            return Err(format!(
                "Aussparung {} außerhalb, am Rand oder überlappend",
                h.id
            ));
        }
    }
    Ok(())
}
struct Cap {
    normal: P,
    centre: f64,
    slope: f64,
    peak: f64,
}
impl Cap {
    fn dist(&self, p: P) -> f64 {
        let v = p.dot(self.normal) - self.centre;
        if v.abs() < 1e-9 {
            0.
        } else {
            v
        }
    }
    fn top(&self, p: P) -> V {
        xyz(p, self.peak - self.dist(p).abs() * self.slope)
    }
    fn split(&self, a: P, b: P) -> Option<P> {
        let (u, v) = (self.dist(a), self.dist(b));
        (u * v < 0.).then(|| a.lerp(b, u / (u - v)))
    }
    fn side(&self, out: &mut Vec<Face>, a: P, b: P, z: f64) {
        let base = xyz(a, z);
        out.push([base, xyz(b, z), self.top(b)]);
        if let Some(q) = self.split(a, b) {
            out.push([base, self.top(q), self.top(a)]);
            out.push([base, self.top(b), self.top(q)]);
        } else {
            out.push([base, self.top(b), self.top(a)])
        }
    }
    fn cover(&self, out: &mut Vec<Face>, t: [P; 3]) {
        for sign in [1., -1.] {
            let mut poly = vec![];
            for (p, q) in edges(&t) {
                if self.dist(p) * sign >= 0. {
                    poly.push(p)
                }
                if let Some(m) = self.split(p, q) {
                    poly.push(m)
                }
            }
            for i in 2..poly.len() {
                out.push([self.top(poly[0]), self.top(poly[i - 1]), self.top(poly[i])]);
            }
            if self.normal == P::ZERO {
                break;
            }
        }
    }
}
fn quad(out: &mut Vec<Face>, [a, b, c, d]: [V; 4]) {
    out.extend([[a, b, c], [a, c, d]])
}
fn shell(
    b: &Free,
    outer: &[P],
    inner: &[P],
    support: Option<&[P]>,
    low: f64,
    high: f64,
    cap: Cap,
) -> R<Body> {
    let mut faces = Vec::new();
    for i in 0..outer.len() {
        let j = (i + 1) % outer.len();
        let (a, b, c, d) = (outer[i], outer[j], inner[j], inner[i]);
        cap.side(&mut faces, a, b, low);
        cap.side(&mut faces, c, d, high);
        cap.cover(&mut faces, [a, b, c]);
        cap.cover(&mut faces, [a, c, d]);
        if let Some(r) = support {
            let (p, q) = (r[i], r[j]);
            quad(&mut faces, [a, p, q, b].map(|v| xyz(v, low)));
            quad(&mut faces, [p, d, c, q].map(|v| xyz(v, high)));
            quad(
                &mut faces,
                [xyz(q, low), xyz(p, low), xyz(p, high), xyz(q, high)],
            );
        } else {
            quad(&mut faces, [a, d, c, b].map(|v| xyz(v, low)));
        }
    }
    if !crate::geometrie::closed(&faces) {
        return Err("Wandnetz ist nicht geschlossen".into());
    }
    let (kind, part) = if support.is_some() {
        ("GABLE", "Giebel und Dachrand")
    } else {
        ("BASEMENTWALL", "Kellerwand")
    };
    let mut body = crate::geometrie::body(b.id.clone(), kind.into(), faces);
    body.part = format!("{part} · {}", b.label);
    if !valid(&body) {
        return Err("Ungültige Wandhöhe".into());
    }
    Ok(body)
}
pub(super) fn basement(b: &Free, z: f64, wall: f64, clear: f64) -> R<Body> {
    if !(0.05..=1.5).contains(&wall) || !(0.3..=16.).contains(&clear) {
        return Err("Kellerwandstärke oder lichte Höhe ungültig".into());
    }
    let outer = ring(&b.ring)?;
    let inner = offset(&outer, wall, 0.001)?;
    for cut in &b.cuts {
        if !contains(&inner, &cut.polygon()) {
            return Err(format!("Aussparung {} schneidet die Kellerwand", cut.id));
        }
    }
    shell(
        b,
        &outer,
        &inner,
        None,
        z,
        z,
        Cap {
            normal: P::ZERO,
            centre: 0.,
            slope: 0.,
            peak: z + clear,
        },
    )
}
fn underside(b: &Free, z: f64, roof: &[P]) -> R<Cap> {
    let (s, c) = b.angle.ok_or("Firstwinkel fehlt")?.to_radians().sin_cos();
    let normal = P::new(-s, c);
    let (min, max) = roof
        .iter()
        .map(|p| normal.dot(*p))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v), b.max(v))
        });
    let centre = min + (max - min) * b.ridge.ok_or("Firstlage fehlt")?;
    let pitch = b.pitch.ok_or("Neigung fehlt")?.to_radians();
    let slope = pitch.tan();
    let peak = z - b.depth.ok_or("Dachdicke fehlt")? / pitch.cos()
        + slope * (centre - min).max(max - centre);
    Ok(Cap {
        normal,
        centre,
        slope,
        peak,
    })
}

pub(in crate::koord) struct Tie {
    cap: Cap,
    outline: Vec<P>,
    cuts: Vec<(String, [P; 4])>,
    pub(in crate::koord) label: String,
}
impl Volumes {
    pub(in crate::koord) fn tie(
        &self,
        p: &Plan,
        form: &Form,
        w: &crate::plan::Bauteil,
        z: f64,
        profile: &Value,
    ) -> R<Option<Tie>> {
        let head = &profile["head"];
        if head.is_null() {
            return Ok(None);
        }
        let num = w.local.ok_or("Wandkennung fehlt")?.to_string();
        let key = profile["key"].as_str().ok_or("Profilkennung fehlt")?;
        if key != w.token && !(w.token == format!("item/{num}") && key == num) {
            return Err("Profil gehört zu anderer Wandrevision".into());
        }
        let id = head["roof"].as_str().ok_or("Dachbezug fehlt")?;
        let b = self
            .bodies
            .iter()
            .find(|b| b.id == id && b.kind == "roof")
            .ok_or("Bezugsdach fehlt")?;
        if !profile["end_height"].is_null() {
            return Err("Endhöhe und Dachbindung widersprechen einander".into());
        }
        let gap = if head["gap"].is_null() {
            form.detail(p, &format!("gap/{}", w.token))?
                .ok_or("Anschlussfuge in Dachmaßen ergänzen")?
                / 1000.
        } else {
            head["gap"].as_f64().ok_or("Anschlussfuge ungültig")?
        };
        if !(0.0..=2.).contains(&gap) {
            return Err("Anschlussfuge außerhalb von 0 bis 2 m".into());
        }
        let mut base = b.z.ok_or("Dachkote fehlt")?;
        if let Some(level) = &b.level {
            let i = p
                .bau
                .storeys
                .iter()
                .position(|v| v.as_ref() == Some(level))
                .ok_or("Dachebene unbekannt")?;
            base += form.elevation(p, i)?.ok_or("Höhe der Dachebene fehlt")?;
        }
        let outline = ring(&b.ring)?;
        let cap = underside(b, base - z - gap, &outline)?;
        let cuts = b.cuts.iter().map(|h| (h.id.clone(), h.polygon())).collect();
        let mut label = format!(
            "Dach {id} · Dicke {:.2} mm · Anschlussfuge {:.2} mm",
            b.depth.unwrap() * 1000.,
            gap * 1000.
        );
        if !b.cuts.is_empty() {
            label.push_str(" · lokale Anschlussprüfung mit Dachöffnungen")
        }
        Ok(Some(Tie {
            cap,
            outline,
            cuts,
            label,
        }))
    }
}
impl Tie {
    pub(in crate::koord) fn plane(&self, mid: P, lean: f64) -> R<(P, f64, f64)> {
        if lean.abs() * self.cap.slope >= 0.95 {
            return Err("Wand und Dach nahezu parallel".into());
        }
        let side = self.cap.dist(mid).signum();
        Ok((
            self.cap.normal * (-side * self.cap.slope),
            self.cap.peak + side * self.cap.slope * self.cap.centre,
            side,
        ))
    }
    pub(in crate::koord) fn check_strip(&self, foot: &[P; 4], side: f64) -> R<()> {
        if foot.iter().any(|&p| self.cap.dist(p) * side < -1e-8) {
            return Err("First durchquert Wandkopf · Wand in PLAN teilen".into());
        }
        if !contains(&self.outline, foot) {
            return Err("Wandkopf außerhalb oder am Rand des Dachs".into());
        }
        for (id, cut) in &self.cuts {
            if intersect(foot, cut) || inside(foot, cut[0]) || inside(cut, foot[0]) {
                return Err(format!(
                    "Dachöffnung {id} schneidet Wandkopf · Anschluss klären"
                ));
            }
        }
        Ok(())
    }
}
pub(super) fn gable(b: &Free, z: f64, wall: f64, plate: &[Pt], low: f64, high: f64) -> R<Body> {
    if !(0.08..=1.5).contains(&wall) || b.kind != "roof" {
        return Err("Dachabschluss am Satteldach mit 80 bis 1500 mm erforderlich".into());
    }
    let support = ring(plate)?;
    let outer = offset(&support, -wall / 2., 0.015)?;
    let inner = offset(&support, wall / 2., 0.015)?;
    let roof = ring(&b.ring)?;
    if !contains(&roof, &outer) {
        return Err("Dachüberstand deckt die Giebelwand nicht ab".into());
    }
    for h in &b.cuts {
        let cut = h.polygon();
        if !contains(&inner, &cut)
            && (intersect(&outer, &cut) || inside(&outer, cut[0]) || inside(&cut, outer[0]))
        {
            return Err(format!("Dachöffnung {} liegt über der Giebelwand", h.id));
        }
    }
    let cap = underside(b, z, &roof)?;
    if outer
        .iter()
        .chain(&support)
        .chain(&inner)
        .any(|&p| cap.top(p)[2] < (high + 0.001) * 1000.)
    {
        return Err("Dachunterseite zu tief für Giebel und Dachplatte".into());
    }
    shell(b, &outer, &inner, Some(&support), low, high, cap)
}

#[cfg(test)]
#[test]
fn format_2_keller_giebel_und_fundament() -> R<()> {
    use rusqlite::{params, Connection};
    use std::sync::atomic::AtomicBool;
    let rect = |x: f64, y: f64, u: f64, v: f64| json!([{"x":x,"y":y},{"x":u,"y":y},{"x":u,"y":v},{"x":x,"y":v}]);
    let outline = rect(0., 0., 6., 4.);
    let plate = json!({"outline":outline,"slab":0.2,"finish":0.0});
    let cut = |id: &str| json!([{"id":id,"lo":{"x":2.,"y":1.2},"hi":{"x":3.,"y":2.6}}]);
    let payload = json!({
        "levels":[[]],"other":[{"slot":"storey/0","kind":"BUILDINGSTOREY","token":"eg"},{"slot":"slab/0","kind":"SLAB","token":"floor"},{"slot":"roof-slab","kind":"SLAB","token":"ceiling"}],
        "book":{"meta":{"uid":"TEST","revision":"R1","project":"Probekörper"},
        "house":{"active":0,"levels":[{"clear":2.7,"plate":plate}],"roof":plate},
        "decken":{"liste":{"7":{"id":7,"ebene":0,"unterkante":1.0,"kontur":outline,
        "typ":{"schichten":[{"stoff":"Beton","dicke":0.2},{"stoff":"Belag","dicke":0.05}]},
        "gefaelle":[{"schicht":0,"tiefpunkt":{"x":0.,"y":0.},"richtung":{"x":1.,"y":0.},"neigung":0.01}],
        "oeffnungen":[{"kontur":rect(1.,1.,3.,3.),"schichten":[0]}],
        "raender":[{"kante":0,"schicht":1,"art":{"art":"ruecksprung","abstand":0.1}}]}}},
        "volumes":{"furniture":[{"id":"T1","family":"coffee","level":"eg","centre":{"x":3.0,"y":2.0},"angle":0.0,"size":[2.,1.,1.],"offset":0.0}],
        "bodies":[
            {"id":"UG1","label":"Keller","kind":"basement","z":-3.0,"depth":0.25,"wall":0.24,"clear":2.5,"ring":outline,"cuts":cut("hole1")},
            {"id":"DA1","label":"Dach","kind":"roof","level":"eg","z":3.2,"depth":0.2,"angle":0.0,"ridge":0.5,"pitch":30.0,"gable":0.3,"ring":rect(-1.,-1.,7.,5.),"cuts":cut("hole2")}
        ],"footings":{"items":[{"id":"SF1","label":"Streifen","form":"strip","base":{"kind":"floor","key":"floor"},"width":0.5,"depth":0.6,"drop":0.1,"a":{"x":0.0,"y":0.0},"b":{"x":4.0,"y":0.0},"steps":[{"at":2.0,"depth":0.8}]}]}}
    }});
    // Nur synthetische Testdatei, mit echter Format-2-Revisionskette.
    let img = crate::kplan::Image {
        project: serde_json::to_vec(&payload).unwrap(),
        rows: Default::default(),
    };
    let content = img.content();
    let mut sha = Sha256::new();
    sha.update(b"KIONOV.plan/2/revision\0");
    sha.update(1u64.to_le_bytes());
    sha.update(content.as_bytes());
    sha.update([0; 24]);
    let digest = format!("{:x}", sha.finalize());
    let root = std::env::temp_dir().join(format!("coord-abschluss-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("synthetisch.kplan");
    {
        let db = Connection::open(&path).unwrap();
        db.execute_batch("PRAGMA application_id=0x4b504c4e; PRAGMA user_version=2;
CREATE TABLE project (id INTEGER PRIMARY KEY CHECK(id=1), body BLOB NOT NULL) STRICT;
CREATE TABLE objects (token TEXT PRIMARY KEY, storey INTEGER NOT NULL, local_id INTEGER NOT NULL, kind TEXT NOT NULL, host TEXT, body BLOB NOT NULL) WITHOUT ROWID, STRICT;
CREATE TABLE revisions (number INTEGER PRIMARY KEY, parent TEXT NOT NULL, content TEXT NOT NULL, digest TEXT NOT NULL, objects INTEGER NOT NULL, written INTEGER NOT NULL, removed INTEGER NOT NULL) STRICT;").unwrap();
        db.execute("INSERT INTO project VALUES(1,?1)", params![img.project])
            .unwrap();
        db.execute(
            "INSERT INTO revisions VALUES(1,'',?1,?2,0,0,0)",
            params![content, digest],
        )
        .unwrap();
    }
    let before = fs::read(&path).unwrap();
    let result = Plan::oeffnen(&path, &AtomicBool::new(false));
    assert_eq!(before, fs::read(&path).unwrap());
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
    let mut p = result?;
    let form = Form::default();
    let target = [[0.; 3], [1000., 0., 0.]];
    let m = form.plan(&p, target, &BTreeMap::new())?;
    assert!(m.skipped.is_empty());
    assert_eq!(p.ebenen.len(), 1);
    let at = |kind: &str| m.bodies.iter().find(|b| b.kind == kind).unwrap();
    let probe = |x, y, z| {
        block(
            "probe",
            "IFCPIPESEGMENT",
            String::new(),
            [x, y, z],
            [x + 0.02, y + 0.02, z + 0.02],
        )
    };
    let table: Vec<_> = m.bodies.iter().filter(|b| b.id == "T1").collect();
    assert_eq!(table.len(), 5);
    let clearance = table
        .iter()
        .map(|b| measure(b, &probe(3., 2., 0.845)).1)
        .fold(f64::INFINITY, f64::min);
    assert!((clearance - 50.).abs() < 1e-6);
    assert!(table
        .iter()
        .any(|b| measure(b, &probe(3., 2., 0.94)).1 < 0.));
    let deck: Vec<_> = m
        .bodies
        .iter()
        .filter(|b| b.id == "local:TEST/decke/7")
        .collect();
    assert_eq!(deck.len(), 2);
    assert!((deck[1].hi[2] - 1310.).abs() < 1e-6);
    assert_eq!(deck[1].lo[1], 100.);
    assert!(measure(deck[0], &probe(2., 2., 1.1)).1 > 900.);
    assert!(measure(deck[1], &probe(2., 2., 1.23)).1 < 0.);
    let mut broken = p.clone();
    broken.volumes.furniture[0].level = "entfallen".into();
    let mut fix = form.clone();
    assert!(fix
        .plan(&broken, target, &BTreeMap::new())?
        .skipped
        .iter()
        .any(|e| e.contains("T1")));
    fix.bindings
        .insert("T1".into(), ("eg".into(), p.bezug.digest.clone()));
    let fix: Form = serde_json::from_value(serde_json::to_value(fix).unwrap()).unwrap();
    assert_eq!(
        fix.plan(&broken, target, &BTreeMap::new())?.bodies,
        m.bodies
    );
    broken.bezug.digest.push('2');
    assert!(!fix
        .plan(&broken, target, &BTreeMap::new())?
        .bodies
        .iter()
        .any(|b| b.id == "T1"));
    let basement = at("BASEMENTWALL");
    assert_eq!(basement.id, "UG1");
    assert_eq!(basement.lo[2], -3000.);
    assert_eq!(basement.hi[2], -500.);
    assert!(measure(basement, &probe(0.1, 2., -2.)).1 < 0.);
    assert!(measure(basement, &probe(3., 2., -2.)).1 > 1500.);
    assert!(measure(at("BASEMENTSLAB"), &probe(2.5, 2., -3.1)).1 > 400.);
    let g = at("GABLE");
    assert_eq!(g.id, "DA1");
    assert!(measure(g, &probe(-0.1, 2., 2.8)).1 < 0.);
    assert!(measure(g, &probe(0.1, 2., 2.8)).1 > 70.);
    assert!(measure(g, &probe(0.1, 2., 4.)).1 < 0.);
    assert!(measure(g, &probe(0.1, 0., 4.)).1 > 0.);
    assert!(measure(at("ROOF"), &probe(2.5, 2., 4.8)).1 > 400.);
    assert_eq!(m.bodies.iter().filter(|b| b.kind == "FOOTING").count(), 2);
    assert!((at("FOOTING").hi[2] + 300.).abs() < 1e-6);
    p.volumes.bodies[0].clear = None;
    let partial = form.plan(&p, target, &BTreeMap::new())?;
    assert!(partial
        .skipped
        .iter()
        .any(|x| x.contains("Kellerwand ungeprüft")));
    assert!(!partial.bodies.iter().any(|b| b.kind == "BASEMENTWALL"));
    p.volumes.bodies[1].cuts[0].lo.x = 0.1;
    assert!(form
        .plan(&p, target, &BTreeMap::new())
        .unwrap_err()
        .contains("Dachöffnung"));
    Ok(())
}
