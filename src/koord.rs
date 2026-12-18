//! Lokale Registrierung, geometrische Prüfung und revisionsübergreifende Themen.
use crate::{anzeige::band, bcf, design::*, ifc, plan::Plan};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::Write,
    path::Path,
};
fn empty_mesh(m: &Vec<crate::geometrie::Face>) -> bool {
    m.is_empty()
}
pub type V = [f64; 3];
type R<T> = Result<T, String>;
pub fn hash(data: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(data))
}
pub fn uuid(s: &str) -> String {
    let h = hash(s.as_bytes());
    let h = &h[7..];
    format!(
        "{}-{}-5{}-a{}-{}",
        &h[..8],
        &h[8..12],
        &h[13..16],
        &h[17..20],
        &h[20..32]
    )
}
fn is_false(x: &bool) -> bool {
    !*x
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Body {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub part: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub open: bool,
    #[serde(default, skip_serializing_if = "empty_mesh")]
    pub mesh: std::sync::Arc<Vec<crate::geometrie::Face>>,
    pub id: String,
    pub kind: String,
    pub lo: V,
    pub hi: V,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Model {
    source: String,
    origin: V,
    name: String,
    revision: String,
    hash: String,
    factor: f64,
    refs: [V; 2],
    bodies: Shared<Body>,
    skipped: Shared<String>,
    shift: V,
    turn: i32,
    #[serde(default, skip_serializing_if = "zero_angle")]
    angle: f64,
    confirmed: bool,
}
fn zero_angle(value: &f64) -> bool {
    *value == 0.
}
fn rot([x, y, z]: V, n: i32) -> V {
    match n.rem_euclid(4) {
        1 => [-y, x, z],
        2 => [-x, -y, z],
        3 => [y, -x, z],
        _ => [x, y, z],
    }
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dist(a: V, b: V) -> f64 {
    sub(a, b).iter().map(|x| x * x).sum::<f64>().sqrt()
}
impl Model {
    fn at(&self, p: V) -> V {
        let [x, y, z] = rot(p, self.turn);
        let (s, c) = self.angle.to_radians().sin_cos();
        let q = [x * c - y * s, x * s + y * c, z];
        std::array::from_fn(|i| q[i] + self.shift[i])
    }
    fn residual(&self, target: [V; 2]) -> f64 {
        (0..2)
            .map(|i| dist(target[i], self.at(self.refs[i])))
            .fold(0., f64::max)
    }
    fn suggest(&mut self, t: [V; 2]) {
        let a = sub(self.refs[1], self.refs[0]);
        let b = sub(t[1], t[0]);
        let degrees = (b[1].atan2(b[0]) - a[1].atan2(a[0])).to_degrees();
        self.turn = ((degrees / 90.).round() as i32).rem_euclid(4);
        self.angle = degrees - (degrees / 90.).round() * 90.;
        if self.angle.abs() < 1e-10 {
            self.angle = 0.
        }
        self.shift = [0.; 3];
        self.shift = sub(t[0], self.at(self.refs[0]));
        self.confirmed = false
    }
    fn placed(&self, b: &Body) -> Body {
        if self.angle != 0. || !b.mesh.is_empty() {
            let mut body = crate::geometrie::body(
                b.id.clone(),
                b.kind.clone(),
                crate::geometrie::faces(b)
                    .into_iter()
                    .map(|t| t.map(|p| self.at(p)))
                    .collect(),
            );
            body.open = b.open;
            body.part.clone_from(&b.part);
            return body;
        }
        let (a, c) = (self.at(b.lo), self.at(b.hi));
        Body {
            lo: std::array::from_fn(|i| a[i].min(c[i])),
            hi: std::array::from_fn(|i| a[i].max(c[i])),
            ..b.clone()
        }
    }
}
#[derive(Deserialize)]
struct Link {
    name: String,
    revision: String,
    file: String,
    hash: String,
    refs: [String; 2],
}
#[derive(Deserialize)]
struct Delivery {
    project: String,
    plan_digest: String,
    target_m: [V; 2],
    links: [Link; 2],
    wall_base_m: BTreeMap<String, f64>,
    request: Option<Value>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Hit {
    pub key: String,
    pub pair: [String; 2],
    pub models: [String; 2],
    pub point: V,
    pub gap: f64,
    pub shapes: [Body; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Issue {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replacement: Option<[String; 2]>,
    #[serde(default)]
    pub zoom: f64,
    #[serde(default)]
    pub elevation: bool,
    rule: Option<(u32, [String; 2])>,
    #[serde(default)]
    counts: [usize; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    plan_z: Option<[f64; 2]>,
    pub guid: String,
    pub title: String,
    pub note: String,
    pub owner: String,
    pub comments: BTreeMap<String, String>,
    pub hits: Vec<Hit>,
    pub status: String,
    pub log: Vec<String>,
    pub closed: bool,
    pub reason: String,
    pub until: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Stand {
    #[serde(default)]
    previous: BTreeMap<String, (String, V, i32, f64)>,
    #[serde(default)]
    suspended_run: Option<String>,
    #[serde(default)]
    remote: [Option<cde::Source>; 2],
    #[serde(default)]
    pub rules: BTreeMap<String, (u32, [String; 2])>,
    #[serde(default)]
    form: lieferung::Form,
    #[serde(default)]
    bound: Option<Value>,
    #[serde(default)]
    direct: bool,
    #[serde(default)]
    pending: bool,
    models: Vec<Model>,
    target: [V; 2],
    request: Option<Value>,
    rule: u32,
    classes: [String; 2],
    run: Option<String>,
    issues: Shared<Issue>,
    selected: usize,
    returns: BTreeMap<String, Value>,
}
#[derive(Default)]
pub struct View {
    mapping: BTreeMap<(String, String, String), (String, String)>,
    registration: Option<(String, TextureHandle)>,
    cde: cde::Session,
    author: String,
    reply: String,
    job: Option<lauf::Job>,
    ai: astra::Client,
    preview: Option<(String, TextureHandle)>,
    paths: [String; 2],
    object: String,
    rule_name: String,
    delivery: Option<std::path::PathBuf>,
    path: String,
    pub msg: String,
    filter: String,
    matches: Option<(String, HashSet<String>)>,
    hit: usize,
}
fn load(path: &Path, limit: u64) -> R<Vec<u8>> {
    let m = fs::metadata(path).map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > limit {
        return Err("Datei fehlt oder ist zu groß".into());
    }
    fs::read(path).map_err(|e| e.to_string())
}
fn fresh(path: &Path, bytes: &[u8]) -> R<()> {
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())?;
    if fs::read(path).map_err(|e| e.to_string())? != bytes {
        return Err("Dateiprüfung fehlgeschlagen".into());
    }
    Ok(())
}
fn check_request(p: &Plan, r: &Value) -> R<()> {
    let Some((model, rev, snapshot)) = &p.snapshot else {
        return Err(
            "PLAN liefert noch keine bestätigte Snapshot-Identität. Rückgabe gesperrt.".into(),
        );
    };
    let mut seen = HashSet::new();
    if r.as_object().map(|v| v.len()) != Some(11)
        || r["schemaVersion"] != "kionov.plan-handoff/1"
        || r["source"] != "KIONOV.plan"
        || r["appId"] != "coordinate"
        || r["scope"] != "federation"
        || r["tool"] != "draftTopic"
        || r["projectId"] != p.bezug.projekt_id
        || r["modelId"] != *model
        || r["revisionId"] != *rev
        || r["snapshotHash"] != *snapshot
        || !r["operationId"]
            .as_str()
            .is_some_and(|x| !x.trim().is_empty())
        || !r["focus"].as_array().is_some_and(|a| {
            a.iter().all(|v| {
                v.as_str()
                    .is_some_and(|x| !x.trim().is_empty() && seen.insert(x))
            })
        })
    {
        return Err("Auftrag passt nicht zum PLAN-Stand.".into());
    }
    Ok(())
}
fn measure(a: &Body, b: &Body) -> (V, f64) {
    if !a.mesh.is_empty() || !b.mesh.is_empty() {
        return crate::geometrie::measure(a, b);
    }
    bounds(a, b)
}
fn bounds(a: &Body, b: &Body) -> (V, f64) {
    let lo: V = std::array::from_fn(|i| a.lo[i].max(b.lo[i]));
    let hi: V = std::array::from_fn(|i| a.hi[i].min(b.hi[i]));
    let d = sub(lo, hi);
    let max = d.into_iter().fold(f64::NEG_INFINITY, f64::max);
    (
        std::array::from_fn(|i| (lo[i] + hi[i]) / 2.),
        if max <= 0. {
            max
        } else {
            dist(d.map(|x| x.max(0.)), [0.; 3])
        },
    )
}
fn valid(b: &Body) -> bool {
    !b.id.is_empty()
        && b.mesh
            .iter()
            .flatten()
            .all(|v| (0..3).all(|i| v[i] >= b.lo[i] && v[i] <= b.hi[i]))
        && (0..3).all(|i| {
            b.lo[i].abs() < 1e12
                && b.hi[i].abs() < 1e12
                && (b.lo[i] < b.hi[i] || b.open && !b.mesh.is_empty() && b.lo[i] == b.hi[i])
        })
}
fn empty_plan(p: &Plan, target: [V; 2]) -> R<Model> {
    Ok(Model {
        source: p.bezug.projekt_id.clone(),
        origin: [0.; 3],
        name: "PLAN".into(),
        revision: p.bezug.revision.clone(),
        hash: p.bezug.digest.clone(),
        factor: 1000.,
        refs: target,
        bodies: Default::default(),
        skipped: Default::default(),
        shift: [0.; 3],
        turn: 0,
        angle: 0.,
        confirmed: true,
    })
}
impl Stand {
    pub fn validate(&self, p: &Plan) -> R<()> {
        if self.models.is_empty()
            && self.run.is_none()
            && self
                .issues
                .iter()
                .all(|q| !q.hits.is_empty() && q.hits.iter().all(|h| h.shapes.iter().all(valid)))
        {
            return Ok(());
        }
        if self.run.is_some() && self.models.len() == 3 && !p.bezug.beispiel {
            ergaenzung::verify(p, &self.form.extras, &self.models[0])?;
            if !self.form.details.is_empty() {
                p.volumes.resolved(p, &self.form)?;
            }
        }
        if self.run.is_some() && self.models.len() == 3 && !p.bezug.beispiel {
            let parts = self.models[0]
                .bodies
                .iter()
                .map(|b| (&b.id, &b.kind, &b.part))
                .collect::<HashSet<_>>();
            for q in self.issues.iter().filter(|q| q.active()) {
                for h in &q.hits {
                    let a = &h.shapes[0];
                    if h.pair[0] != a.id
                        || h.pair[1] != h.shapes[1].id
                        || h.models[0] == h.models[1]
                        || (h.models[0] == "PLAN" && !parts.contains(&(&a.id, &a.kind, &a.part)))
                    {
                        return Err(
                            "Treffer passt nicht zu den Bauteilen. Lieferung erneut prüfen.".into(),
                        );
                    }
                }
            }
        }
        if let Some(m) = self.models.first() {
            for b in &m.bodies {
                if (b.kind == "STAIR" && !p.bau.stairs.contains_key(&b.id))
                    || (matches!(b.kind.as_str(), "DOORLEAF" | "DOORFRAME" | "DOORSWING")
                        && !p.bau.doors.contains_key(&b.id))
                {
                    return Err(format!("{} · PLAN-Zuordnung für {} fehlt", b.id, b.kind));
                }
            }
        }
        if self.models.len() != 3
            || self.models[0].hash != p.bezug.digest
            || self.models[0].name != "PLAN"
            || dist(
                [self.target[0][0], self.target[0][1], 0.],
                [self.target[1][0], self.target[1][1], 0.],
            ) < 1.
            || self.models.iter().any(|m| {
                !(0..=3).contains(&m.turn)
                    || m.name.trim().is_empty()
                    || m.revision.trim().is_empty()
                    || m.bodies.iter().any(|b| !valid(b))
            })
            || self
                .issues
                .iter()
                .any(|i| i.hits.is_empty() || i.hits.iter().any(|h| !h.shapes.iter().all(valid)))
        {
            return Err("Unvollständige Modelle, Bezugspunkte oder Vorgänge".into());
        }
        Ok(())
    }
    fn ready(&self) -> bool {
        !self.pending
            && self.models.len() == 3
            && self
                .models
                .iter()
                .all(|m| m.confirmed && m.residual(self.target) <= 1.)
    }
    fn live_plan(&self, p: &Plan) -> R<()> {
        if p.bezug.beispiel {
            return Ok(());
        }
        let file = p.source_path.as_ref().ok_or("PLAN-Datei fehlt")?;
        let latest = Plan::oeffnen(file, &std::sync::atomic::AtomicBool::new(false))?;
        if latest.bezug != p.bezug || latest.snapshot != p.snapshot {
            return Err("PLAN geändert. Projekt erneut öffnen.".into());
        }
        Ok(())
    }
    fn current(&self, p: &Plan, v: &View) -> R<()> {
        if p.bezug.beispiel {
            return Ok(());
        }
        self.live_plan(p)?;
        if self.direct {
            return self.check_direct(p, v);
        }
        let path = v.delivery.as_ref().ok_or(
            "Bitte die Lieferung erneut laden, damit die IFC-Prüfwerte bestätigt werden können.",
        )?;
        let mut check = Self {
            form: self.form.clone(),
            ..Self::default()
        };
        check.import(p, path)?;
        if check.request != self.request
            || check.target != self.target
            || check.models.iter().zip(&self.models).any(|(a, b)| {
                a.hash != b.hash
                    || a.name != b.name
                    || a.revision != b.revision
                    || a.refs != b.refs
                    || a.bodies != b.bodies
            })
        {
            return Err("Lieferung geändert. Neu laden und prüfen.".into());
        }
        Ok(())
    }
    fn import(&mut self, p: &Plan, path: &Path) -> R<()> {
        if p.bezug.beispiel {
            return Err("Für echte Lieferungen zuerst .kplan öffnen.".into());
        }
        let d: Delivery =
            serde_json::from_slice(&load(path, 2_000_000)?).map_err(|e| e.to_string())?;
        if d.project != p.bezug.projekt_id || d.plan_digest != p.bezug.digest {
            return Err("Lieferung gehört zu einem anderen PLAN-Stand.".into());
        }
        let target = d.target_m.map(|a| a.map(|v| v * 1000.));
        let mut models = vec![self.form.plan(p, target, &d.wall_base_m)?];
        for l in d.links {
            if Path::new(&l.file).file_name().and_then(|s| s.to_str()) != Some(&l.file)
                || !l.file.to_lowercase().ends_with(".ifc")
                || l.file.contains([':', '/', '\\'])
                || models.iter().any(|m| m.name == l.name)
            {
                return Err("Zwei eindeutige Fachmodelle im Lieferordner erforderlich".into());
            }
            let file = path.with_file_name(l.file);
            if file.is_symlink() {
                return Err("Keine verlinkten Dateien".into());
            }
            let b = load(&file, 64_000_000)?;
            if hash(&b) != l.hash {
                return Err(format!("{} · IFC-Prüfwert weicht ab", l.name));
            }
            let (factor, refs, bodies, skipped, source, origin) = ifc::read(
                std::str::from_utf8(&b).map_err(|_| "IFC bitte als UTF-8 speichern")?,
                &l.refs,
            )?;
            models.push(Model {
                source,
                origin,
                name: l.name,
                revision: l.revision,
                hash: l.hash,
                factor,
                refs,
                bodies: bodies.into(),
                skipped: skipped.into(),
                shift: [0.; 3],
                turn: 0,
                angle: 0.,
                confirmed: false,
            })
        }
        models[1..].sort_by(|a, b| a.name.cmp(&b.name));
        let next = Self {
            target,
            models,
            previous: self.placements(),
            suspended_run: None,
            remote: Default::default(),
            request: d.request,
            direct: false,
            pending: false,
            run: None,
            ..self.clone()
        };
        next.validate(p)?;
        *self = next;
        Ok(())
    }
    fn demo(&mut self, p: &Plan, mode: usize) -> R<()> {
        if !p.bezug.beispiel {
            return Err("Nur im Beispiel verfügbar".into());
        }
        let target = [[0.; 3], [6000., 0., 0.]];
        let mut models = vec![empty_plan(p, target)?];
        for j in 0..2 {
            let mut bodies = vec![];
            for i in 0..7 {
                let n = if i == 0 {
                    3
                } else if i < 4 {
                    2
                } else {
                    1
                };
                for k in 0..if j == 0 { 1 } else { n } {
                    if i == 0 && j == 1 && mode == 2 {
                        continue;
                    }
                    let x = i as f64 * 4000.;
                    let y = k as f64 * 300.;
                    let z = if mode == 1 && i == 0 { 2650. } else { 2780. };
                    let (id, kind, lo, hi) = if j == 0 {
                        (
                            if i == 0 {
                                "UZ-04".into()
                            } else {
                                format!("UZ-{i}B")
                            },
                            "IFCBEAM",
                            [x - 175., -500., 2700.],
                            [x + 175., 1000., 3250.],
                        )
                    } else {
                        (
                            if i == 0 {
                                "LK-12".into()
                            } else {
                                format!("LK-{i}A")
                            },
                            "IFCDUCTSEGMENT",
                            [x - 1500., y - 100., z - 300.],
                            [x + 1500., y + 100., z],
                        )
                    };
                    bodies.push(Body {
                        part: String::new(),
                        open: false,
                        mesh: Default::default(),
                        id,
                        kind: kind.into(),
                        lo,
                        hi,
                    })
                }
            }
            let mut refs = target;
            if j == 1 && mode == 3 {
                for r in &mut refs {
                    r[2] += 3200.
                }
                for b in &mut bodies {
                    b.lo[2] += 3200.;
                    b.hi[2] += 3200.
                }
            }
            models.push(Model {
                source: "Test".into(),
                origin: [0.; 3],
                name: ["Tragwerk", "Lüftung"][j].into(),
                revision: format!("Test {mode}"),
                hash: hash(&serde_json::to_vec(&bodies).unwrap()),
                factor: 1.,
                refs,
                bodies: bodies.into(),
                skipped: Default::default(),
                shift: [0.; 3],
                turn: 0,
                angle: 0.,
                confirmed: false,
            })
        }
        if self.models.is_empty() {
            self.rule = 50
        }
        self.models = models;
        self.target = target;
        self.run = None;
        self.request = Some(
            serde_json::from_str::<Value>(include_str!("../beispiele/uebergabe.json")).unwrap()
                ["request"]
                .clone(),
        );
        Ok(())
    }
}

#[path = "arbeitsplatz.rs"]
mod arbeitsplatz;
#[path = "pruefung.rs"]
mod pruefung;

impl Stand {
    pub fn history_only(self, base: &crate::plan::Bezug) -> R<Self> {
        if self.models.first().is_none_or(|m| m.hash != base.digest)
            || self.issues.is_empty()
            || self
                .issues
                .iter()
                .any(|q| q.hits.is_empty() || q.hits.iter().any(|h| !h.shapes.iter().all(valid)))
        {
            return Err("Vorstand ohne gültige Vorgänge".into());
        }
        Ok(Self {
            previous: self.placements(),
            issues: self.issues,
            rules: self.rules,
            form: self.form,
            returns: self.returns,
            rule: self.rule,
            classes: self.classes,
            ..Default::default()
        })
    }
    pub fn verify_run(&self) -> R<()> {
        if self
            .run
            .as_ref()
            .is_some_and(|x| !self.ready() || *x != self.signature())
        {
            return Err("Prüfstand stimmt nicht mit Modell und Regeln überein.".into());
        }
        Ok(())
    }
}
#[cfg(test)]
#[path = "faelle.rs"]
mod faelle;

#[path = "lieferung.rs"]
mod lieferung;

#[path = "astra.rs"]
mod astra;
impl Hit {
    pub fn role(&self) -> &str {
        if self.models[0] != "PLAN" {
            return "";
        }
        if let Some(key) = self.shapes[0].manual_key() {
            return key;
        }
        match self.shapes[0].kind.as_str() {
            "LANDING" => "Podestfläche",
            "FURNITURE" => "Möbel",
            "BIM12" => "Mehrschichtdecke",
            "DORMER" => "Gaube",
            "ROOFLIGHT" => "Dachfenster",
            "HANDRAIL" => "Handlauf",
            "RAILING" => "Geländer",
            "TURNSTAIR" => "Podesttreppe",
            "GABLE" => "Giebel und Dachrand",
            "BASEMENTSLAB" => "Kellerplatte",
            "BASEMENTWALL" => "Kellerwand",
            "FOOTING" => "Fundament",
            "FREEPLATE" => "Freie Platte",
            "ROOF" => "Dachaufbau",
            "STAIR" => "Treppenlauf",
            "DOORFRAME" => "Türzarge",
            "DOORLEAF" => "Türblatt geschlossen",
            "DOORSWING" => "Schwenkbereich",
            _ => "",
        }
    }
    pub fn measurement(&self) -> String {
        let text = self.distance_text();
        if self.role().is_empty() && !self.shapes[0].part.starts_with("BIM-10") {
            return text;
        }
        let part = &self.shapes[0].part;
        if self.role() == "Schwenkbereich" && self.gap < 0. {
            return format!("{part} · Bewegung behindert");
        }
        format!("{part} · {text}")
    }
    fn distance_text(&self) -> String {
        if self.shapes.iter().any(|b| b.open) {
            return format!("Flächenabstand {:.3} mm · Volumen offen", self.gap.max(0.));
        }
        if self.gap < 0. && self.shapes.iter().any(|b| !b.mesh.is_empty()) {
            "Durchdringung · Netzprüfung".into()
        } else if self.gap < 0. {
            format!("Überdeckung {:.2} mm", -self.gap)
        } else {
            format!("Abstand {:.2} mm", self.gap)
        }
    }
}
impl Issue {
    pub fn state(&self) -> &str {
        if self.active() && self.hits.iter().any(|h| h.shapes.iter().any(|b| b.open)) {
            "Fläche · Volumen offen"
        } else if self.closed {
            "Geschlossen"
        } else if self.active() && !self.comments.is_empty() {
            "Rückmeldung"
        } else if self.active() && !self.owner.trim().is_empty() {
            "Zugewiesen"
        } else {
            &self.status
        }
    }
}
impl Stand {
    pub fn can_propose(&self) -> bool {
        !self.pending
            && self.loaded()
            && (!self.ready()
                || self.run.is_some() && self.issues.get(self.selected).is_some_and(|q| q.active()))
    }
}

#[path = "lauf.rs"]
mod lauf;

#[path = "index.rs"]
mod index;

// Ein Lesezugriff teilt unveränderte Listen mit der Historie.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct Shared<T>(std::sync::Arc<Vec<T>>);
impl<T> Default for Shared<T> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<T> From<Vec<T>> for Shared<T> {
    fn from(v: Vec<T>) -> Self {
        Self(v.into())
    }
}
impl<T: PartialEq> PartialEq for Shared<T> {
    fn eq(&self, b: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &b.0) || self.0 == b.0
    }
}
impl<T> std::ops::Deref for Shared<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        &self.0
    }
}
impl<T: Clone> std::ops::DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        std::sync::Arc::make_mut(&mut self.0)
    }
}
impl<'a, T> IntoIterator for &'a Shared<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[path = "cde.rs"]
mod cde;

impl Stand {
    fn accept_bcf(&mut self, bytes: &[u8]) -> R<usize> {
        let topics = bcf::topics(bytes).map_err(|e| e.to_string())?;
        let mut updated = self.issues.clone();
        let mut added = 0;
        for guid in topics {
            let q = updated
                .iter_mut()
                .find(|q| q.guid == guid)
                .ok_or_else(|| format!("Unbekanntes BCF-Thema {guid}. Keine Änderung."))?;
            added += bcf::feedback(bytes, q).map_err(|e| e.to_string())?;
        }
        self.issues = updated;
        Ok(added)
    }
}

impl Stand {
    fn placements(&self) -> BTreeMap<String, (String, V, i32, f64)> {
        let mut values = self.previous.clone();
        for m in self
            .models
            .iter()
            .skip(1)
            .filter(|m| m.confirmed && m.residual(self.target) <= 1.)
        {
            values.insert(
                m.name.clone(),
                (m.revision.clone(), m.shift, m.turn, m.angle),
            );
        }
        values
    }
    fn pending_update(&mut self) {
        if self.run.is_some() {
            self.suspended_run = self.run.take()
        }
        self.pending = true
    }
}

pub fn plan_check(p: &Plan) -> R<Value> {
    let m = lieferung::Form::default().plan(p, [[0.; 3]; 2], &BTreeMap::new())?;
    Ok(
        json!({"elevationM":p.bau.z,"storeys":p.bau.storeys,"openings":p.bau.cuts.len(),"layers":p.bau.layers.len(),"bodies":m.bodies.len(),"missing":p.bau.missing,"unchecked":m.skipped,"roofDetails":m.bodies.iter().filter(|b|matches!(b.kind.as_str(),"ROOF"|"DORMER"|"ROOFLIGHT"|"LANDING")||b.part.contains(" · Dach ")).map(|b|json!({"object":b.id,"part":b.part,"open":b.open,"bottomMm":b.lo[2],"topMm":b.hi[2]})).collect::<Vec<_>>(),"ceilingLayers":m.bodies.iter().filter(|b|b.kind=="BIM12").count(),"furnitureParts":m.bodies.iter().filter(|b|b.kind=="FURNITURE").count(),"uncheckedSupplements":m.skipped.iter().filter(|s|s.starts_with("Prüfumfang")).count(),"freeBodies":p.volumes.bodies.len(),"volumeInventory":p.volumes.inventory(&m),"guardParts":m.bodies.iter().filter(|b|matches!(b.kind.as_str(),"HANDRAIL"|"RAILING")).count(),"stairFlights":p.bau.stairs.len(),"stairParts":m.bodies.iter().filter(|b|b.kind=="STAIR").count(),"doorLeaves":m.bodies.iter().filter(|b|b.kind=="DOORLEAF").count(),"swingZones":m.bodies.iter().filter(|b|b.kind=="DOORSWING").count(),"wallParts":m.bodies.iter().filter(|b|b.kind=="WAND").count()}),
    )
}

#[path = "ausbau.rs"]
mod ausbau;

#[path = "ergaenzung.rs"]
mod ergaenzung;
#[path = "volumen.rs"]
pub(crate) mod volumen;

#[path = "zuordnung.rs"]
mod zuordnung;
