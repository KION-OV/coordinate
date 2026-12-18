//! PLAN 556cd13 · vertikale Schnittdicken aus Attic::spans, sonst nur belegte Maße.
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
fn extrude(id: &str, kind: &str, part: String, points: &[V], offset: V) -> R<Body> {
    let shift = |p: V| std::array::from_fn(|i| p[i] + offset[i]);
    let mut faces = Vec::new();
    for i in 2..points.len() {
        let [a, b, c] = [points[0], points[i - 1], points[i]];
        faces.extend([[a, b, c], [shift(c), shift(b), shift(a)]]);
    }
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        faces.extend([[a, shift(a), shift(b)], [a, shift(b), b]]);
    }
    if !crate::geometrie::closed(&faces) {
        return Err("Ausbaukörper offen".into());
    }
    let mut body = crate::geometrie::body(id.into(), kind.into(), faces);
    body.part = part;
    if !valid(&body) {
        return Err("Ausbaukörper ungültig".into());
    }
    Ok(body)
}
fn panel([a, b, c, d]: [V; 4]) -> Vec<[V; 3]> {
    vec![[a, b, c], [a, c, d]]
}
fn attic(b: &Free, p: &Plan, form: &Form, key: &str, dormer: bool) -> R<Vec<Body>> {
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
        return Ok(vec![extrude(
            &b.id,
            "ROOFLIGHT",
            format!("Dachfenster · {key} · PLAN 35 mm vertikal"),
            &corners,
            [0., 0., -35.],
        )?]);
    }
    let [a, b1, c, d] = corners;
    let head = a[2] - 90.;
    if head - c[2] < 650. {
        return Err("Gaubenhöhe zu gering".into());
    }
    let e = [d[0], d[1], head];
    let f = [c[0], c[1], head];
    let mut parts = vec![extrude(
        &b.id,
        "DORMER",
        format!("Gaubendach · {key} · PLAN 90 mm vertikal"),
        &[a, b1, f, e],
        [0., 0., -90.],
    )?];
    let side = form.detail(p, &format!("side/{key}"))?;
    let front = form.detail(p, &format!("front/{key}"))?;
    if let Some(t) = side {
        if 2. * t >= b1[0] - a[0] {
            return Err(format!("Gaube {key} · Wangen schließen die Öffnung"));
        }
        for (face, dir, name) in [([a, d, e], 1., "links"), ([b1, f, c], -1., "rechts")] {
            parts.push(extrude(
                &b.id,
                "DORMER",
                format!("Gaubenwange {name} · {key} · lokal {t} mm"),
                &face,
                [dir * t, 0., 0.],
            )?);
        }
    } else {
        for (face, name) in [([a, d, e], "links"), ([b1, f, c], "rechts")] {
            parts.push(surface(
                &b.id,
                "DORMER",
                format!("Gaubenwange {name} · {key} · Stärke offen"),
                vec![face],
            )?);
        }
    }
    let face = [d, c, f, e];
    if let Some(t) = front {
        if t >= d[1] - a[1] {
            return Err(format!("Gaube {key} · Fronttiefe zu groß"));
        }
        parts.push(extrude(
            &b.id,
            "DORMER",
            format!("Gaubenfront · {key} · lokal {t} mm"),
            &face,
            [0., -t, 0.],
        )?);
    } else {
        parts.push(surface(
            &b.id,
            "DORMER",
            format!("Gaubenfront · {key} · Stärke offen"),
            panel(face),
        )?);
    }
    Ok(parts)
}
fn landing(p: &Plan, form: &Form, value: &Value) -> R<Body> {
    if p.bau.ground != 1 || p.ebenen.len() < 3 {
        return Err("Geschossbezug des Podests prüfen".into());
    }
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
    let name = format!("Podest am Antritt von {upper} · Bezug Unterlauf {id}");
    if let Some(t) = form.detail(p, &format!("landing/{id}"))? {
        if form.elevation(p, 0)?.is_none_or(|low| h - t / 1000. <= low) {
            return Err("Podest reicht bis ins untere Geschoss oder Bezug fehlt".into());
        }
        extrude(
            id,
            "LANDING",
            format!("{name} · lokal {t} mm"),
            &corners,
            [0., 0., -t],
        )
    } else {
        surface(
            id,
            "LANDING",
            format!("{name} · Stärke offen"),
            panel(corners),
        )
    }
}
pub(super) fn add(vol: &Volumes, p: &Plan, form: &Form, m: &mut Model, v: &Value) {
    let a = &v["attic"];
    if a["light"].is_string() && a["light"] == a["dormer"] {
        m.skipped.push(format!(
            "{} · Dachöffnung doppelt belegt, Gaube und Dachfenster ungeprüft",
            a["host"].as_str().unwrap_or("Dach")
        ));
    } else {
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
                Ok(parts) => {
                    for part in parts {
                        if part.open {
                            m.skipped.push(format!(
                                "Prüfumfang · {host} · {} · Dachmaße ergänzen",
                                part.part
                            ))
                        }
                        m.bodies.push(part)
                    }
                }
                Err(e) => m
                    .skipped
                    .push(format!("{host} · {key} · Dachausbau ungeprüft · {e}")),
            }
        }
    }
    if !v["landing"].is_null() {
        match landing(p, form, &v["landing"]) {
            Ok(body) => {
                if body.open {
                    m.skipped.push(format!(
                        "Prüfumfang · {} · Dachmaße und Podest ergänzen",
                        body.part
                    ))
                }
                m.bodies.push(body)
            }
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
