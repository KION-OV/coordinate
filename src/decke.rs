//! BIM-12. Jeder Belag folgt der Summe der darunterliegenden Gefälle.
use super::*;
use abschluss::{check, contains, edges, inside, intersect, signed_area, xy, xyz};
use glam::DVec2 as P;
#[derive(Clone, Deserialize)]
pub(crate) struct Decke {
    pub id: u32,
    #[serde(skip)]
    pub key: String,
    ebene: Option<usize>,
    unterkante: Option<f64>,
    typ: Option<Build>,
    #[serde(default)]
    kontur: Vec<Pt>,
    #[serde(default)]
    gefaelle: Vec<Slope>,
    #[serde(default)]
    oeffnungen: Vec<Hole>,
    #[serde(default)]
    raender: Vec<Edge>,
}
#[derive(Clone, Deserialize)]
struct Build {
    schichten: Vec<Layer>,
}
#[derive(Clone, Deserialize)]
struct Layer {
    stoff: String,
    dicke: f64,
}
#[derive(Clone, Deserialize)]
struct Slope {
    schicht: usize,
    tiefpunkt: Pt,
    richtung: Pt,
    neigung: f64,
}
#[derive(Clone, Deserialize)]
struct Hole {
    kontur: Vec<Pt>,
    schichten: Option<Vec<usize>>,
}
#[derive(Clone, Deserialize)]
struct Edge {
    kante: usize,
    schicht: usize,
    art: Value,
}
impl Decke {
    pub(crate) fn label(&self) -> String {
        format!(
            "Decke {} · {}",
            self.id,
            if self.key.starts_with("local:") {
                "lokaler Projektbezug"
            } else {
                "PLAN"
            }
        )
    }
    fn outline(&self, i: usize) -> R<Vec<P>> {
        let r: Vec<_> = self.kontur.iter().map(xy).collect();
        check(&r)?;
        let orientation = signed_area(&r).signum();
        let mut offsets = vec![0.; r.len()];
        for e in self.raender.iter().filter(|e| e.schicht == i) {
            let get = |s: &str| {
                e.art[s]
                    .as_f64()
                    .filter(|v| *v >= 0.)
                    .ok_or("Randmaß fehlt")
            };
            offsets[e.kante] = match e.art["art"].as_str() {
                Some("buendig") => 0.,
                Some("ruecksprung") => get("abstand")?,
                Some("randstreifen") => get("dicke")?,
                Some("ueberstand") => -get("mass")?,
                _ => return Err("Randart unbekannt".into()),
            };
        }
        let line = |k: usize| {
            let dir = (r[(k + 1) % r.len()] - r[k]).normalize();
            (r[k] + dir.perp() * orientation * offsets[k], dir)
        };
        let mut points = vec![];
        for k in 0..r.len() {
            let prev = (k + r.len() - 1) % r.len();
            let (a, u) = line(prev);
            let (b, v) = line(k);
            let det = u.perp_dot(v);
            if det.abs() < 1e-9 {
                if (offsets[k] - offsets[prev]).abs() > 1e-8 {
                    points.push(r[k] + u.perp() * orientation * offsets[prev]);
                }
                points.push(b)
            } else {
                points.push(a + u * ((b - a).perp_dot(v) / det))
            }
        }
        check(&points)?;
        if signed_area(&points) * orientation <= 0. {
            return Err("Randversatz zu groß".into());
        }
        Ok(points)
    }
    pub(super) fn geometry(&self, p: &Plan, form: &Form) -> R<Vec<Body>> {
        let z = form
            .elevation(p, self.ebene.ok_or("Ebene fehlt")?)?
            .ok_or("Höhe fehlt")?
            + self.unterkante.ok_or("Unterkante fehlt")?;
        let layers = &self.typ.as_ref().ok_or("Deckentyp fehlt")?.schichten;
        let n = layers.len();
        let mut seen = HashSet::new();
        if n == 0
            || layers.iter().any(|l| l.dicke <= 0.)
            || self
                .gefaelle
                .iter()
                .any(|g| g.schicht >= n || xy(&g.richtung).length() < 1e-9)
            || self.raender.iter().any(|e| {
                e.schicht >= n || e.kante >= self.kontur.len() || !seen.insert((e.schicht, e.kante))
            })
            || self.oeffnungen.iter().any(|h| {
                h.schichten
                    .as_ref()
                    .is_some_and(|s| s.is_empty() || s.iter().any(|&i| i >= n))
            })
        {
            return Err("Schichten, Rand oder Gefälle ungültig".into());
        }
        let height = |i: usize, q: P| {
            z + layers[..i].iter().map(|l| l.dicke).sum::<f64>()
                + self
                    .gefaelle
                    .iter()
                    .filter(|g| g.schicht < i)
                    .map(|g| g.neigung * (q - xy(&g.tiefpunkt)).dot(xy(&g.richtung).normalize()))
                    .sum::<f64>()
        };
        let mut parts = vec![];
        for (i, l) in layers.iter().enumerate() {
            let mut rings = vec![self.outline(i)?];
            for hole in self
                .oeffnungen
                .iter()
                .filter(|h| h.schichten.as_ref().is_none_or(|s| s.contains(&i)))
            {
                let h: Vec<_> = hole.kontur.iter().map(xy).collect();
                check(&h)?;
                if !contains(&rings[0], &h)
                    || rings[1..]
                        .iter()
                        .any(|r| intersect(r, &h) || inside(r, h[0]) || inside(&h, r[0]))
                {
                    return Err(format!(
                        "Öffnung berührt Rand oder andere Öffnung in Schicht {}",
                        i + 1
                    ));
                }
                rings.push(h)
            }
            let mut coords = vec![];
            let mut holes = vec![];
            let mut faces = vec![];
            let pair = |q: P| [xyz(q, height(i, q)), xyz(q, height(i + 1, q))];
            for (j, r) in rings.iter().enumerate() {
                if j > 0 {
                    holes.push(coords.len() / 2)
                }
                for (a, b) in edges(r) {
                    coords.extend(a.to_array());
                    let [x, y] = pair(a);
                    let [u, v] = pair(b);
                    if y[2] <= x[2] {
                        return Err("Gefälle ergibt nichtpositive Dicke".into());
                    }
                    faces.extend([[x, u, v], [x, v, y]])
                }
            }
            let at = |k: usize| pair(P::new(coords[2 * k], coords[2 * k + 1]));
            for tri in earcutr::earcut(&coords, &holes, 2)
                .map_err(|_| "Triangulierung fehlgeschlagen")?
                .chunks_exact(3)
            {
                let [a, b] = at(tri[0]);
                let [c, d] = at(tri[1]);
                let [e, f] = at(tri[2]);
                faces.extend([[a, e, c], [b, d, f]]);
            }
            if !crate::geometrie::closed(&faces) {
                return Err("Schichtnetz offen".into());
            }
            let mut body = crate::geometrie::body(self.key.clone(), "BIM12".into(), faces);
            if !valid(&body) {
                return Err("Schichtkörper ungültig".into());
            }
            body.part = format!("{} · Schicht {} · {}", self.label(), i + 1, l.stoff);
            parts.push(body);
        }
        Ok(parts)
    }
}
