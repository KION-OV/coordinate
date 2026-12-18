//! Originalbezüge und Maße in Metern, ohne Ersatzkennungen.
use super::*;
use std::collections::{BTreeMap, HashSet};
#[derive(Deserialize)]
pub(super) struct Entry {
    pub(super) slot: String,
    pub(super) kind: String,
    pub(super) token: String,
}
#[derive(Deserialize)]
pub(super) struct Floor {
    clear: Option<f64>,
    plate: Option<Plate>,
}
#[derive(Deserialize)]
pub(super) struct Plate {
    #[serde(default)]
    outline: Vec<Pt>,
    slab: Option<f64>,
    finish: Option<f64>,
}
impl Plate {
    fn depth(&self) -> Option<f64> {
        Some(self.slab.filter(|x| *x > 0.)? + self.finish.filter(|x| *x >= 0.)?)
    }
}
#[derive(Clone, Deserialize)]
pub struct Stair {
    pub lower: usize,
    pub start: Pt,
    pub end: Pt,
    pub width: f64,
    pub margin: f64,
    pub rises: usize,
    pub covered: usize,
}
impl Stair {
    pub fn hole(&self) -> Result<Vec<Pt>, String> {
        let (dx, dy) = (self.end.x - self.start.x, self.end.y - self.start.y);
        let l = dx.hypot(dy);
        if !(3..=48).contains(&self.rises)
            || self.covered > self.rises - 2
            || !(0.4..=4.).contains(&self.width)
            || !(0.0..=0.4).contains(&self.margin)
            || !(0.5..=24.).contains(&l)
            || !(0.04..=1.5).contains(&(l / (self.rises - 1) as f64))
            || dx.abs().min(dy.abs()) > 1e-8
        {
            return Err("Treppenöffnung ungültig".into());
        }
        let t = self.covered as f64 / (self.rises - 1) as f64;
        let r = (self.width / 2. + self.margin) / l;
        let (a, b) = (
            self.start.x + t * dx + dy * r,
            self.start.y + t * dy - dx * r,
        );
        let (c, d) = (self.end.x - dy * r, self.end.y + dx * r);
        Ok(vec![
            Pt { x: a, y: b },
            Pt { x: c, y: b },
            Pt { x: c, y: d },
            Pt { x: a, y: d },
        ])
    }
}
#[derive(Clone, Default)]
pub struct Bau {
    pub ground: usize,
    pub z: Vec<Option<f64>>,
    pub storeys: Vec<Option<String>>,
    pub clear: Vec<Option<f64>>,
    pub layers: Vec<Layer>,
    pub stairs: BTreeMap<String, Stair>,
    pub doors: BTreeMap<String, (bool, bool)>,
    pub cuts: BTreeMap<String, [f64; 4]>,
    pub missing: Vec<String>,
}
#[derive(Clone)]
pub struct Layer {
    pub roof: bool,
    pub id: String,
    pub level: usize,
    pub kind: &'static str,
    pub bottom: f64,
    pub top: f64,
    pub rings: Vec<Vec<Pt>>,
}
impl Bau {
    pub(super) fn read(h: &Header, img: &kplan::Image) -> Result<Self, String> {
        let n = h.levels.len();
        let mut out = Self {
            z: vec![None; n],
            storeys: vec![None; n],
            clear: vec![None; n],
            ..Default::default()
        };
        let mut seen = HashSet::new();
        let mut slots = BTreeMap::new();
        for e in &h.other {
            if e.token.trim().is_empty()
                || img.rows.contains_key(&e.token)
                || !seen.insert(&e.token)
                || slots.insert(e.slot.as_str(), e).is_some()
            {
                return Err(format!("Mehrdeutige PLAN-Identität bei {}", e.slot));
            }
        }
        let get = |slot: String, kind: &str| -> Result<Option<String>, String> {
            match slots.get(slot.as_str()) {
                Some(e) if e.kind == kind => Ok(Some(e.token.clone())),
                Some(_) => Err(format!("Falsche Objektart bei {slot}")),
                None => Ok(None),
            }
        };
        for i in 0..n {
            out.storeys[i] = get(format!("storey/{i}"), "BUILDINGSTOREY")?;
            if out.storeys[i].is_none() {
                out.missing
                    .push(format!("Geschoss {} · PLAN-Kennung fehlt", i + 1))
            }
        }
        let Some(house) = &h.book.house else {
            return Ok(out);
        };
        if house.levels.len() > n {
            return Err("Geschosszuordnung widersprüchlich".into());
        }
        let g = house.datum.ground;
        out.ground = g;
        if !house.levels.is_empty() {
            out.z[g] = Some(house.datum.offset);
        }
        for (i, f) in house.levels.iter().enumerate() {
            out.clear[i] = f.clear.filter(|c| *c > 0.)
        }
        let step = |i: usize| -> Option<f64> {
            Some(out.clear[i]? + house.levels.get(i + 1)?.plate.as_ref()?.depth()?)
        };
        for i in g..n - 1 {
            out.z[i + 1] = out.z[i].zip(step(i)).map(|(z, d)| z + d)
        }
        for i in (0..g).rev() {
            out.z[i] = out.z[i + 1].zip(step(i)).map(|(z, d)| z - d)
        }
        let mut lower = HashSet::new();
        for stair in &house.stairs {
            if !lower.insert(stair.lower) {
                return Err("Mehrere Treppen zum selben PLAN-Anschluss".into());
            }
            stair.hole()?;
            let key = format!("stair/{}", stair.lower);
            if let Some(id) = get(key.clone(), "STAIR")? {
                out.stairs.insert(id, stair.clone());
            } else {
                out.missing
                    .push(format!("{key} · Treppenlauf gesperrt, PLAN-Kennung fehlt"));
            }
            if stair.lower >= n - 1 {
                return Err("Treppenloch ohne oberes Geschoss".into());
            }
        }
        if h.other.iter().any(|e| {
            (e.kind == "STAIR" || e.slot.starts_with("stair/"))
                && !out.stairs.contains_key(&e.token)
        }) {
            return Err("Treppenkennung ohne zugehörigen PLAN-Lauf".into());
        }
        for i in 0..=n {
            let roof = i == n;
            let level = i.min(n - 1);
            let slot = if roof {
                "roof-slab".to_owned()
            } else {
                format!("slab/{i}")
            };
            let plate = if roof {
                house.roof.as_ref()
            } else {
                house.levels.get(i).and_then(|f| f.plate.as_ref())
            };
            let Some(p) = plate.filter(|p| p.depth().is_some() && p.outline.len() >= 3) else {
                out.missing
                    .push(format!("{slot} · Plattenmaße oder Umriss fehlen"));
                continue;
            };
            let mut rings = vec![p.outline.clone()];
            if !roof {
                for stair in house.stairs.iter().filter(|s| s.lower + 1 == i) {
                    rings.push(stair.hole()?)
                }
            }
            let base = if roof {
                out.clear[level]
            } else {
                Some(-p.depth().unwrap())
            };
            let Some(bottom) = base else {
                out.missing.push("Dach · lichte Höhe fehlt".into());
                continue;
            };
            let middle = bottom + p.slab.unwrap();
            let top = middle + p.finish.unwrap();
            for (key, kind, a, b) in [
                (slot, "SLAB", bottom, if roof { top } else { middle }),
                (format!("floor/{level}"), "COVERING", middle, top),
            ] {
                if kind == "COVERING" && (roof || b <= a) {
                    continue;
                }
                if let Some(id) = get(key.clone(), kind)? {
                    out.layers.push(Layer {
                        roof,
                        id,
                        level,
                        kind,
                        bottom: a,
                        top: b,
                        rings: rings.clone(),
                    })
                } else {
                    out.missing.push(format!("{key} · PLAN-Kennung fehlt"))
                }
            }
        }
        Ok(out)
    }
    pub(super) fn opening(
        &mut self,
        token: &str,
        params: &serde_json::Value,
        e: &Element,
        host: &str,
        project: &str,
        wall: &[u8],
        profile: bool,
    ) -> Result<(), String> {
        let w = serde_json::from_slice::<Teil>(wall)
            .map_err(|e| e.to_string())?
            .item;
        let (dx, dy) = (w.b.x - w.a.x, w.b.y - w.a.y);
        let l = dx.hypot(dy);
        if l <= 0. {
            return Ok(());
        }
        let u = |p: Pt| ((p.x - w.a.x) * dx + (p.y - w.a.y) * dy) / l;
        let (a, b) = (u(e.a), u(e.b));
        let o = &params["opening"];
        let bad = || format!("Öffnung {token} widerspricht der Wand oder den PLAN-Maßen");
        if o["host"]["token"].as_str().is_some_and(|x| x != host)
            || o["host"]["project"].as_str().is_some_and(|x| x != project)
        {
            return Err(bad());
        }
        if e.kind == "door" {
            if o["reversed"].as_bool().is_some_and(|v| v != (a > b))
                || o["back_swing"].as_bool().is_some_and(|v| v != e.back_swing)
            {
                return Err(format!(
                    "Tür {token} · Anschlag und Öffnungsrichtung widersprechen PLAN"
                ));
            }
            self.doors.insert(token.into(), (a > b, e.back_swing));
        }
        let Some(sill) = o["sill"].as_f64().or(e.sill) else {
            return Ok(());
        };
        if [e.a, e.b]
            .iter()
            .any(|p| ((p.x - w.a.x) * dy - (p.y - w.a.y) * dx).abs() > 1e-7 * l)
            || [
                ("center", (a + b) / 2.),
                ("width", (a - b).abs()),
                ("height", e.height),
                ("sill", e.sill.unwrap_or(sill)),
            ]
            .iter()
            .any(|(k, v)| o[*k].as_f64().is_some_and(|x| (x - v).abs() > 1e-7))
        {
            return Err(bad());
        }
        if a.min(b) < -1e-7
            || a.max(b) > l + 1e-7
            || sill < 0.
            || (!profile && sill + e.height > w.height + 1e-7)
        {
            return Err(bad());
        }
        self.cuts.insert(
            token.into(),
            [
                a.min(b).max(0.),
                a.max(b).min(l),
                sill,
                if profile {
                    sill + e.height
                } else {
                    (sill + e.height).min(w.height)
                },
            ],
        );
        Ok(())
    }
}
