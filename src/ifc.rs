//! Analytische Quader und IFC-Lite-Netze im selben Projektbezug.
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
            glam::DVec3::from_array(d)
                .try_normalize()
                .map(|v| v.to_array())
        };
        let z = glam::DVec3::from_array(unit(zi, ZERO.axes[2])?);
        let y = z
            .cross(glam::DVec3::from_array(unit(xi, ZERO.axes[0])?))
            .try_normalize()?;
        let (x, y, z) = (y.cross(z).to_array(), y.to_array(), z.to_array());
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
    if frame
        .axes
        .iter()
        .any(|a| a.iter().filter(|x| x.abs() > 1e-12).count() != 1)
    {
        return None;
    }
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
                part: String::new(),
                open: false,
                mesh: Default::default(),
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
    if !s.contains("ISO-10303-21") || !(s.contains("IFC4") || s.contains("IFC2X3")) {
        return Err("IFC4 oder IFC2X3 STEP erwartet".into());
    }
    let mut db = Db::new();
    let mut clean = String::with_capacity(s.len());
    let mut quoted = false;
    let mut iter = s.chars().peekable();
    while let Some(c) = iter.next() {
        if c == '\'' {
            quoted = !quoted
        }
        if !quoted && c == '/' && iter.peek() == Some(&'*') {
            iter.next();
            while let Some(x) = iter.next() {
                if x == '*' && iter.peek() == Some(&'/') {
                    iter.next();
                    break;
                }
            }
            continue;
        }
        clean.push(c)
    }
    for row in fields(&clean, ';') {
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
        if let Some(coords) = id.strip_prefix("m:") {
            let v: V = coords
                .split_whitespace()
                .map(|x| num(x).ok_or("Ungültige Koordinate"))
                .collect::<Result<Vec<_>, _>>()?
                .try_into()
                .map_err(|_| "Drei Koordinaten in Metern angeben")?;
            return Ok(v.map(|x| x * 1000.));
        }
        placement(&db, id, 0)
            .map(|f| f.p)
            .or_else(|| point(&db, id, "IFCCARTESIANPOINT"))
            .map(|v| v.map(|x| x * factor))
            .ok_or_else(|| format!("Bezug {id} fehlt oder ist ungültig"))
    };
    let points = [control(&refs[0])?, control(&refs[1])?];
    let voids: HashSet<_> = db
        .values()
        .filter(|(k, _)| k == "IFCRELVOIDSELEMENT")
        .filter_map(|(_, a)| a.get(4))
        .collect();
    let mut notes = Vec::new();
    let fingerprint = std::sync::OnceLock::new();
    let mut source_ids = HashMap::new();
    let mut ids = std::collections::BTreeMap::new();
    let (mut boxes, mut skipped, mut seen) = (vec![], vec![], HashSet::new());
    for (step, (kind, a)) in &db {
        if !a
            .get(6)
            .is_some_and(|x| args(&db, x, "IFCPRODUCTDEFINITIONSHAPE").is_some())
        {
            let placed = a.get(5).is_some_and(|x| {
                db.get(x).is_some_and(|(t, _)| {
                    matches!(
                        t.as_str(),
                        "IFCLOCALPLACEMENT" | "IFCGRIDPLACEMENT" | "IFCLINEARPLACEMENT"
                    )
                })
            });
            if placed
                || matches!(
                    kind.as_str(),
                    "IFCWALL"
                        | "IFCWALLSTANDARDCASE"
                        | "IFCBEAM"
                        | "IFCSLAB"
                        | "IFCCOLUMN"
                        | "IFCDUCTSEGMENT"
                        | "IFCPIPESEGMENT"
                        | "IFCBUILDINGELEMENTPROXY"
                        | "IFCELEMENTASSEMBLY"
                        | "IFCPLATE"
                        | "IFCMEMBER"
                        | "IFCWINDOW"
                        | "IFCRAILING"
                        | "IFCSTAIRFLIGHT"
                        | "IFCSTAIR"
                        | "IFCFURNITURE"
                        | "IFCFURNISHINGELEMENT"
                        | "IFCSYSTEMFURNITUREELEMENT"
                        | "IFCBUILDINGELEMENTPART"
                        | "IFCSANITARYTERMINAL"
                        | "IFCELECTRICAPPLIANCE"
                        | "IFCCOVERING"
                        | "IFCROOF"
                        | "IFCDOOR"
                )
            {
                notes.push(format!(
                    "{kind} {} {step} · keine eigene auflösbare Darstellung",
                    a.first()
                        .map(String::as_str)
                        .unwrap_or_default()
                        .trim_matches('\'')
                ));
            }
            continue;
        }
        let raw = a[0].trim_matches(char::from(39));
        let express = step
            .trim_start_matches('#')
            .parse::<u32>()
            .map_err(|_| "Ungültige STEP-ID")?;
        let id = if raw.len() == 22
            && raw
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'_' | b'$'))
        {
            raw.to_string()
        } else {
            let digest = fingerprint.get_or_init(|| crate::koord::hash(s.as_bytes()));
            let local = format!("local:{digest}/{step}");
            notes.push(format!("Prüfumfang · {kind} {local} · GlobalId fehlt oder ungültig, nur lokaler Dateibezug"));
            local
        };
        if !seen.insert(id.clone()) || source_ids.insert(express, id.clone()).is_some() {
            return Err(format!("Doppelte GlobalId oder STEP-Kennung bei {step}"));
        }
        ids.insert(id.clone(), express);
        if !voids.contains(step) && kind != "IFCOPENINGELEMENT" {
            if let Some(mut b) = bodies(&db, a, factor, kind) {
                for part in &mut b {
                    part.id = id.clone();
                }
                boxes.extend(b);
                continue;
            }
        }
        skipped.push(format!("{kind} {id}"));
    }
    if !skipped.is_empty() {
        use ifc_lite_processing::{process, ProcessingRequest};
        struct Audit(ifc_lite_processing::ProductGeometryAudit);
        impl ifc_lite_processing::ProcessingSink for Audit {
            fn product_geometry_audit(&self) -> Option<ifc_lite_processing::ProductGeometryAudit> {
                Some(self.0.clone())
            }
        }
        let audit = ifc_lite_processing::ProductGeometryAudit::default();
        let model = std::panic::catch_unwind(|| {
            process(
                s.as_bytes(),
                &ProcessingRequest::full_pass(),
                &mut Audit(audit.clone()),
            )
        })
        .map_err(|_| "Fehler beim Auflösen der IFC-Geometrie")?;
        let world = model.frame.world_mapper();
        let mut meshes = std::collections::BTreeMap::<String, Vec<crate::geometrie::Face>>::new();
        let resolved: HashSet<_> = boxes.iter().map(|b| b.id.clone()).collect();
        for m in model.meshes {
            let Some(raw) = db
                .get(&format!("#{}", m.express_id))
                .and_then(|(_, fields)| fields.first())
            else {
                notes.push(format!("#{} · Netz ohne zuordenbare Quelle", m.express_id));
                continue;
            };
            let id = raw.trim_matches('\'').to_string();
            if m.global_id.as_ref().is_some_and(|resolved| resolved != &id) {
                return Err("Die GlobalId des Netzes weicht von der STEP-Quelle ab.".into());
            }
            let Some(id) = source_ids.get(&m.express_id).cloned() else {
                notes.push(format!(
                    "{} {id} · IFC-Netz ohne Produktzuordnung",
                    m.ifc_type
                ));
                continue;
            };
            if resolved.contains(&id) || m.ifc_type.eq_ignore_ascii_case("IfcOpeningElement") {
                continue;
            }
            if m.indices.len() % 3 != 0 {
                notes.push(format!("{} {id} · unvollständiges Dreieck", m.ifc_type))
            }

            let v = |index: u32| {
                world(std::array::from_fn(|i| {
                    m.origin[i] + f64::from(m.positions[index as usize * 3 + i])
                }))
                .map(|p| p * 1000.)
            };
            let set = meshes.entry(id).or_default();
            for t in m.indices.chunks_exact(3) {
                if t.iter().any(|&i| i as usize >= m.positions.len() / 3) {
                    return Err("Ungültige IFC-Netzindizes".into());
                }
                set.push([v(t[0]), v(t[1]), v(t[2])])
            }
        }
        skipped.retain(|label| {
            let Some((kind, id)) = label.split_once(' ') else {
                return true;
            };
            let Some(f) = meshes.remove(id) else {
                return true;
            };
            let (mut parts, dropped) = crate::geometrie::components(id, kind, f);
            if parts.is_empty() {
                return true;
            }
            let receipt = audit.require_complete(ids[id]);
            if let Err(e) = &receipt {
                notes.push(format!("{kind} {id} · unvollständige Geometrie · {e}"))
            }
            if dropped > 0 {
                notes.push(format!("{kind} {id} · {dropped} entartete Dreiecke"))
            }
            for (i, b) in parts.iter_mut().enumerate() {
                b.open |= receipt.is_err() || dropped > 0;
                if b.open {
                    notes.push(format!(
                        "{kind} {id} · Teil {} nur als Fläche prüfbar",
                        i + 1
                    ))
                }
            }
            boxes.extend(parts);
            false
        });
    }
    for item in &mut skipped {
        item.push_str(" · kein prüfbarer Körper")
    }
    skipped.extend(notes);
    skipped.sort();
    boxes.sort_by(|a, b| {
        a.id.cmp(&b.id)
            .then(a.lo.partial_cmp(&b.lo).unwrap())
            .then(a.hi.partial_cmp(&b.hi).unwrap())
    });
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

pub fn read_bytes(
    bytes: &[u8],
    refs: &[String; 2],
) -> Result<(f64, [V; 2], Vec<Body>, Vec<String>, String, V), String> {
    use std::io::{Cursor, Read};
    if !bytes.starts_with(b"PK") {
        return read(
            std::str::from_utf8(bytes).map_err(|_| "IFC bitte in UTF-8 speichern")?,
            refs,
        );
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let names: Vec<_> = archive
        .file_names()
        .filter(|n| n.to_lowercase().ends_with(".ifc"))
        .map(str::to_owned)
        .collect();
    let [name] = names.as_slice() else {
        return Err("IFCZIP muss genau eine IFC-Datei enthalten.".into());
    };
    let mut s = String::new();
    archive
        .by_name(name)
        .map_err(|e| e.to_string())?
        .take(256_000_001)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    if s.len() > 256_000_000 {
        return Err("IFCZIP überschreitet das Limit nach dem Entpacken.".into());
    }
    read(&s, refs)
}
