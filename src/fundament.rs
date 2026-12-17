//! Höhenbezüge der PLAN-Gründung. Eine als Gründung markierte Platte bleibt ein einzelner Körper.
use super::*;
#[derive(Default, Clone, Deserialize)]
pub(crate) struct Set {
    #[serde(default)]
    pub items: Vec<Footing>,
    #[serde(default)]
    bases: Vec<Base>,
}
#[derive(Clone, Deserialize)]
struct Base {
    kind: String,
    key: String,
}
#[derive(Clone, Deserialize)]
struct Step {
    at: f64,
    depth: f64,
}
#[derive(Clone, Deserialize)]
struct Tie {
    token: String,
    number: u32,
    start: f64,
    end: f64,
    side: f64,
}
#[derive(Clone, Deserialize)]
pub(crate) struct Footing {
    pub id: String,
    pub label: String,
    base: Base,
    form: String,
    a: Pt,
    b: Pt,
    width: f64,
    depth: f64,
    drop: f64,
    #[serde(default)]
    steps: Vec<Step>,
    tie: Option<Tie>,
}
impl Base {
    fn datum(&self, p: &Plan, form: &Form, m: &Model) -> R<Option<f64>> {
        let token = &self.key;
        match self.kind.as_str() {
            "level" => match p.bau.storeys.iter().position(|v| v.as_ref() == Some(token)) {
                Some(i) => form.elevation(p, i),
                None => Ok(None),
            },
            "floor" | "body" => {
                let class = if self.kind == "floor" {
                    if !p
                        .bau
                        .layers
                        .iter()
                        .any(|l| &l.id == token && !l.roof && l.kind == "SLAB")
                    {
                        return Ok(None);
                    }
                    "SLAB"
                } else {
                    "FREEPLATE"
                };
                Ok(m.bodies
                    .iter()
                    .find(|b| &b.id == token && b.kind == class)
                    .map(|b| b.lo[2] / 1000.))
            }
            _ => Ok(None),
        }
    }
}
impl Set {
    pub(super) fn add(&self, p: &Plan, form: &Form, m: &mut Model) -> R<()> {
        for base in &self.bases {
            if base.datum(p, form, m)?.is_none() {
                m.skipped.push(format!(
                    "{} · Gründungsplatte ohne auflösbaren Bezug",
                    base.key
                ))
            }
        }
        for f in &self.items {
            let Some(z) = f.base.datum(p, form, m)? else {
                m.skipped.push(format!(
                    "{} · Fundament ungeprüft, Bezug {} fehlt",
                    f.id, f.base.key
                ));
                continue;
            };
            let err = || {
                format!(
                    "{} · Fundamentachse, Wandbindung oder Abtreppung ungültig",
                    f.id
                )
            };
            let xy = |p: Pt| glam::DVec2::new(p.x, p.y);
            let (a, b) = (xy(f.a), xy(f.b));
            let len = a.distance(b);
            if !(0.1 - 1e-7..=5000.).contains(&len)
                || !(0.08..=100.).contains(&f.width)
                || !(0.08..=50.).contains(&f.depth)
                || !(0.0..=200.).contains(&f.drop)
                || f.steps.len() > 48
                || !matches!(f.form.as_str(), "pad" | "strip")
                || f.form == "pad" && (!f.steps.is_empty() || f.tie.is_some())
            {
                return Err(err());
            }
            if let Some(t) = &f.tie {
                let Some(w) = p.teile.iter().find(|w| {
                    w.token == t.token
                        && w.local == Some(t.number)
                        && w.art == "Wand"
                        && w.laenge() > 1e-7
                }) else {
                    return Err(err());
                };
                let axis = (xy(w.b) - xy(w.a)).normalize();
                let shift = axis.perp() * t.side;
                if a.distance(xy(w.a) + axis * t.start + shift) > 1e-7
                    || b.distance(xy(w.b) - axis * t.end + shift) > 1e-7
                {
                    return Err(err());
                }
            }
            let at = |s: f64| {
                let v = a.lerp(b, s / len);
                [v.x, v.y, z - f.drop]
            };
            let (mut start, mut depth) = (0., f.depth);
            for (i, next) in f
                .steps
                .iter()
                .map(Some)
                .chain(std::iter::once(None))
                .enumerate()
            {
                let end = next.map_or(len, |q| q.at);
                if end - start < 0.05 - 1e-7 || end > len || !(0.08..=50.).contains(&depth) {
                    return Err(err());
                }
                let name = format!("{} · Abschnitt {} · Bezug {}", f.label, i + 1, f.base.key);
                m.bodies.push(beam(
                    &f.id,
                    "FOOTING",
                    name,
                    at(start),
                    at(end),
                    f.width,
                    depth,
                    0.,
                )?);
                if let Some(q) = next {
                    start = end;
                    depth = q.depth;
                }
            }
        }
        Ok(())
    }
}
impl Footing {
    pub(super) fn reference(&self) -> &str {
        &self.base.key
    }
}
