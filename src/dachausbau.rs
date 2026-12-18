//! PLAN zeichnet diese Ausbauteile nur als Flächen. Keine erfundene Dicke.
use super::*;
fn surface(id: &str, kind: &str, part: String, faces: Vec<[V; 3]>) -> R<Body> {
    let mut b = crate::geometrie::body(id.into(), kind.into(), faces);
    b.open = true;
    b.part = part;
    if !valid(&b) {
        return Err("Flächengeometrie ungültig".into());
    }
    Ok(b)
}
fn panel([a, b, c, d]: [V; 4]) -> Vec<[V; 3]> {
    vec![[a, b, c], [a, c, d]]
}
fn attic(b: &Free, p: &Plan, form: &Form, key: &str, dormer: bool) -> R<Body> {
    if b.kind != "roof" || b.gable.is_none() || b.angle != Some(0.) || b.ring.len() < 3 {
        return Err("Satteldach fehlt".into());
    }
    let i = p
        .bau
        .storeys
        .iter()
        .position(|v| v.is_some() && *v == b.level)
        .ok_or("Dachebene fehlt")?;
    let z = form.elevation(p, i)?.ok_or("Dachhöhe fehlt")? + b.z.ok_or("Höhenversatz fehlt")?;
    let c = b
        .cuts
        .iter()
        .find(|c| c.id == key)
        .ok_or("Dachöffnung fehlt")?;
    let (a, t) = b
        .ring
        .iter()
        .map(|p| p.y)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v), b.max(v))
        });
    let center = a + (t - a) * b.ridge.ok_or("First fehlt")?;
    let slope = b.pitch.ok_or("Neigung fehlt")?.to_radians().tan();
    let (l, r) = (c.lo, c.hi);
    if r.x - l.x < 0.49 || r.y - l.y < 0.5 || l.y < center && r.y > center {
        return Err("Öffnung zu klein oder über First".into());
    }
    let at = |x: f64, y: f64| {
        [
            x,
            y,
            z + slope * ((center - a).max(t - center) - (y - center).abs()),
        ]
        .map(|v| 1000. * v)
    };
    let corners = [at(l.x, l.y), at(r.x, l.y), at(r.x, r.y), at(l.x, r.y)];
    if !dormer {
        return surface(
            &b.id,
            "ROOFLIGHT",
            format!("Dachfenster · {key}"),
            panel(corners),
        );
    }
    let [a, b1, c, d] = corners;
    let head = a[2] - 90.;
    if head - c[2] < 650. {
        return Err("Gaubenhöhe zu gering".into());
    }
    let e = [d[0], d[1], head];
    let f = [c[0], c[1], head];
    let mut faces = vec![[a, d, e], [b1, f, c]];
    faces.extend(panel([a, b1, f, e]));
    faces.extend(panel([d, c, f, e]));
    surface(&b.id, "DORMER", format!("Gaube · {key}"), faces)
}
fn landing(p: &Plan, form: &Form, value: &Value) -> R<Body> {
    let stair = |i| {
        p.bau
            .stairs
            .iter()
            .find(|(_, s)| s.lower == i)
            .ok_or("Anschlusslauf fehlt")
    };
    let (id, a) = stair(0)?;
    let (upper, b) = stair(1)?;
    let depth = value["depth"]
        .as_f64()
        .filter(|v| (0.6..=2.).contains(v))
        .ok_or("Podesttiefe fehlt")?;
    if a.end.x <= a.start.x
        || b.end.x >= b.start.x
        || (a.end.x - b.start.x).abs() > 1e-6
        || a.end.y + a.width / 2. + a.margin > b.start.y - b.width / 2. - b.margin
    {
        return Err("Anschluss nicht eindeutig".into());
    }
    let h = form.elevation(p, 1)?.ok_or("Podesthöhe fehlt")? + 0.002;
    let x = a.end.x;
    let y = a.end.y - a.width / 2.;
    let t = b.start.y + b.width / 2.;
    let corners =
        [[x, y, h], [x + depth, y, h], [x + depth, t, h], [x, t, h]].map(|q| q.map(|v| v * 1000.));
    surface(
        id,
        "LANDING",
        format!("Podest am Antritt von {upper} · Bezug Unterlauf {id}"),
        panel(corners),
    )
}
pub(super) fn add(vol: &Volumes, p: &Plan, form: &Form, m: &mut Model, v: &Value) {
    let a = &v["attic"];
    for field in ["light", "dormer"] {
        if a[field].is_null() {
            continue;
        }
        let host = a["host"].as_str().unwrap_or("");
        let key = a[field].as_str().unwrap_or("");
        match vol
            .bodies
            .iter()
            .find(|b| b.id == host)
            .ok_or_else(|| "Dach fehlt".to_string())
            .and_then(|b| attic(b, p, form, key, field == "dormer"))
        {
            Ok(body) => m.bodies.push(body),
            Err(e) => m
                .skipped
                .push(format!("{host} · {key} · Dachausbau ungeprüft · {e}")),
        }
    }
    if !v["landing"].is_null() {
        match landing(p, form, &v["landing"]) {
            Ok(body) => m.bodies.push(body),
            Err(e) => m.skipped.push(format!("Podest ungeprüft · {e}")),
        }
    }
    if !v["layers"].is_null() {
        m.skipped.push(
            "Prüfumfang · Dämmanteile im Aufbau ohne eigene Geometrie, nicht separat geprüft"
                .into(),
        )
    }
}
