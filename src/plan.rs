//! Eingaben kommen entweder aus dem mitgelieferten Teststand oder aus genau einer .kplan.
//! Das Original wird nie als Fachentwurf verwendet oder verändert.
use crate::kplan;
#[path = "planbau.rs"]
mod bau;
use bau::*;
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Bezug {
    pub projekt_id: String,
    pub revision: String,
    pub digest: String,
    pub beispiel: bool,
}
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone)]
pub struct Bauteil {
    pub token: String,
    pub local: Option<u32>,
    pub art: String,
    pub geschoss: usize,
    pub a: Pt,
    pub b: Pt,
    pub dicke: f64,
    pub hoehe: f64,
    pub bezug: Option<String>,
}
impl Bauteil {
    pub fn laenge(&self) -> f64 {
        (self.b.x - self.a.x).hypot(self.b.y - self.a.y)
    }
    pub fn label(&self) -> String {
        format!("{} · {}", self.art, self.token)
    }
}
#[derive(Clone)]
pub struct Plan {
    pub raummodell: ansicht3d::plan::Grundlage,
    pub raumkennung: String,
    pub bau: Bau,
    pub volumes: crate::koord::volumen::Volumes,
    pub source_path: Option<std::path::PathBuf>,
    pub snapshot: Option<(String, String, String)>,
    pub name: String,
    pub bezug: Bezug,
    pub teile: Vec<Bauteil>,
    pub ebenen: Vec<String>,
    pub aktiv: usize,
}
#[derive(Deserialize)]
struct Header {
    #[serde(rename = "modelId")]
    modell: Option<String>,
    #[serde(default)]
    other: Vec<Entry>,
    book: Book,
    levels: Vec<Vec<u32>>,
}
#[derive(Deserialize)]
struct Book {
    #[serde(default)]
    decken: Decks,
    #[serde(default)]
    volumes: crate::koord::volumen::Volumes,
    meta: Meta,
    #[serde(default)]
    house: Option<Haus>,
}
#[derive(Deserialize, Default)]
struct Decks {
    #[serde(default)]
    liste: std::collections::BTreeMap<u32, crate::koord::volumen::Decke>,
}
#[derive(Deserialize)]
struct Meta {
    #[serde(rename = "modelId")]
    model_id: Option<String>,
    #[serde(rename = "snapshotHash")]
    snapshot_hash: Option<String>,
    project: String,
    uid: String,
    revision: String,
}
#[derive(Deserialize)]
struct Haus {
    #[serde(default)]
    levels: Vec<Floor>,
    roof: Option<Plate>,
    #[serde(default)]
    stairs: Vec<Stair>,
    active: usize,
    #[serde(default)]
    datum: Datum,
}
#[derive(Deserialize, Default)]
struct Datum {
    #[serde(default)]
    offset: f64,
    #[serde(default)]
    ground: usize,
    #[serde(default)]
    names: std::collections::BTreeMap<usize, String>,
}
#[derive(Deserialize)]
struct Teil {
    #[serde(default)]
    parameters: serde_json::Value,
    item: Element,
}
#[derive(Deserialize)]
struct Element {
    id: u32,
    kind: String,
    a: Pt,
    b: Pt,
    thick: f64,
    height: f64,
    host: u32,
    sill: Option<f64>,
    #[serde(default)]
    back_swing: bool,
}
fn art(klasse: &str) -> (&str, &str) {
    match klasse {
        "WALL" => ("wall", "Wand"),
        "DOOR" => ("door", "Tür"),
        "WINDOW" => ("window", "Fenster"),
        "LINE" => ("line", "Linie"),
        "DIM" => ("dim", "Maß"),
        "CIRCLE" => ("circle", "Kreis"),
        "AIRTERMINAL" => ("air", "Luftauslass"),
        "LIGHTFIXTURE" => ("light", "Leuchte"),
        _ => ("", "Unbekannt"),
    }
}
pub const BEISPIEL: &str = include_str!("../beispiele/PLAN-P27.json");
impl Plan {
    pub fn beispiel() -> Self {
        let d: serde_json::Value = serde_json::from_str(BEISPIEL).expect("PLAN-Beispiel");
        let s = &d["base"]["structure"];
        let mut teile = Vec::new();
        for (k, art) in [
            ("columns", "Stütze"),
            ("beams", "Träger"),
            ("roof", "Dachstab"),
            ("walls", "Wand"),
            ("slabs", "Decke"),
        ] {
            for o in s[k].as_array().expect("Baugruppe") {
                let slab = k == "slabs";
                let wert = |v: &serde_json::Value| v.as_f64().unwrap_or_default();
                let punkt = |p: &str| Pt {
                    x: wert(&o[p][0]),
                    y: wert(&o[p][1]),
                };
                let z = if slab {
                    wert(&o["topM"])
                } else {
                    wert(&o["a"][2])
                };
                let geschoss = if k == "columns" {
                    usize::from(z > 0.)
                } else {
                    usize::from(z > 4.)
                };
                teile.push(Bauteil {
                    local: None,
                    token: o["id"].as_str().unwrap().into(),
                    art: art.into(),
                    geschoss,
                    a: punkt(if slab { "from" } else { "a" }),
                    b: punkt(if slab { "to" } else { "b" }),
                    dicke: if slab {
                        wert(&o["topM"]) - wert(&o["bottomM"])
                    } else {
                        wert(&o["bM"]).max(wert(&o["thicknessM"]))
                    },
                    hoehe: wert(&o["hM"]).max(wert(&o["topM"]) * f64::from(k == "walls")),
                    bezug: None,
                });
            }
        }
        Self {
            raummodell: ansicht3d::plan::Grundlage::beispiel(BEISPIEL),
            raumkennung: d["base"]["modelId"].as_str().unwrap_or_default().into(),
            bau: Default::default(),
            volumes: Default::default(),
            source_path: None,
            snapshot: Some((
                d["base"]["modelId"].as_str().unwrap().into(),
                d["base"]["revisionId"].as_str().unwrap().into(),
                d["snapshotHash"].as_str().unwrap().into(),
            )),
            name: "Campus Lindenhof".into(),
            bezug: Bezug {
                projekt_id: d["base"]["projectId"].as_str().unwrap().into(),
                revision: d["base"]["revisionId"].as_str().unwrap().into(),
                digest: d["snapshotHash"].as_str().unwrap().into(),
                beispiel: true,
            },
            teile,
            ebenen: vec!["EG".into(), "1. OG".into()],
            aktiv: 0,
        }
    }
    pub fn oeffnen(path: &Path, stop: &AtomicBool) -> Result<Self, String> {
        let (bild, rev) = kplan::load(path, stop)?;
        // Das geprüfte Abbild wird genau einmal gelesen. Die Ansicht hat
        // keinen eigenen Dateizugriff und erhält nur die Objektgeometrie.
        let raummodell = ansicht3d::plan::Grundlage::kplan(
            &bild.project,
            bild.rows.iter().map(|(token, row)| ansicht3d::plan::Zeile {
                token,
                geschoss: row.floor,
                lokal: row.local,
                klasse: &row.class,
                wand: row.host.as_deref(),
                daten: &row.payload,
            }),
            rev.number,
            &rev.digest,
        );
        let mut h: Header = serde_json::from_slice(&bild.project)
            .map_err(|e| format!("Projektkopf unbekannt. {e}"))?;
        let raumkennung = h
            .modell
            .as_ref()
            .or(h.book.meta.model_id.as_ref())
            .unwrap_or(&h.book.meta.uid)
            .clone();
        let n = h.levels.len();
        if !(1..=512).contains(&n) || h.book.meta.uid.trim().is_empty() {
            return Err("Projekt- oder Geschosskennung fehlt.".into());
        }
        let default_datum = Datum::default();
        let (aktiv, datum) = h
            .book
            .house
            .as_ref()
            .map(|b| (b.active, &b.datum))
            .unwrap_or((0, &default_datum));
        if aktiv >= n || datum.ground >= n {
            return Err("Unbekanntes aktives Geschoss.".into());
        }
        let ebenen = (0..n)
            .map(|i| {
                datum
                    .names
                    .get(&i)
                    .cloned()
                    .unwrap_or_else(|| match i.cmp(&datum.ground) {
                        std::cmp::Ordering::Equal => "EG".into(),
                        std::cmp::Ordering::Less => format!("{}. UG", datum.ground - i),
                        std::cmp::Ordering::Greater => format!("{}. OG", i - datum.ground),
                    })
            })
            .collect();
        let mut ids = std::collections::HashSet::new();
        for (i, level) in h.levels.iter().enumerate() {
            for id in level {
                if !ids.insert((i, *id)) {
                    return Err("Doppelte Objektkennung im Geschoss.".into());
                }
            }
        }
        h.book.volumes.identities(
            h.other
                .iter()
                .map(|e| e.token.as_str())
                .chain(bild.rows.keys().map(String::as_str)),
        )?;
        let mut bau = Bau::read(&h, &bild)?;
        let mut local_keys = Vec::new();
        for (index, mut d) in std::mem::take(&mut h.book.decken.liste) {
            let slot = format!("decke/{}", d.id);
            if d.id == 0 || index != d.id {
                return Err(format!("Widersprüchliche Deckenkennung · {slot}"));
            }
            d.key = match h.other.iter().find(|e| e.slot == slot) {
                Some(e) if e.kind == "SLAB" => e.token.clone(),
                Some(_) => return Err(format!("Falsche Objektart · {slot}")),
                None => {
                    let key = format!("local:{}/{slot}", h.book.meta.uid);
                    if bild.rows.contains_key(&key) || h.other.iter().any(|e| e.token == key) {
                        return Err(format!("Mehrdeutige lokale Referenz · {slot}"));
                    }
                    local_keys.push(key.clone());
                    key
                }
            };
            h.book.volumes.ceilings.push(d);
        }
        h.book
            .volumes
            .identities(local_keys.iter().map(String::as_str))?;
        let mut teile = Vec::with_capacity(bild.rows.len());
        for (token, row) in &bild.rows {
            if stop.load(Ordering::Relaxed) {
                return Err("Öffnen abgebrochen.".into());
            }
            let object = serde_json::from_slice::<Teil>(&row.payload)
                .map_err(|err| format!("Objekt {token} ist unlesbar. {err}"))?;
            let e = object.item;
            let (kind, typ) = art(&row.class);
            if kind.is_empty()
                || kind != e.kind
                || row.local != e.id
                || !ids.remove(&(row.floor as usize, row.local))
                || [e.a.x, e.a.y, e.b.x, e.b.y, e.height, e.thick]
                    .iter()
                    .any(|v| !v.is_finite() || v.abs() > 100_000.)
            {
                return Err(format!(
                    "Die Zuordnung oder Geometrie von {token} stimmt nicht."
                ));
            }
            if matches!(kind, "door" | "window") {
                let wall = row
                    .host
                    .as_ref()
                    .and_then(|k| bild.rows.get(k))
                    .ok_or_else(|| format!("Wand fehlt für {token}."))?;
                bau.opening(
                    token,
                    &object.parameters,
                    &e,
                    row.host.as_deref().unwrap(),
                    &h.book.meta.uid,
                    &wall.payload,
                    h.book.volumes.forms.contains_key(&wall.local),
                )?;
                if wall.floor != row.floor || wall.class != "WALL" || wall.local != e.host {
                    return Err(format!("Widersprüchliche Wand für {token}."));
                }
            }
            teile.push(Bauteil {
                local: Some(e.id),
                token: token.clone(),
                art: typ.into(),
                geschoss: row.floor as usize,
                a: e.a,
                b: e.b,
                dicke: e.thick,
                hoehe: e.height,
                bezug: row.host.clone(),
            })
        }
        if !ids.is_empty() {
            return Err("Der Plan enthält unaufgelöste Referenzen.".into());
        }
        for (token, s) in &bau.stairs {
            teile.push(Bauteil {
                local: None,
                token: token.clone(),
                art: "Treppenlauf".into(),
                geschoss: s.lower,
                a: s.start,
                b: s.end,
                dicke: s.width,
                hoehe: 0.,
                bezug: None,
            });
        }
        let meta = h.book.meta;
        Ok(Self {
            raummodell,
            raumkennung,
            bau,
            volumes: h.book.volumes,
            source_path: Some(path.to_owned()),
            snapshot: meta
                .model_id
                .zip(meta.snapshot_hash)
                .filter(|(m, h)| {
                    !m.trim().is_empty()
                        && !meta.revision.trim().is_empty()
                        && h.len() == 71
                        && h.starts_with("sha256:")
                        && h[7..]
                            .bytes()
                            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
                })
                .map(|(m, h)| (m, meta.revision.clone(), h)),
            name: meta.project,
            bezug: Bezug {
                projekt_id: meta.uid,
                revision: format!("{} · Stand {}", meta.revision, rev.number),
                digest: rev.digest,
                beispiel: false,
            },
            ebenen,
            aktiv,
            teile,
        })
    }
    pub fn anzahl(&self, typ: &str) -> usize {
        self.teile.iter().filter(|v| v.art == typ).count()
    }
    pub fn index(&self, token: &str) -> Option<usize> {
        self.teile.iter().position(|v| v.token == token)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gemeinsamer_stand() {
        let p = Plan::beispiel();
        assert_eq!(p.bezug.revision, "P27");
        assert_eq!(p.teile.len(), 111);
        assert_eq!(p.anzahl("Wand"), 2);
        assert_eq!(p.teile[p.index("UZ-04").unwrap()].laenge(), 6.);
        let request: serde_json::Value =
            serde_json::from_str(include_str!("../beispiele/uebergabe.json")).unwrap();
        assert_eq!(request["request"]["snapshotHash"], p.bezug.digest);
        assert_eq!(request["request"]["appId"], crate::profil::ID);
    }
}
