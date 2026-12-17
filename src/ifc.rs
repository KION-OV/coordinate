//! Bewusst enger STEP-Leser für orthogonale Vollkörper, ohne Hüllbox-Ersatz.
use crate::koord::{Body, V};
use std::collections::{HashMap, HashSet};

type Db = HashMap<String, (String, Vec<String>)>;
fn fields(s: &str, sep: char) -> Vec<String> {
    let (mut quoted, mut level, mut start) = (false, 0, 0);
    let mut out = vec![];
    for (i, c) in s.char_indices() {
        if c == '\'' {
            quoted = !quoted
        }
        if quoted {
            continue;
        }
        if c == '(' {
            level += 1
        }
        if c == ')' {
            level -= 1
        }
        if c == sep && level == 0 {
            out.push(s[start..i].trim().to_owned());
            start = i + 1
        }
    }
    out.push(s[start..].trim().to_owned());
    out
}
fn list(s: &str) -> Option<Vec<String>> {
    Some(fields(s.strip_prefix('(')?.strip_suffix(')')?, ','))
}
fn args<'a>(db: &'a Db, id: &str, name: &str) -> Option<&'a [String]> {
    let (t, a) = db.get(id)?;
    (t == name).then_some(a)
}
fn num(s: &str) -> Option<f64> {
    s.parse::<f64>().ok().filter(|x| x.abs() < 1e10)
}
fn point(db: &Db, id: &str, kind: &str) -> Option<V> {
    let a = list(args(db, id, kind)?.first()?)?;
    Some([
        num(a.first()?)?,
        num(a.get(1)?)?,
        if let Some(z) = a.get(2) { num(z)? } else { 0. },
    ])
}
#[derive(Clone, Copy)]
struct Frame {
    p: V,
    axes: [V; 3],
}
const ZERO: Frame = Frame {
    p: [0.; 3],
    axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
};
impl Frame {
    fn dir(self, v: V) -> V {
        std::array::from_fn(|i| (0..3).map(|j| self.axes[j][i] * v[j]).sum())
    }
    fn at(self, v: V) -> V {
        let d = self.dir(v);
        std::array::from_fn(|i| self.p[i] + d[i])
    }
    fn axis(self, db: &Db, id: &str) -> Option<Self> {
        if id == "$" {
            return Some(self);
        }
        let (t, a) = db.get(id)?;
        let (zi, xi) = match t.as_str() {
            "IFCAXIS2PLACEMENT3D" => (a.get(1)?.as_str(), a.get(2)?),
            "IFCAXIS2PLACEMENT2D" => ("$", a.get(1)?),
            _ => return None,
        };
        let unit = |id: &str, default: V| {
            if id == "$" {
                return Some(default);
            }
            let d = point(db, id, "IFCDIRECTION")?;
            if d.iter().filter(|x| x.abs() > 1e-10).count() != 1 {
                return None;
            }
            Some(d.map(|x| if x.abs() < 1e-10 { 0. } else { x.signum() }))
        };
        let x = unit(xi, ZERO.axes[0])?;
        let z = unit(zi, ZERO.axes[2])?;
        let y: V = std::array::from_fn(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            z[j] * x[k] - z[k] * x[j]
        });
        if y == [0.; 3] {
            return None;
        }
        Some(Self {
            p: self.at(point(db, a.first()?, "IFCCARTESIANPOINT")?),
            axes: [self.dir(x), self.dir(y), self.dir(z)],
        })
    }
}
fn placement(db: &Db, id: &str, depth: u8) -> Option<Frame> {
    if depth > 40 {
        return None;
    }
    let a = args(db, id, "IFCLOCALPLACEMENT")?;
    let parent = if a.first()? == "$" {
        ZERO
    } else {
        placement(db, a.first()?, depth + 1)?
    };
    parent.axis(db, a.get(1)?)
}
fn solid(db: &Db, id: &str, f: Frame) -> Option<(V, V)> {
    let (kind, a) = db.get(id)?;
    let (frame, lo, size) = match kind.as_str() {
        "IFCBLOCK" => (
            f.axis(db, a.first()?)?,
            [0.; 3],
            [num(a.get(1)?)?, num(a.get(2)?)?, num(a.get(3)?)?],
        ),
        "IFCEXTRUDEDAREASOLID" => {
            let r = args(db, a.first()?, "IFCRECTANGLEPROFILEDEF")?;
            let (x, y) = (num(r.get(3)?)?, num(r.get(4)?)?);
            let d = point(db, a.get(2)?, "IFCDIRECTION")?;
            if d[0] != 0. || d[1] != 0. || d[2] == 0. {
                return None;
            }
            let h = num(a.get(3)?)?;
            (
                f.axis(db, a.get(1)?)?.axis(db, r.get(2)?)?,
                [-x / 2., -y / 2., if d[2] < 0. { -h } else { 0. }],
                [x, y, h],
            )
        }
        _ => return None,
    };
    if size.iter().any(|x| *x <= 0.) {
        return None;
    }
    let p = frame.at(lo);
    let q = frame.at(std::array::from_fn(|i| lo[i] + size[i]));
    Some((
        std::array::from_fn(|i| p[i].min(q[i])),
        std::array::from_fn(|i| p[i].max(q[i])),
    ))
}
fn bodies(db: &Db, a: &[String], factor: f64, kind: &str) -> Option<Vec<Body>> {
    let f = placement(db, a.get(5)?, 0)?;
    let reps = list(args(db, a.get(6)?, "IFCPRODUCTDEFINITIONSHAPE")?.get(2)?)?;
    let mut out = vec![];
    for rep in reps {
        let shape = args(db, &rep, "IFCSHAPEREPRESENTATION")?;
        if !shape.get(1)?.eq_ignore_ascii_case("'Body'") {
            continue;
        }
        for item in list(shape.get(3)?)? {
            let (lo, hi) = solid(db, &item, f)?;
            out.push(Body {
                id: a.first()?.trim_matches('\'').into(),
                kind: kind.into(),
                lo: lo.map(|x| x * factor),
                hi: hi.map(|x| x * factor),
            });
        }
    }
    (!out.is_empty()).then_some(out)
}
pub fn read(
    s: &str,
    refs: &[String; 2],
) -> Result<(f64, [V; 2], Vec<Body>, Vec<String>, String, V), String> {
    if !s.contains("ISO-10303-21") || !s.contains("IFC4") {
        return Err("IFC4 STEP erwartet".into());
    }
    let mut db = Db::new();
    for row in fields(s, ';') {
        if !row.starts_with('#') {
            continue;
        }
        let (id, rest) = row.split_once('=').ok_or("Ungültige STEP-Zeile")?;
        let (name, tail) = rest.split_once('(').ok_or("STEP-Typ fehlt")?;
        let a = fields(
            tail.strip_suffix(')').ok_or("Unvollständige IFC-Zeile")?,
            ',',
        );
        if db
            .insert(id.trim().into(), (name.trim().to_uppercase(), a))
            .is_some()
        {
            return Err("Doppelte STEP-ID".into());
        }
    }
    let projects: Vec<_> = db.values().filter(|(k, _)| k == "IFCPROJECT").collect();
    let [(_, project)] = projects.as_slice() else {
        return Err("Eindeutiges IFC-Projekt fehlt".into());
    };
    let ids = project
        .get(8)
        .and_then(|id| args(&db, id, "IFCUNITASSIGNMENT"))
        .and_then(|a| a.first())
        .and_then(|a| list(a))
        .ok_or("Einheiten fehlen")?;
    let units: Vec<_> = ids
        .iter()
        .filter_map(|id| db.get(id))
        .filter(|(k, a)| k == "IFCSIUNIT" && a.get(1).is_some_and(|x| x == ".LENGTHUNIT."))
        .collect();
    let [(_, u)] = units.as_slice() else {
        return Err("Eindeutige IFC-Längeneinheit fehlt".into());
    };
    let factor = match (u.get(2).map(String::as_str), u.get(3).map(String::as_str)) {
        (Some("$"), Some(".METRE.")) => 1000.,
        (Some(".MILLI."), Some(".METRE.")) => 1.,
        _ => return Err("Einheit nicht unterstützt".into()),
    };
    let control = |id: &str| {
        placement(&db, id, 0)
            .map(|f| f.p)
            .or_else(|| point(&db, id, "IFCCARTESIANPOINT"))
            .map(|v| v.map(|x| x * factor))
            .ok_or_else(|| format!("Bezug {id} fehlt oder ist nicht orthogonal"))
    };
    let points = [control(&refs[0])?, control(&refs[1])?];
    let voids: HashSet<_> = db
        .values()
        .filter(|(k, _)| k == "IFCRELVOIDSELEMENT")
        .filter_map(|(_, a)| a.get(4))
        .collect();
    let (mut boxes, mut skipped, mut seen) = (vec![], vec![], HashSet::new());
    for (step, (kind, a)) in &db {
        if !a
            .get(6)
            .is_some_and(|x| args(&db, x, "IFCPRODUCTDEFINITIONSHAPE").is_some())
        {
            continue;
        }
        let id = a[0].trim_matches('\'');
        if id.len() != 22 || !seen.insert(id) {
            return Err(format!("Fehlende oder doppelte GlobalId bei {step}"));
        }
        if !voids.contains(step) && kind != "IFCOPENINGELEMENT" {
            if let Some(b) = bodies(&db, a, factor, kind) {
                boxes.extend(b);
                continue;
            }
        }
        skipped.push(format!("{kind} {id}"));
    }
    skipped.sort();
    boxes.sort_by(|a, b| a.id.cmp(&b.id).then(a.lo.partial_cmp(&b.lo).unwrap()));
    let mut origin = None;
    for (_, a) in db
        .values()
        .filter(|(k, _)| k == "IFCGEOMETRICREPRESENTATIONCONTEXT")
    {
        let o = a
            .get(4)
            .and_then(|id| ZERO.axis(&db, id))
            .ok_or("Weltursprung fehlt oder gedreht")?
            .p
            .map(|v| v * factor / 1000.);
        if origin.replace(o).is_some_and(|v| v != o) {
            return Err("Mehrdeutige Weltursprünge".into());
        }
    }
    Ok((
        factor,
        points,
        boxes,
        skipped,
        project[0].trim_matches('\'').into(),
        origin.ok_or("Weltursprung fehlt")?,
    ))
}
