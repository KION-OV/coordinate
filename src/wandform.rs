//! BIM-10 nach PLAN 556cd13. Stationen am Bogen, Laibungen je Wandseite.
use super::*;
use glam::DVec2;
#[derive(Deserialize)]
struct Profile {
    lean: f64,
    bow: f64,
    end_depth: Option<f64>,
    end_height: Option<f64>,
    head: Option<Value>,
    #[serde(default)]
    openings: BTreeMap<u32, Splay>,
}
#[derive(Deserialize)]
struct Splay {
    start: f64,
    end: f64,
}

pub(super) fn bodies(
    w: &crate::plan::Bauteil,
    z: f64,
    profile: &Value,
    cuts: &[(u32, [f64; 4])],
    tie: Option<&volumen::Tie>,
) -> R<Vec<Body>> {
    let f: Profile = serde_json::from_value(profile.clone()).map_err(|e| e.to_string())?;
    if f.head.is_some() != tie.is_some() {
        return Err("Dachgebundener Wandkopf · Geometrie ergänzen".into());
    }
    let c = w.laenge();
    let height = f.end_height.unwrap_or(w.hoehe);
    let depth = f.end_depth.unwrap_or(w.dicke);
    if !(0.04..=1000.).contains(&c)
        || f.bow.abs() > (0.49 * c).min(200.)
        || f.lean.abs() > 0.65
        || [w.dicke, depth].iter().any(|d| !(0.025..=3.).contains(d))
        || [w.hoehe, height].iter().any(|h| !(0.05..=100.).contains(h))
        || f.openings
            .keys()
            .any(|id| !cuts.iter().any(|(i, _)| i == id))
    {
        return Err("Profil oder Öffnungsbezug ungültig".into());
    }
    let bow = if f.bow.abs() < 1e-8 { 0. } else { f.bow };
    let k = 8. * bow / (c * c + 4. * bow * bow);
    let len = if k == 0. {
        c
    } else {
        4. * (2. * bow / c).atan() / k
    };
    let origin = DVec2::new(w.a.x, w.a.y);
    let dir = (DVec2::new(w.b.x, w.b.y) - origin) / c;
    let station = |s: f64| {
        let a = (s - len / 2.) * k;
        let (sin, cos) = a.sin_cos();
        let loc = if k == 0. {
            origin + dir * s
        } else {
            origin + dir * (c / 2. + sin / k) + dir.perp() * (bow - 2. * (a / 2.).sin().powi(2) / k)
        };
        (loc, dir * sin + dir.perp() * cos)
    };
    let plane = tie
        .map(|t| t.plane(station(len / 2.).0, f.lean))
        .transpose()?;
    let base = |s: f64, q: usize| {
        let (p, v) = station(s);
        (
            p + v * ((q as f64 - 0.5) * (w.dicke + (depth - w.dicke) * s / len)),
            v,
        )
    };
    let top = |s: f64, q: usize| {
        if let Some((g, offset, _)) = plane {
            let (p, v) = base(s, q);
            (offset + g.dot(p)) / (1. - f.lean * g.dot(v))
        } else {
            w.hoehe + (height - w.hoehe) * s / len
        }
    };
    let point = |s: f64, q: usize, h: f64| {
        let (p, v) = base(s, q);
        p + v * (h * f.lean)
    };
    let at = |s: f64, q: usize, h: f64| {
        let p = point(s, q, h);
        [p.x, p.y, z + h].map(|v| v * 1000.)
    };
    let mut high = height.max(w.hoehe);
    if let (Some(t), Some((_, _, side))) = (tie, plane) {
        high = 0.;
        let n = if k == 0. {
            1
        } else {
            (len / 0.025).ceil() as usize
        };
        let mut previous: Option<[DVec2; 2]> = None;
        for i in 0..=n {
            let s = len * i as f64 / n as f64;
            let h = [top(s, 0), top(s, 1)];
            if h.iter().any(|x| !(0.05..=100.).contains(x)) {
                return Err(format!("Wandhöhe bei {s:.3} m ungültig"));
            }
            high = high.max(h[0]).max(h[1]);
            let edge = [point(s, 0, h[0]), point(s, 1, h[1])];
            if let Some([a, b]) = previous {
                t.check_strip(&[a, edge[0], edge[1], b], side)?;
            }
            previous = Some(edge);
        }
    }
    if k.abs() * (depth.max(w.dicke) / 2. + f.lean.abs() * high) > 0.93 {
        return Err("Wand krümmt sich über den Mittelpunkt".into());
    }
    let mut holes = vec![];
    for &(id, [a, b, lo, hi]) in cuts {
        let mid = (a + b) * 0.5 * len / c;
        let r = (b - a) * 0.5;
        let (l, u) = f.openings.get(&id).map_or((0., 0.), |o| (o.start, o.end));
        let left = [mid - r - l, mid - r];
        let right = [mid + r + u, mid + r];
        if (0..2).any(|q| {
            left[q] < 0.
                || right[q] > len
                || right[q] - left[q] < 0.01
                || hi + 0.001 > top(left[q], q).min(top(right[q], q))
        }) {
            return Err(format!("Öffnung #{id} schneidet Profilrand"));
        }
        holes.push((left, right, lo, hi))
    }
    holes.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    let mut out = vec![];
    let mut strip = |start: [f64; 2], end: [f64; 2], lo: f64, hi: Option<f64>| -> R<()> {
        if start == end || hi == Some(lo) {
            return Ok(());
        }
        if (0..2).any(|q| end[q] <= start[q]) {
            return Err("Überlappende Laibungen".into());
        }
        // Kreissehne mit höchstens 0,25 mm Stich an der Achse.
        let n = (((end[0] - start[0]).max(end[1] - start[1]) * (k.abs() / 0.002).sqrt()).ceil()
            as usize)
            .max(1);
        for j in 0..n {
            let vertex = |i: usize| {
                let q = (i >> 1) & 1;
                let s = start[q] + (end[q] - start[q]) * ((j + (i & 1)) as f64 / n as f64);
                at(
                    s,
                    q,
                    if i < 4 {
                        lo
                    } else {
                        hi.unwrap_or_else(|| top(s, q))
                    },
                )
            };
            if hi.is_none() && (0..4).any(|i| vertex(i + 4)[2] - vertex(i)[2] < 1. - 1e-7) {
                return Err("Öffnung schneidet den Wandkopf".into());
            }
            let faces = [
                [0, 2, 3, 1],
                [4, 5, 7, 6],
                [0, 1, 5, 4],
                [2, 6, 7, 3],
                [0, 4, 6, 2],
                [1, 3, 7, 5],
            ]
            .into_iter()
            .flat_map(|[a, b, c, d]| [[a, b, c].map(vertex), [a, c, d].map(vertex)])
            .collect();
            let mut body = crate::geometrie::body(w.token.clone(), "WAND".into(), faces);
            if !valid(&body) || !crate::geometrie::closed(&body.mesh) {
                return Err("Profilnetz fehlerhaft".into());
            }
            body.part = format!("BIM-10 · Abschnitt {}", out.len() + 1);
            if let Some(t) = tie {
                body.part.push_str(&format!(
                    " · {} · Bauteiloberkante {:.2} bis {:.2} mm",
                    t.label,
                    (4..8).map(|i| vertex(i)[2]).fold(f64::INFINITY, f64::min),
                    body.hi[2]
                ))
            }
            out.push(body)
        }
        Ok(())
    };
    let mut prev = [0.; 2];
    for (a, b, lo, hi) in holes {
        strip(prev, a, 0., None)?;
        strip(a, b, 0., Some(lo))?;
        strip(a, b, hi, None)?;
        prev = b;
    }
    strip(prev, [len; 2], 0., None)?;
    Ok(out)
}

#[test]
fn bogen_mit_laibung() -> R<()> {
    use crate::plan::{Bauteil, Pt};
    let w = Bauteil {
        a: Pt::default(),
        b: Pt { x: 4., y: 0. },
        token: "W".into(),
        local: Some(1),
        art: "Wand".into(),
        geschoss: 0,
        dicke: 0.2,
        hoehe: 3.,
        bezug: None,
    };
    let profile = json!({"bow":0.5,"lean":0.1,"end_depth":0.3,"end_height":4.0,"openings":{"2":{"start":0.05,"end":0.05}}});
    let parts = bodies(&w, 0., &profile, &[(2, [1.5, 2.5, 0., 2.])], None)?;
    let gap = |z| {
        let probe = volumen::block(
            "X",
            "Test",
            String::new(),
            [1.99, 0.5 + z * 0.1, z],
            [2.01, 0.52 + z * 0.1, z + 0.02],
        );
        parts
            .iter()
            .map(|b| measure(b, &probe).1)
            .fold(f64::INFINITY, f64::min)
    };
    assert!(gap(1.) > 400.);
    assert!(gap(2.5) < 0.);
    Ok(())
}
