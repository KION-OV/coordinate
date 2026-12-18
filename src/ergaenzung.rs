//! Manuelle Zusatzgeometrie gehört immer zu genau einem realen PLAN-Objekt.
use super::*;
use lieferung::numbers;
use volumen::{beam, block};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug, Default)]
enum Shape {
    #[default]
    Rail,
    Guard,
    Box,
    Profile,
}
impl Shape {
    fn name(self) -> &'static str {
        match self {
            Self::Rail => "Handlauf",
            Self::Guard => "Geländer mit Pfosten",
            Self::Box => "Aufbau als Quader",
            Self::Profile => "Geneigtes Profil",
        }
    }
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Debug)]
pub(super) struct Extra {
    key: String,
    host: String,
    shape: Shape,
    name: String,
    source: String,
    start: String,
    end: String,
    profile: String,
    posts: String,
    confirmed: String,
}
impl Body {
    pub(super) fn manual_key(&self) -> Option<&str> {
        if !matches!(self.kind.as_str(), "HANDRAIL" | "RAILING" | "BUILDUP") {
            return None;
        }
        self.part
            .strip_prefix("Ergänzung ")?
            .split_once(" · ")
            .map(|(key, _)| key)
    }
    pub(super) fn category(&self) -> String {
        if matches!(self.kind.as_str(), "DORMER" | "ROOFLIGHT") {
            if let Some(cut) = self.part.split(" · ").nth(1) {
                return format!("{} {cut}", self.kind);
            }
        }
        if let Some(key) = self.manual_key() {
            format!("{} {key}", self.kind)
        } else {
            self.kind.clone()
        }
    }
}
fn hosts(p: &Plan) -> BTreeMap<&str, String> {
    let mut list = BTreeMap::new();
    for x in &p.teile {
        if !matches!(x.art.as_str(), "Linie" | "Kreis" | "Maß") {
            list.insert(
                x.token.as_str(),
                format!("{} · {}", p.ebenen[x.geschoss], x.art),
            );
        }
    }
    for x in &p.bau.layers {
        list.insert(x.id.as_str(), format!("{} · {}", p.ebenen[x.level], x.kind));
    }
    for x in &p.volumes.bodies {
        list.insert(x.id.as_str(), x.label.clone());
    }
    for f in &p.volumes.footings.items {
        list.insert(f.id.as_str(), format!("Fundament · {}", f.label));
    }
    for d in &p.volumes.ceilings {
        list.insert(&d.key, d.label());
    }
    for item in &p.volumes.furniture {
        list.insert(item.id.as_str(), "Möbel".into());
    }
    for t in &p.volumes.turns {
        list.insert(t.id.as_str(), "Podesttreppe".into());
        if t.guard.enabled {
            list.insert(t.guard.id.as_str(), "Geländer".into());
        }
    }
    list
}
impl Extra {
    fn proof(&self, p: &Plan) -> String {
        let mut entry = self.clone();
        entry.confirmed.clear();
        hash(&serde_json::to_vec(&(&p.bezug, entry)).unwrap())
    }
    fn parts(&self, p: &Plan, list: &BTreeMap<&str, String>) -> R<Vec<Body>> {
        if !list.contains_key(self.host.as_str()) {
            return Err("Vorhandenes Bezugsobjekt wählen.".into());
        }
        if self.name.trim().is_empty()
            || self.source.trim().is_empty()
            || self.name.len() > 128
            || self.source.len() > 512
        {
            return Err("Bezeichnung und kurzen Maßbeleg angeben.".into());
        }
        let a: V = numbers(&self.start)?;
        let b: V = numbers(&self.end)?;
        if a.iter().chain(&b).any(|x| x.abs() > 1e6) {
            return Err("Projektkoordinaten in Metern prüfen.".into());
        }
        let id = &self.host;
        let label = |part: &str| {
            format!(
                "Ergänzung {} {} · {} · {} · {} · {}",
                part.split_whitespace().next().unwrap_or("Profil"),
                self.key,
                self.name,
                part,
                self.source,
                p.bezug.revision
            )
        };
        if self.shape == Shape::Box {
            if (0..3).any(|i| b[i] - a[i] < 0.001) {
                return Err(
                    "Maximum muss in allen Achsen mindestens 1 mm über dem Minimum liegen.".into(),
                );
            }
            return Ok(vec![block(id, "BUILDUP", label("Aufbau"), a, b)]);
        }
        let [width, depth] = numbers::<2>(&self.profile)?;
        if !(1.0..=10000.).contains(&width) || !(1.0..=10000.).contains(&depth) {
            return Err("Breite und Höhe in mm prüfen (1 bis 10 000).".into());
        }
        let profile = self.shape == Shape::Profile;
        let mut result = vec![beam(
            id,
            if profile { "BUILDUP" } else { "HANDRAIL" },
            label(if profile { "Profil" } else { "Handlauf" }),
            a,
            b,
            width / 1000.,
            depth / 1000.,
            0.,
        )?];
        if self.shape == Shape::Guard {
            let [height, size, max] = numbers::<3>(&self.posts)?;
            if height <= depth
                || height > 10000.
                || size < 1.
                || size > 1000.
                || max < size
                || max > 10000.
            {
                return Err("Pfostenhöhe, quadratischen Querschnitt und maximalen Achsabstand in mm prüfen.".into());
            }
            let n = ((a[0] - b[0]).hypot(a[1] - b[1]) * 1000. / max).ceil() as usize;
            if n > 1000 || n == 0 {
                return Err("Länge und Achsabstand ergeben keine handhabbare Pfostenzahl.".into());
            }
            let r = size / 2000.;
            for j in 0..=n {
                let [x, y, z] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * j as f64 / n as f64);
                result.push(block(
                    id,
                    "RAILING",
                    label(&format!("Pfosten {}", j + 1)),
                    [x - r, y - r, z - height / 1000.],
                    [x + r, y + r, z - depth / 1000.],
                ));
            }
        }
        Ok(result)
    }
}
pub(super) fn add(p: &Plan, extras: &[Extra], m: &mut Model) -> R<()> {
    let list = hosts(p);
    let mut keys = HashSet::new();
    let mut geometry = HashSet::new();
    for e in extras {
        if e.key.is_empty() || !keys.insert(&e.key) {
            return Err("Doppelte Ergänzungskennung".into());
        }
        if e.confirmed != e.proof(p) {
            return Err(format!(
                "{} · Ergänzung für diese Revision prüfen oder entfernen.",
                e.name
            ));
        }
        let parts = e.parts(p, &list)?;
        let b = &parts[0];
        let key = serde_json::to_string(&(&e.host, &b.kind, b.lo, b.hi, &b.mesh)).unwrap();
        if !geometry.insert(key) {
            return Err(format!(
                "{} · Doppelter Prüfkörper am selben Objekt",
                e.name
            ));
        }
        m.bodies.extend(parts);
    }
    for id in p.bau.stairs.keys().chain(
        p.volumes
            .turns
            .iter()
            .filter(|t| !t.guard.enabled)
            .map(|t| &t.id),
    ) {
        if !extras
            .iter()
            .any(|e| &e.host == id && e.shape == Shape::Guard)
        {
            m.skipped.push(format!(
                "Prüfumfang · {id} · Geländer und Pfosten ohne vollständigen Beleg, ungeprüft"
            ));
        }
    }
    Ok(())
}
pub(super) fn preview(ui: &mut Ui, parts: &[Body], axis: usize) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().max(80.), 130.), Sense::hover());
    let pen = ui.painter_at(r);
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for b in parts {
        for i in 0..3 {
            lo[i] = lo[i].min(b.lo[i]);
            hi[i] = hi[i].max(b.hi[i]);
        }
    }
    let x = usize::from(axis == 2 && hi[1] - lo[1] > hi[0] - lo[0]);
    let scale = ((r.width() - 16.) as f64 / (hi[x] - lo[x]).max(1.))
        .min(114. / (hi[axis] - lo[axis]).max(1.));
    let at = |p: V| {
        r.center()
            + vec2(
                ((p[x] - (lo[x] + hi[x]) * 0.5) * scale) as f32,
                ((p[axis] - (lo[axis] + hi[axis]) * 0.5) * scale * if axis == 2 { -1. } else { 1. })
                    as f32,
            )
    };
    pen.text(
        r.left_top(),
        Align2::LEFT_TOP,
        if axis == 1 {
            "XY"
        } else if x == 0 {
            "XZ"
        } else {
            "YZ"
        },
        FontId::proportional(11.),
        TEAL,
    );
    for b in parts {
        for t in crate::geometrie::faces(b) {
            pen.add(eframe::egui::Shape::convex_polygon(
                t.map(at).to_vec(),
                TEAL.linear_multiply(0.35),
                Stroke::new(0.6_f32, TEAL),
            ));
        }
    }
}
pub(super) fn editor(ui: &mut Ui, p: &Plan, entries: &mut Vec<Extra>) -> bool {
    let mut changed = false;
    ui.collapsing("Geländer und Aufbauten · lokale Ergänzungen",|ui|{
    ui.label("Projektkoordinaten in m. Handlauf und Profil von Mitte Oberkante A nach B, Querschnitt quer und senkrecht. Pfosten gleichmäßig einschließlich beider Enden.");
    ui.label("Nur belegte Bauteile ergänzen. Unbekannte Aufbauten bleiben ungeprüft. Klassen HANDRAIL, RAILING und BUILDUP verwenden den Mindestabstand des Prüfsatzes.");
    let list=hosts(p);
    for t in &p.volumes.turns{
        if t.guard.enabled{ui.label(format!("PLAN · Geländer {} · Treppe {}",t.guard.id,t.id));}
    }
    let mut remove=None;
    for (i,e) in entries.iter_mut().enumerate(){
        ui.push_id(i,|ui|{
            let old=e.clone();
            ui.separator();
            ui.label(format!("{} · {}",e.key,e.name));
            ComboBox::from_id_salt("shape").selected_text(e.shape.name()).show_ui(ui,|ui|{
                for s in [Shape::Rail,Shape::Guard,Shape::Box,Shape::Profile]{ui.selectable_value(&mut e.shape,s,s.name());}
            });
            ComboBox::from_id_salt("host").selected_text(list.get(e.host.as_str()).cloned().unwrap_or_else(||"Bezugsobjekt wählen".into())).show_ui(ui,|ui|{
                for (&id,label) in &list{ui.selectable_value(&mut e.host,id.into(),format!("{label} · {id}"));}
            });
            ui.label(&e.host);
            let mut field=|s:&mut String,label:&str|{ui.horizontal_wrapped(|ui|{ui.label(label);ui.add(TextEdit::singleline(s).desired_width(230.));});};
            field(&mut e.name,"Bezeichnung");
            field(&mut e.source,"Maßbeleg und Stand");
            field(&mut e.start,if e.shape==Shape::Box{"Minimum X Y Z (m)"}else{"A · X Y Z (m)"});
            field(&mut e.end,if e.shape==Shape::Box{"Maximum X Y Z (m)"}else{"B · X Y Z (m)"});
            if e.shape!=Shape::Box{field(&mut e.profile,"Breite Höhe (mm)");}
            if e.shape==Shape::Guard{field(&mut e.posts,"Gesamthöhe Pfostenbreite max. Achsabstand (mm)");}
            if *e!=old{e.confirmed.clear()}
            match e.parts(p,&list){
                Err(msg)=>{ui.colored_label(RED,msg);}
                Ok(parts)=>{
                    ui.label(format!("{} Körper · Grundriss und Höhenansicht",parts.len()));
                    preview(ui,&parts,1);preview(ui,&parts,2);
                    let proof=e.proof(p);
                    if e.confirmed==proof{ui.colored_label(TEAL,format!("Bestätigt · {}",p.bezug.revision));}
                    else if ui.button("Bezug und Maße für diesen PLAN-Stand bestätigen").clicked(){e.confirmed=proof;}
                }
            }
            if ui.button("Ergänzung entfernen").clicked(){remove=Some(i)}
            changed|=*e!=old;
        });
    }
    if let Some(i)=remove{entries.remove(i);changed=true}
    if ui.button("Ergänzung anlegen").clicked(){
        let key=uuid(&format!("{}:{}:{}",p.bezug.digest,entries.len(),chrono::Utc::now()));
        entries.push(Extra{key:key[..12].to_string(),..Default::default()});changed=true;
    }
 });
    changed
}
pub(super) fn verify(p: &Plan, extras: &[Extra], model: &Model) -> R<()> {
    let mut expected = empty_plan(p, model.refs)?;
    add(p, extras, &mut expected)?;
    if expected
        .bodies
        .iter()
        .ne(model.bodies.iter().filter(|b| b.manual_key().is_some()))
    {
        return Err("Ergänzungen und Prüfkörper stimmen nicht überein. Neu einlesen.".into());
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn beleg_abstand_und_wiederoeffnen() -> R<()> {
    let mut p = Plan::beispiel();
    let mut e = Extra {
        host: "UZ-04".into(),
        key: "test-01".into(),
        shape: Shape::Guard,
        name: "Lauf A".into(),
        source: "Testaufmaß 1".into(),
        start: "0 0 1".into(),
        end: "2 0 1".into(),
        profile: "40 45".into(),
        posts: "1000 40 1000".into(),
        confirmed: String::new(),
    };
    let target = [[0.; 3], [1000., 0., 0.]];
    let mut m = empty_plan(&p, target)?;
    assert!(add(&p, &[e.clone()], &mut m).is_err());
    e.confirmed = e.proof(&p);
    add(&p, &[e.clone()], &mut m)?;
    assert_eq!(m.bodies.len(), 4);
    let mut side = empty_plan(&p, target)?;
    side.name = "Lüftung".into();
    side.bodies.push(block(
        "kanal",
        "IFCDUCTSEGMENT",
        "".into(),
        [0.2, 0.07, 0.96],
        [0.4, 0.2, 1.1],
    ));
    let mut other = empty_plan(&p, target)?;
    other.name = "ELT".into();
    let mut s = Stand {
        models: vec![m, side, other],
        rule: 50,
        classes: ["HANDRAIL".into(), "IFCDUCTSEGMENT".into()],
        target,
        ..Default::default()
    };
    s.form.extras.push(e.clone());
    s.run_checks(&p)?;
    assert!(s.issues.is_empty());
    s.rule = 51;
    s.run_checks(&p)?;
    let q = &s.issues[0];
    assert_eq!(q.hits.len(), 1);
    assert_eq!(q.hits[0].gap, 50.);
    assert!(q.hits[0].measurement().contains("Testaufmaß 1"));
    let file = std::env::temp_dir().join(format!("coord-beleg-{}.json", std::process::id()));
    let draft = crate::entwurf::Stand {
        koord: s.clone(),
        ..Default::default()
    };
    crate::entwurf::speichern(&file, &p, &draft)?;
    let copy = crate::entwurf::lesen(&file, &p)?;
    fs::remove_file(file).unwrap();
    assert_eq!(copy.koord, s);
    e.end = "2 0 1.5".into();
    assert!(add(&p, &[e.clone()], &mut empty_plan(&p, target)?).is_err());
    e.confirmed = e.proof(&p);
    let mut sloped = empty_plan(&p, target)?;
    add(&p, &[e.clone()], &mut sloped)?;
    assert!(crate::geometrie::closed(&sloped.bodies[0].mesh));
    p.bezug.revision = "neu".into();
    assert!(add(&p, &[e], &mut empty_plan(&p, target)?).is_err());
    Ok(())
}
