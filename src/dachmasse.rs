//! Lokale Ergänzungen für fehlende Maße. Alle Eingaben und Nachweise bleiben im Entwurf.
use super::*;
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(in crate::koord) struct Detail {
    mm: String,
    source: String,
    confirmed: String,
}
impl Detail {
    fn proof(&self, p: &Plan, key: &str) -> String {
        hash(&serde_json::to_vec(&(&p.bezug, key, &self.mm, &self.source)).unwrap())
    }
    fn value(&self, key: &str) -> R<f64> {
        let [v] = lieferung::numbers::<1>(&self.mm)?;
        let min = if key.starts_with("gap/") {
            0.
        } else if key.starts_with("roof/") {
            20.
        } else {
            1.
        };
        let max = if key.starts_with("gap/") {
            2000.
        } else {
            3000.
        };
        if !(min..=max).contains(&v) {
            return Err(format!("Zulässig sind {min} bis {max} mm"));
        }
        if self.source.trim().is_empty() || self.source.len() > 512 {
            return Err("Kurzen Maßnachweis angeben".into());
        }
        Ok(v)
    }
}
impl Volumes {
    fn fields(&self, p: &Plan) -> BTreeMap<String, String> {
        let mut fields = BTreeMap::new();
        for b in self
            .bodies
            .iter()
            .filter(|b| b.kind == "roof" && b.depth.is_none())
        {
            fields.insert(
                format!("roof/{}", b.id),
                format!("{} · Dachstärke senkrecht zur Dachfläche", b.label),
            );
        }
        for w in &p.teile {
            if let Some(f) = w.local.and_then(|id| self.forms.get(&id)) {
                if w.art == "Wand" && !f["head"].is_null() && f["head"]["gap"].is_null() {
                    fields.insert(
                        format!("gap/{}", w.token),
                        format!("Wand {} · vertikale Anschlussfuge", w.token),
                    );
                }
            }
        }
        if let Some(fit) = self.additional.get("fit") {
            if let Some(key) = fit["attic"]["dormer"].as_str() {
                fields.insert(
                    format!("side/{key}"),
                    format!("Gaube {key} · Stärke je Wange nach innen"),
                );
                fields.insert(
                    format!("front/{key}"),
                    format!("Gaube {key} · Frontstärke nach innen"),
                );
            }
            if !fit["landing"].is_null() {
                if let Some((id, _)) = p.bau.stairs.iter().find(|(_, s)| s.lower == 0) {
                    fields.insert(
                        format!("landing/{id}"),
                        format!("Podest über Lauf {id} · Stärke nach unten"),
                    );
                }
            }
        }
        fields
    }
    pub(in crate::koord) fn resolved<'a>(
        &'a self,
        p: &Plan,
        form: &Form,
    ) -> R<std::borrow::Cow<'a, Volumes>> {
        let mut vol = std::borrow::Cow::Borrowed(self);
        if !form.details.is_empty() {
            let fields = self.fields(p);
            for key in form.details.keys() {
                if !fields.contains_key(key) {
                    return Err(format!("{key} · Maß hat in dieser Revision keinen offenen Bezug mehr. Unter Dachmaße entfernen."));
                }
                if let Some(id) = key.strip_prefix("roof/") {
                    let value = form.detail(p, key)?.ok_or("Dachmaß fehlt")?;
                    let b = vol
                        .to_mut()
                        .bodies
                        .iter_mut()
                        .find(|b| b.id == id)
                        .ok_or("Dach fehlt")?;
                    b.depth = Some(value / 1000.);
                } else {
                    form.detail(p, key)?;
                }
            }
        }
        Ok(vol)
    }
}
impl Form {
    pub(in crate::koord) fn detail(&self, p: &Plan, key: &str) -> R<Option<f64>> {
        let Some(d) = self.details.get(key) else {
            return Ok(None);
        };
        let val = d.value(key)?;
        if d.confirmed != d.proof(p, key) {
            return Err(format!(
                "{key} · Maß für diese Revision bestätigen oder entfernen"
            ));
        }
        Ok(Some(val))
    }
    pub(in crate::koord) fn details_ui(&mut self, ui: &mut Ui, p: &Plan) -> bool {
        let mut fields = p.volumes.fields(p);
        for key in self.details.keys() {
            fields.entry(key.clone()).or_default();
        }
        if fields.is_empty() {
            return false;
        }
        let mut changed = false;
        ui.collapsing(format!("Dachmaße und Podest · {} Angaben",fields.len()),|ui|{
            ui.label("In mm ergänzen und für diesen PLAN-Stand bestätigen. Ohne Nachweis bleibt die Geometrie offen.");
            for (key,label) in fields{
                ui.push_id(&key,|ui|{
                    let mut d=self.details.get(&key).cloned().unwrap_or_default();
                    if label.is_empty(){ui.colored_label(RED,format!("{key} · Bezug entfallen oder in PLAN ergänzt"));}
                    else{
                        ui.label(&label);
                        ui.add(TextEdit::singleline(&mut d.mm).hint_text("Maß in mm"));
                        ui.add(TextEdit::singleline(&mut d.source).hint_text("Quelle, z. B. Detailplan mit Stand"));
                        match d.value(&key){
                            Err(e)=>{ui.colored_label(RED,e);}
                            Ok(v)=>{
                                if d.confirmed==d.proof(p,&key){ui.label(format!("{v} mm · {} bestätigt",p.bezug.revision));}
                                else if ui.button("Maß für diese Revision bestätigen").clicked(){d.confirmed=d.proof(p,&key)}
                            }
                        }
                    }
                    if self.details.get(&key)!=Some(&d)&&(!d.source.is_empty()||!d.mm.is_empty()||self.details.contains_key(&key)){
                        self.details.insert(key.clone(),d);changed=true
                    }
                    if self.details.contains_key(&key)&&ui.button("Lokales Maß entfernen").clicked(){self.details.remove(&key);changed=true;}
                });
            }
        });
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn project() -> Plan {
        let mut p = Plan::beispiel();
        p.teile.clear();
        p.ebenen = vec!["UG".into(), "EG".into(), "OG".into()];
        p.bau.ground = 1;
        p.bau.z = vec![Some(-3.), Some(0.), Some(3.)];
        p.bau.storeys = vec![Some("UG".into()), Some("EG".into()), Some("OG".into())];
        p.volumes=serde_json::from_value(json!({
            "bodies":[{"id":"R","kind":"roof","label":"Testdach","level":"OG","z":0.0,"depth":0.2,"angle":0.0,"ridge":0.5,"pitch":45.0,"gable":0.2,
            "ring":[{"x":0.0,"y":0.0},{"x":10.0,"y":0.0},{"x":10.0,"y":12.0},{"x":0.0,"y":12.0}],
            "cuts":[{"id":"F","lo":{"x":2.0,"y":8.5},"hi":{"x":3.0,"y":10.0}},{"id":"G","lo":{"x":5.0,"y":7.6},"hi":{"x":7.0,"y":10.0}}]}],
            "fit":{"attic":{"host":"R","light":"F","dormer":"G"}},
            "forms":{"8":{"key":"W","bow":0.0,"lean":0.1,"head":{"roof":"R","gap":0.05}}}
        })).unwrap();
        p.teile.push(crate::plan::Bauteil {
            a: Pt { x: 2., y: 1. },
            b: Pt { x: 8., y: 1. },
            token: "W".into(),
            local: Some(8),
            art: "Wand".into(),
            geschoss: 1,
            dicke: 0.2,
            hoehe: 3.,
            bezug: None,
        });
        p
    }
    fn enter(p: &Plan, form: &mut Form, key: &str, v: &str) {
        let mut d = Detail {
            mm: v.into(),
            source: "Schnitt S1".into(),
            ..Default::default()
        };
        d.confirmed = d.proof(p, key);
        form.details.insert(key.into(), d);
    }
    #[test]
    fn dachanschluss_oeffnungen_und_bcf() -> R<()> {
        let mut p = project();
        let mut s = Stand::default();
        s.demo(&p, 0)?;
        let target = s.target;
        let mut form = Form::default();
        let model = form.plan(&p, target, &BTreeMap::new())?;
        let find = |kind: &str| model.bodies.iter().find(|b| b.kind == kind).unwrap();
        let wall = find("WAND");
        let expected = (3. + 1.1 - 0.2 * 2f64.sqrt() - 0.05) / 0.9;
        assert!((wall.hi[2] - expected * 1000.).abs() < 1e-6);
        let probe = |x, y, z| {
            block(
                "P",
                "IFCPIPESEGMENT",
                String::new(),
                [x, y, z],
                [x + 0.005, y + 0.005, z + 0.005],
            )
        };
        assert!(measure(wall, &probe(4., 1.4, 4.)).1 < 0.);
        assert!(measure(wall, &probe(4., 1.4, 4.4)).1 > 150.);
        let pipe = probe(2.5, 9., 5.98);
        assert!(measure(find("ROOF"), &pipe).1 > 450.);
        assert!(measure(find("ROOFLIGHT"), &pipe).1 < 0.);
        assert!(measure(find("ROOFLIGHT"), &probe(2.5, 9., 5.8)).1 > 100.);
        assert!(measure(find("DORMER"), &probe(6., 8.8, 7.3)).1 < 0.);
        assert_eq!(
            model
                .bodies
                .iter()
                .filter(|b| b.kind == "DORMER" && b.open)
                .count(),
            3
        );
        enter(&p, &mut form, "side/G", "80");
        enter(&p, &mut form, "front/G", "35");
        s.form = form.clone();
        s.models[0] = form.plan(&p, target, &BTreeMap::new())?;
        assert!(s.models[0]
            .bodies
            .iter()
            .filter(|b| b.kind == "DORMER")
            .all(|b| !b.open));
        s.models[1].bodies = vec![pipe].into();
        s.classes = ["ROOFLIGHT".into(), "IFCPIPESEGMENT".into()];
        for m in &mut s.models {
            m.confirmed = true
        }
        s.run_checks(&p)?;
        let q = &mut s.issues[0];
        let guid = q.guid.clone();
        q.note = "Fenster prüfen".into();
        let b = bcf::export(q, &q.hits[0], &p.bezug.revision).map_err(|e| e.to_string())?;
        let mut answer = q.clone();
        answer.note = "Rücklauf Dach".into();
        let reply =
            bcf::export(&answer, &answer.hits[0], &p.bezug.revision).map_err(|e| e.to_string())?;
        assert!(!b.is_empty());
        p.bezug.revision = "Stand 2".into();
        p.bezug.digest.push('2');
        p.volumes.bodies[0].z = Some(0.005);
        assert!(form.plan(&p, target, &BTreeMap::new()).is_err());
        enter(&p, &mut form, "side/G", "85");
        enter(&p, &mut form, "front/G", "35");
        s.form = form.clone();
        s.models[0] = form.plan(&p, target, &BTreeMap::new())?;
        s.models[0].confirmed = true;
        s.run = None;
        s.run_checks(&p)?;
        assert_eq!(s.issues.len(), 1);
        assert_eq!(s.issues[0].guid, guid);
        assert_eq!(s.accept_bcf(&reply)?, 1);
        assert!(s.issues[0].log.iter().any(|e| e.contains("Stand 2")));
        p.volumes.bodies[0].cuts.push(Cut {
            id: "X".into(),
            lo: Pt { x: 4., y: 0.9 },
            hi: Pt { x: 5., y: 1.8 },
        });
        let clash = form.plan(&p, target, &BTreeMap::new())?;
        assert!(!clash.bodies.iter().any(|b| b.id == "W"));
        assert!(clash.skipped.iter().any(|e| e.contains("Dachöffnung X")));
        Ok(())
    }
    #[test]
    fn podest_mass_und_entwurf() -> R<()> {
        let mut p = project();
        p.volumes.additional.get_mut("fit").unwrap()["landing"] = json!({"depth":1.1,"head":2.1});
        for (lower, id, x, y, end) in [(0, "L", 1., 2., 5.), (1, "U", 5., 4., 1.)] {
            let stair=serde_json::from_value(json!({"lower":lower,"start":{"x":x,"y":y},"end":{"x":end,"y":y},"width":1.0,"margin":0.1,"rises":17,"covered":3})).unwrap();
            p.bau.stairs.insert(id.into(), stair);
        }
        let mut draft = crate::entwurf::Stand::default();
        let form = &mut draft.koord.form;
        let landing = |f: &Form| -> R<Body> {
            let m = f.plan(&p, [[0.; 3]; 2], &BTreeMap::new())?;
            m.bodies
                .iter()
                .find(|b| b.kind == "LANDING")
                .cloned()
                .ok_or("Podest fehlt".into())
        };
        assert!(landing(form)?.open);
        enter(&p, form, "landing/L", "-1");
        assert!(landing(form).is_err());
        enter(&p, form, "landing/L", "180");
        let path = std::env::temp_dir().join(format!(
            "podest-{}-{}.json",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        ));
        crate::entwurf::speichern(&path, &p, &draft)?;
        let copy = crate::entwurf::lesen(&path, &p)?;
        fs::remove_file(path).map_err(|e| e.to_string())?;
        let b = landing(&copy.koord.form)?;
        assert!(!b.open);
        assert_eq!(b.hi[2], 2.);
        assert_eq!(b.lo[2], -178.);
        Ok(())
    }
}
