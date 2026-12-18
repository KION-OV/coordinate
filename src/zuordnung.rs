//! Bewusste Identitätsfortführung vor der Nachprüfung. Historische Belege bleiben unverändert.
use super::*;
impl Issue {
    pub(super) fn lookup(&self) -> &[String; 2] {
        self.replacement.as_ref().unwrap_or(&self.hits[0].pair)
    }
}
impl Stand {
    fn missing(&self) -> BTreeMap<(String, String), String> {
        let present: HashSet<_> = self
            .models
            .iter()
            .flat_map(|m| m.bodies.iter().map(|b| (&m.name, &b.id)))
            .collect();
        let mut missing = BTreeMap::new();
        for issue in &self.issues {
            let h = &issue.hits[0];
            for i in 0..2 {
                let key = (&h.models[i], &issue.lookup()[i]);
                if !present.contains(&key) {
                    missing.insert((key.0.clone(), key.1.clone()), h.shapes[i].kind.clone());
                }
            }
        }
        missing
    }
    pub(super) fn remap(&mut self, model: &str, old: &str, new: &str, reason: &str) -> R<()> {
        if !self.ready() || reason.trim().is_empty() {
            return Err("Bezug bestätigen und Zuordnung begründen.".into());
        }
        let m = self
            .models
            .iter()
            .find(|m| m.name == model)
            .ok_or("Modell fehlt")?;
        if m.bodies.iter().any(|b| b.id == old) {
            return Err("Ursprüngliches Objekt ist noch vorhanden.".into());
        }
        let mut changes = vec![];
        for (i, q) in self.issues.iter().enumerate() {
            let h = &q.hits[0];
            let Some(j) = h.models.iter().position(|v| v == model) else {
                continue;
            };
            if q.lookup()[j] == new {
                return Err("Ziel hat bereits einen Vorgang. Vor der ersten Prüfung der neuen Lieferung zuordnen.".into());
            }
            if q.lookup()[j] != old {
                continue;
            }
            if !m
                .bodies
                .iter()
                .any(|b| b.id == new && b.category() == h.shapes[j].category())
            {
                return Err("Ziel fehlt oder hat andere Teilkörperklassen.".into());
            }
            changes.push((i, j))
        }
        if changes.is_empty() {
            return Err("Kein fehlender Bezug".into());
        }
        let line = format!(
            "{} · Zuordnung {model} · {old} → {new} · {} · {} · {}",
            chrono::Utc::now(),
            m.revision,
            m.hash,
            reason.trim()
        );
        for (i, j) in changes {
            let q = &mut self.issues[i];
            let mut ids = q.lookup().clone();
            ids[j] = new.into();
            q.replacement = Some(ids);
            q.closed = false;
            q.status = "Zuordnung nachprüfen".into();
            q.log.push(line.clone());
        }
        self.run = None;
        self.suspended_run = None;
        Ok(())
    }
    pub(super) fn mapping_ui(&mut self, ui: &mut Ui, v: &mut View) {
        if self.issues.is_empty() {
            return;
        }
        let pending: Vec<_> = self
            .issues
            .iter()
            .filter_map(|q| {
                q.replacement
                    .as_ref()
                    .map(|ids| format!("{} → {}", q.title, ids.join(" × ")))
            })
            .collect();
        if !pending.is_empty() {
            ui.collapsing("Vorgemerkte Ersatzbezüge", |ui| {
                for label in pending {
                    ui.label(label);
                }
                if ui.button("Alle vorgemerkten Bezüge zurücksetzen").clicked() {
                    for q in self.issues.iter_mut() {
                        if q.replacement.take().is_some() {
                            q.log.push(format!(
                                "{} · Ersatzbezug zurückgesetzt",
                                chrono::Utc::now()
                            ));
                            q.closed = false;
                            q.status = "Neu prüfen".into();
                        }
                    }
                    self.run = None;
                    self.suspended_run = None;
                }
            });
        }
        let missing = self.missing();
        if missing.is_empty() {
            return;
        }
        ui.collapsing(format!("{} fehlende Objektbezüge · vor der Prüfung zuordnen",missing.len()),|ui|{
            ui.label("Gilt für alle Vorgänge dieses Objekts im selben Modell. Nur eine belegte Ersatzkennung gleicher Klasse wählen.");
            for ((model,id),class) in missing{
                ui.push_id((&model,&id),|ui|{
                    ui.collapsing(format!("{model} · {id} · {class}"),|ui|{
                        let Some(m)=self.models.iter().find(|m|m.name==model)else{ui.label("Modell fehlt");return};
                        let (target,reason)=v.mapping.entry((model.clone(),id.clone(),m.hash.clone())).or_default();
                        ui.label(format!("{} · neue Kennung suchen",m.revision));
                        ui.text_edit_singleline(target);
                        let mut seen=HashSet::new();
                        ScrollArea::vertical().max_height(120.).show(ui,|ui|{
                            for b in m.bodies.iter().filter(|b|b.kind==class&&seen.insert(&b.id)){
                                if !b.id.to_lowercase().contains(&target.to_lowercase()){continue}
                                let [x,y,z]=m.placed(b).lo;
                                if ui.selectable_label(*target==b.id,format!("{} · min. {:.0} / {:.0} / {:.0} mm",b.id,x,y,z)).clicked(){*target=b.id.clone()}
                            }
                        });
                        ui.label("Begründung");
                        ui.text_edit_singleline(reason);
                        if ui.button("Bezug für nächste Prüfung übernehmen").clicked(){
                            v.msg=self.remap(&model,&id,target,reason).err().unwrap_or_else(||"Bezug vorgemerkt. Jetzt erneut prüfen.".into())
                        }
                    });
                });
            }
        });
    }
}
