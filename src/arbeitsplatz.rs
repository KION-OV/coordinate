use super::*;
fn file(ui: &mut Ui, v: &mut View) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Datei");
        ui.add(
            TextEdit::singleline(&mut v.path)
                .hint_text("Vollständiger Pfad")
                .desired_width(270.),
        );
        #[cfg(windows)]
        {
            if ui.button("Auswählen…").clicked() {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Lieferung oder BCF", &["json", "bcf", "bcfzip"])
                    .pick_file()
                {
                    v.path = p.display().to_string()
                }
            }
            if ui.button("Ziel…").clicked() {
                if let Some(p) = rfd::FileDialog::new().save_file() {
                    v.path = p.display().to_string()
                }
            }
        }
    });
    if !v.msg.is_empty() {
        ui.label(&v.msg);
    }
}
fn preview(ui: &mut Ui, h: &Hit, v: &mut View, zoom: f64, elevation: bool) {
    let key = format!("{}-{zoom}-{elevation}", h.key);
    if v.preview.as_ref().is_none_or(|(k, _)| *k != key) {
        let rgb = bcf::raster(h, zoom, elevation);
        let tex = ui.ctx().load_texture(
            "Kreuzung",
            ColorImage::from_rgb([640, 640], rgb.as_raw()),
            TextureOptions::LINEAR,
        );
        v.preview = Some((key, tex));
    }
    let size = ui.available_width().min(360.);
    let tex = &v.preview.as_ref().unwrap().1;
    ui.image((tex.id(), vec2(size, size)));
    ui.label(format!(
        "XYZ {:.3} / {:.3} / {:.3} m · {}",
        h.point[0] / 1000.,
        h.point[1] / 1000.,
        h.point[2] / 1000.,
        h.measurement()
    ));
}
impl Stand {
    pub fn loaded(&self) -> bool {
        !self.models.is_empty()
    }
    pub fn selection(&self) -> String {
        if self.run.is_some() {
            if let Some(q) = self.issues.get(self.selected) {
                return format!(
                    "{} · {}\n{}",
                    q.title,
                    q.status,
                    q.hits[0].models.join(" × ")
                );
            }
        }
        format!(
            "{} Fachmodelle · Bezug {}",
            self.models.len().saturating_sub(1),
            if self.ready() { "bestätigt" } else { "offen" }
        )
    }
    pub fn hint(&self) -> String {
        if self.models.is_empty() {
            return "Lade beide IFC-Modelle mit den zugehörigen Kontrollpunkten.".into();
        }
        if !self.ready() {
            return self.models.iter().skip(1).map(|m|{
 let mut n=m.clone();n.suggest(self.target);
 format!("{} · Aus A und B ergibt sich {:?} mm und {}° um Z. Rest {:.2} mm. Bitte Lage prüfen und bestätigen.",n.name,n.shift,n.turn as f64*90.+n.angle,n.residual(self.target))}).collect::<Vec<_>>().join("\n");
        }
        if self.run.is_none() {
            return "Bezüge passen. Prüfe die Klassen und den Mindestabstand und starte den Lauf."
                .into();
        }
        if let Some(q) = self.issues.get(self.selected) {
            if !q.active() {
                return format!(
                    "{} · {}. Ein Abschluss braucht eine eigene Entscheidung.",
                    q.title, q.status
                );
            }
            let h = &q.hits[0];
            if q.hits.iter().any(|x| x.shapes.iter().any(|b| b.open)) {
                return format!("{} · Offene Fläche. Bitte {} auf vollständige Geometrie und den Sollabstand von {} mm prüfen. Eine Volumenkollision ist nicht nachgewiesen.",q.title,h.pair.join(" × "),self.rule);
            }
            if h.role() == "Schwenkbereich" {
                return format!(
                    "{} · {}. Bitte die Bewegungsfreiheit der Tür und {} mm Sollabstand prüfen.",
                    q.title,
                    h.measurement(),
                    self.rule
                );
            }
            return format!("{} · {} Treffer am selben Bauteilpaar innerhalb von 800 mm. Bitte die Kreuzung {} prüfen und mindestens {} mm Abstand nachweisen.",q.title,q.hits.len(),h.pair.join(" × "),self.rule);
        }
        "Für den geprüften Umfang liegen keine Treffer vor. Auslassungen prüfen.".into()
    }
    pub fn propose(&mut self) {
        if !self.ready() {
            for m in self.models.iter_mut().skip(1).filter(|m| !m.confirmed) {
                m.suggest(self.target)
            }
            self.run = None
        } else if self.run.is_some() {
            let hint = self.hint();
            if let Some(q) = self.issues.get_mut(self.selected).filter(|q| q.active()) {
                q.note = hint
            }
        }
    }
    pub fn show(&mut self, ui: &mut Ui, p: &Plan, v: &mut View) -> R<()> {
        band(ui, "Modelllieferung und Bezug");
        if self.progress(ui, v)? {
            return Ok(());
        }
        if p.bezug.beispiel {
            if !v.msg.is_empty() {
                ui.label(&v.msg);
            }
            ui.label("Synthetische Lieferungen · 3,20 m Geschosshöhe");
            ui.horizontal_wrapped(|ui| -> R<()> {
                for (mode, label) in [
                    "Ausgangslage",
                    "Kanal abgesenkt",
                    "Kanal fehlt",
                    "+1 Geschoss",
                ]
                .iter()
                .enumerate()
                {
                    if ui.button(*label).clicked() {
                        self.demo(p, mode)?;
                        v.msg.clear()
                    }
                }
                Ok(())
            })
            .inner?;
        } else {
            ui.label(format!(
                "PLAN · {} · {}",
                p.bezug.projekt_id, p.bezug.digest
            ));
            ui.collapsing("KIONOV.cde · Fachprüfung", |ui| {
                if let Err(e) = self.cde_panel(ui, p, v) {
                    v.msg = e.clone();
                    ui.colored_label(RED, e);
                }
            });
            self.setup(ui, p, v)?;
            if self.run.is_some() && self.visible(v) {
                if let Some(focus) = self
                    .bound
                    .as_ref()
                    .and_then(|r| r["focus"].as_array())
                    .filter(|a| !a.is_empty())
                {
                    let matches = self
                        .issues
                        .iter()
                        .enumerate()
                        .filter(|(_, q)| {
                            q.active()
                                && focus
                                    .iter()
                                    .all(|id| q.hits[0].pair.iter().any(|key| id == key))
                        })
                        .collect::<Vec<_>>();
                    if matches.is_empty() {
                        ui.label("Kein offener Vorgang für diese PLAN-Auswahl.");
                    }
                    for (i, q) in matches {
                        if ui.button(format!("PLAN-Fokus · {}", q.title)).clicked() {
                            self.selected = i;
                            v.hit = 0;
                            v.filter.clear()
                        }
                    }
                }
            }
            file(ui, v);
            if !self.loaded()
                && self.issues.is_empty()
                && ui
                    .button("Vorgänge aus vorherigem PLAN-Entwurf übernehmen")
                    .clicked()
            {
                *self = crate::entwurf::vorrevision(Path::new(v.path.trim()), p)?;
                v.msg = format!(
                    "{} Vorgänge übernommen. Aktuelle Lieferung laden.",
                    self.issues.len()
                );
            }
            if ui.button("Lieferung aus JSON laden").clicked() {
                self.import(p, Path::new(v.path.trim()))?;
                v.delivery = Some(v.path.trim().into());
                v.msg = "Lieferung geladen. Lage neu bestätigen.".into()
            }
        }
        if !self.visible(v) {
            ui.colored_label(RED,"CDE-Stand nicht zugänglich. Persönliches Register aktualisieren oder eine neue Lieferung einlesen.");
            return Ok(());
        }
        if self.pending || !self.loaded() || v.job.is_some() {
            return Ok(());
        }
        ui.label(format!(
            "PLAN A / B in mm · {:?} / {:?} · Toleranz 1 mm",
            self.target[0], self.target[1]
        ));
        let notes: usize = self.models.iter().map(|m| m.skipped.len()).sum();
        if notes > 0 {
            ui.colored_label(RED,format!("{notes} Hinweise zum Prüfumfang. Offene Flächen erlauben nur die Abstandsmessung. Einzelheiten unter Quellen."));
        }
        ui.collapsing("Lagevorschau · Grundriss und Höhen", |ui| {
            self.alignment_view(ui, v)
        });
        let mut invalidate = false;
        for (i, m) in self.models.iter_mut().enumerate() {
            ui.separator();
            ui.label(bold(
                &format!(
                    "{} · {} · {} · {} Körper · {} Hinweise",
                    m.name,
                    m.revision,
                    if m.factor == 1. { "mm" } else { "m" },
                    m.bodies.len(),
                    m.skipped.len()
                ),
                14.,
            ));
            if i == 0 && !p.bezug.beispiel {
                ui.collapsing(
                    "PLAN-Baukörper, Möbel und Decken · Höhen und Aussparungen",
                    |ui| {
                        for row in p.volumes.inventory(m) {
                            let id = row["id"].as_str().unwrap_or_default();
                            let classes = row["classes"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(", ");
                            ui.push_id(id, |ui| {
                                ui.collapsing(
                                    format!(
                                        "{} · {}",
                                        row["name"].as_str().unwrap_or_default(),
                                        if classes.is_empty() {
                                            "ungeprüft"
                                        } else {
                                            &classes
                                        }
                                    ),
                                    |ui| {
                                        ui.label(format!(
                                            "{id} · {}",
                                            row["reference"].as_str().unwrap_or_default()
                                        ));
                                        if let Some(keys) =
                                            row["cuts"].as_array().filter(|v| !v.is_empty())
                                        {
                                            ui.label(format!(
                                                "Aussparungen · {}",
                                                keys.iter()
                                                    .filter_map(Value::as_str)
                                                    .collect::<Vec<_>>()
                                                    .join(", ")
                                            ));
                                        }
                                        for kind in row["classes"]
                                            .as_array()
                                            .unwrap()
                                            .iter()
                                            .filter_map(Value::as_str)
                                        {
                                            let parts = m
                                                .bodies
                                                .iter()
                                                .filter(|b| {
                                                    b.id == id
                                                        && b.kind == kind
                                                        && b.manual_key().is_none()
                                                })
                                                .cloned()
                                                .collect::<Vec<_>>();
                                            let lo = parts
                                                .iter()
                                                .map(|b| b.lo[2])
                                                .fold(f64::INFINITY, f64::min);
                                            let hi = parts
                                                .iter()
                                                .map(|b| b.hi[2])
                                                .fold(f64::NEG_INFINITY, f64::max);
                                            ui.label(format!(
                                                "{kind} · Z {:+.3} bis {:+.3} m",
                                                lo / 1000.,
                                                hi / 1000.
                                            ));
                                            if matches!(
                                                kind,
                                                "DORMER" | "ROOFLIGHT" | "LANDING" | "ROOF"
                                            ) {
                                                for part in &parts {
                                                    ui.label(&part.part);
                                                }
                                            }
                                            ergaenzung::preview(ui, &parts, 1);
                                            ergaenzung::preview(ui, &parts, 2);
                                        }
                                        for msg in row["unchecked"]
                                            .as_array()
                                            .unwrap()
                                            .iter()
                                            .filter_map(Value::as_str)
                                        {
                                            ui.colored_label(RED, msg);
                                        }
                                    },
                                );
                            });
                        }
                    },
                );
            }
            ui.collapsing(format!("Quellen und offene Geometrie · {}", m.name), |ui| {
                ui.label(format!(
                    "{} · {} · Weltursprung {:?} m",
                    m.source, m.hash, m.origin
                ));
                ScrollArea::vertical()
                    .id_salt(("offen", i))
                    .max_height(180.)
                    .show_rows(ui, 20., m.skipped.len(), |ui, range| {
                        for n in range {
                            ui.add(Label::new(&m.skipped[n]).truncate())
                                .on_hover_text(&m.skipped[n]);
                        }
                    });
            });
            if i == 0 {
                continue;
            }
            ui.label(format!("A {:?} · B {:?} mm", m.refs[0], m.refs[1]));
            ui.horizontal_wrapped(|ui| {
                for (x, k) in m.shift.iter_mut().zip(["X", "Y", "Z"]) {
                    ui.label(k);
                    if ui.add(DragValue::new(x).suffix(" mm")).changed() {
                        m.confirmed = false;
                        invalidate = true
                    }
                }
                let mut deg = m.turn as f64 * 90. + m.angle;
                if ui
                    .add(
                        DragValue::new(&mut deg)
                            .speed(0.01)
                            .prefix("Z ")
                            .suffix("°"),
                    )
                    .changed()
                {
                    m.turn = ((deg / 90.).round() as i32).rem_euclid(4);
                    m.angle = deg - (deg / 90.).round() * 90.;
                    m.confirmed = false;
                    invalidate = true
                }
                if let Some((revision, shift, turn, angle)) = self.previous.get(&m.name) {
                    if ui
                        .button(format!("Lage aus {revision}"))
                        .on_hover_text(format!("{shift:?} mm · {}°", *turn as f64 * 90. + angle))
                        .clicked()
                    {
                        m.shift = *shift;
                        m.turn = *turn;
                        m.angle = *angle;
                        m.confirmed = false;
                        invalidate = true
                    }
                }
                if ui.button("Einpassen").clicked() {
                    m.suggest(self.target);
                    invalidate = true
                }
            });
            ui.horizontal_wrapped(|ui| {
                let d = m.residual(self.target);
                ui.colored_label(
                    if d > 1. { RED } else { TEAL },
                    format!("Abweichung {d:.2} mm"),
                );
                if ui
                    .add_enabled(d <= 1., Checkbox::new(&mut m.confirmed, "Lage bestätigt"))
                    .changed()
                {
                    invalidate = true
                }
            });
        }
        band(ui, "Prüfregeln");
        ui.collapsing("Prüfbare Klassen einsetzen", |ui| {
            let kinds = self
                .models
                .iter()
                .flat_map(|m| m.bodies.iter().map(|b| b.kind.as_str()))
                .collect::<std::collections::BTreeSet<_>>();
            for (i, s) in self.classes.iter_mut().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(if i == 0 { "Klasse A" } else { "Klasse B" });
                    if ui.small_button("Alle").clicked() {
                        s.clear();
                        invalidate = true;
                    }
                    for k in &kinds {
                        if ui.selectable_label(s.as_str() == *k, *k).clicked() {
                            *s = k.to_string();
                            invalidate = true;
                        }
                    }
                });
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Mindestabstand");
            invalidate |= ui
                .add(
                    DragValue::new(&mut self.rule)
                        .range(0..=10000)
                        .suffix(" mm"),
                )
                .changed();
            for (i, s) in self.classes.iter_mut().enumerate() {
                invalidate |= ui
                    .add(
                        TextEdit::singleline(s)
                            .id_salt(i)
                            .desired_width(125.)
                            .hint_text("Alle Klassen"),
                    )
                    .changed()
            }
        });
        ui.label(txt("0 mm prüft positive Überdeckung. Kontakte offener Flächen werden separat als ungeklärt markiert. Klassen z. B. IFCBEAM und IFCDUCTSEGMENT."));
        ui.collapsing("Prüfsätze speichern und auswählen", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    TextEdit::singleline(&mut v.rule_name)
                        .hint_text("Name")
                        .desired_width(140.),
                );
                if ui
                    .add_enabled(
                        !v.rule_name.trim().is_empty(),
                        Button::new("Prüfsatz sichern"),
                    )
                    .clicked()
                {
                    self.rules
                        .insert(v.rule_name.trim().into(), (self.rule, self.classes.clone()));
                }
            });
            let mut remove = None;
            for (name, (n, k)) in &self.rules {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(format!("{name} · {} × {} · {n} mm", k[0], k[1]))
                        .clicked()
                    {
                        self.rule = *n;
                        self.classes = k.clone();
                        v.rule_name = name.clone();
                        invalidate = true
                    }
                    if ui.small_button("Entfernen").clicked() {
                        remove = Some(name.clone())
                    }
                });
            }
            if let Some(key) = remove {
                self.rules.remove(&key);
            }
        });
        if invalidate {
            self.run = None;
            v.msg.clear()
        }
        if !self.ready() {
            ui.colored_label(RED, "Prüfung gesperrt. Beide Bezüge prüfen und bestätigen.");
            return Ok(());
        }
        self.mapping_ui(ui, v);
        if primary(ui, "Prüfen und Treffer gruppieren").clicked() {
            self.start(p, v, false)?;
            return Ok(());
        }
        if self.run.is_none() {
            ui.label("Neue Prüfung erforderlich.");
            return Ok(());
        }
        ui.collapsing("Prüfprotokoll für alle Vorgänge", |ui| {
            file(ui, v);
            ui.label("Dateiname mit .json · Prüfregeln, Quellen, Auslassungen und Belege");
            if ui.button("Prüfprotokoll speichern").clicked() {
                let path = Path::new(v.path.trim());
                v.msg = if !path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("json"))
                {
                    "Bitte ein neues JSON-Ziel wählen.".into()
                } else {
                    self.current(p, v)
                        .and_then(|_| {
                            fresh(path, &serde_json::to_vec_pretty(&self.report(p)).unwrap())
                        })
                        .map(|_| "Prüfprotokoll gespeichert.".to_string())
                        .unwrap_or_else(|e| e)
                }
            }
        });
        let active: Vec<_> = self.issues.iter().filter(|q| q.active()).collect();
        if self
            .models
            .iter()
            .any(|m| !m.skipped.is_empty() || m.bodies.iter().any(|b| b.open))
        {
            ui.colored_label(RED,"Teilprüfung · Hinweise und offene Geometrie in den Quellen prüfen. Null Treffer belegen keine Kollisionsfreiheit.");
        }
        band(
            ui,
            &format!(
                "Prüfmatrix · {} Treffer in {} offenen Vorgängen",
                active.iter().map(|q| q.hits.len()).sum::<usize>(),
                active.len()
            ),
        );
        ui.horizontal_wrapped(|ui| {
            for i in 0..3 {
                for j in i + 1..3 {
                    let pair = [self.models[i].name.clone(), self.models[j].name.clone()];
                    let n: usize = active
                        .iter()
                        .filter(|q| q.hits[0].models == pair)
                        .map(|q| q.hits.len())
                        .sum();
                    let name = pair.join(" × ");
                    if ui
                        .selectable_label(v.filter == name, format!("{name} · {n}"))
                        .clicked()
                    {
                        v.matches = None;
                        v.filter = name
                    }
                }
            }
            if ui.button("Alle").clicked() {
                v.matches = None;
                v.filter.clear()
            }
        });
        if v.matches
            .as_ref()
            .is_some_and(|(sig, _)| Some(sig) != self.run.as_ref())
        {
            v.matches = None;
        }
        if let Some((_, ids)) = &v.matches {
            ui.label(format!(
                "Astra-Auswahl · {} Vorgänge · Alle hebt die Auswahl auf",
                ids.len()
            ));
        }
        ui.add(TextEdit::singleline(&mut v.filter).hint_text("Vorgang, Modell oder Bauteil"));
        ScrollArea::vertical()
            .id_salt("issues")
            .max_height(155.)
            .show(ui, |ui| {
                for (k, q) in self.issues.iter().enumerate() {
                    let h = &q.hits[0];
                    if v.matches
                        .as_ref()
                        .is_some_and(|(_, ids)| !ids.contains(&q.guid))
                    {
                        continue;
                    }
                    if !format!("{} {} {}", q.title, h.models.join(" × "), h.pair.join(" "))
                        .to_lowercase()
                        .contains(&v.filter.to_lowercase())
                    {
                        continue;
                    }
                    if ui
                        .selectable_label(
                            k == self.selected,
                            format!("{} · {} · {}", q.title, q.hits.len(), q.state()),
                        )
                        .clicked()
                    {
                        self.selected = k;
                        v.hit = 0;
                        v.msg.clear()
                    }
                }
            });

        let Some(mut item) = self.issues.get(self.selected).cloned() else {
            return Ok(());
        };
        let q = &mut item;
        band(ui, &q.title);
        if let Some(line) = q
            .log
            .iter()
            .rev()
            .find(|line| line.contains(" · Zuordnung "))
        {
            ui.label(line);
            ui.label(format!("Geprüfter Bezug · {}", q.lookup().join(" × ")));
        }
        if let Some([a, b]) = q.plan_z {
            ui.label(format!("PLAN · Bauteil Z {a:.2} bis {b:.2} mm"));
        }
        if let Some(line) = q
            .log
            .iter()
            .rev()
            .find(|line| line.contains(" · PLAN Z von "))
        {
            ui.label(line);
        }
        ui.label(format!("{} · {}", q.guid, q.state()));
        if !q.active() {
            ui.label("Belege der letzten Konfliktlage");
            if q.status.starts_with("Abschluss prüfen") {
                if ui
                    .checkbox(&mut q.closed, "Nachprüfung abgeschlossen")
                    .changed()
                {
                    q.log
                        .push(format!("{} · {}", chrono::Utc::now(), q.state()))
                }
            }
        }
        v.hit = v.hit.min(q.hits.len() - 1);
        ui.horizontal_wrapped(|ui| {
            for i in 0..q.hits.len() {
                ui.selectable_value(&mut v.hit, i, format!("Treffer {}", i + 1));
            }
        });
        let h = &q.hits[v.hit];
        if !h.role().is_empty() {
            ui.label(format!("{} · {}", h.role(), p.bezug.revision));
            ui.small(match h.role() {
                "Schwenkbereich" => {
                    "Bewegungsprüfung nach PLAN-Grundriss. Keine feste Einbaugeometrie."
                }
                "Treppenlauf" | "Podesttreppe" => {
                    "Treppengeometrie nach PLAN. Zusätzliche Aufbauten siehe Prüfumfang."
                }
                "Mehrschichtdecke" if h.pair[0].starts_with("local:") => {
                    "Lokaler Projektbezug über decke/id. Kein PLAN-Token."
                }
                "Podestfläche" | "Dachfenster" | "Gaube" => {
                    if h.shapes[0].open {
                        "Nur Flächenabstand. Fehlende Stärke unter Dachmaße und Podest ergänzen."
                    } else {
                        "Bauteilstärke und Herkunft siehe Treffer und Prüfprotokoll."
                    }
                }
                "Möbel"
                | "Mehrschichtdecke"
                | "Kellerplatte"
                | "Kellerwand"
                | "Giebel und Dachrand"
                | "Fundament"
                | "Handlauf"
                | "Geländer"
                | "Dachaufbau"
                | "Freie Platte" => "Körper aus PLAN mit Originalkennung.",
                _ if h.shapes[0].manual_key().is_some() => {
                    "Manuell belegte Ergänzung. Bezug und Maße im Prüfprotokoll."
                }
                _ => "PLAN-IFC-Geometrie. Beschläge und tatsächlicher Blattaufbau offen.",
            });
        }
        ui.label(format!(
            "{} · {} · {}",
            h.models.join(" × "),
            h.pair.join(" × "),
            h.key
        ));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut q.elevation, false, "Draufsicht");
            ui.selectable_value(&mut q.elevation, true, "Ansicht XZ");
            if q.zoom == 0. {
                q.zoom = 1.
            }
            ui.add(Slider::new(&mut q.zoom, 0.5..=8.).text("Zoom"));
        });
        preview(ui, h, v, q.zoom, q.elevation);
        if q.active() && q.hits.len() > 1 && ui.button("Treffer abtrennen").clicked() {
            self.split(v.hit);
            v.hit = 0;
            return Ok(());
        }
        ui.label("Betreff");
        ui.text_edit_singleline(&mut q.title);
        ui.label("Zuständig");
        ui.text_edit_singleline(&mut q.owner);
        ui.label("Rückfrage");
        ui.add(
            TextEdit::multiline(&mut q.note)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        ui.collapsing("Ausnahme dokumentieren", |ui| {
            ui.label(format!("Bezug {} · Grund", q.guid));
            ui.text_edit_singleline(&mut q.reason);
            ui.label("Gültig bis (JJJJ-MM-TT)");
            ui.text_edit_singleline(&mut q.until);
            if !q.reason.is_empty()
                && chrono::NaiveDate::parse_from_str(&q.until, "%Y-%m-%d")
                    .is_ok_and(|d| d >= chrono::Utc::now().date_naive())
                && ui.button("Ausnahme protokollieren").clicked()
            {
                q.log.push(format!(
                    "Ausnahme {} bis {} · {}",
                    q.guid, q.until, q.reason
                ))
            }
        });
        ui.collapsing("Eigene Rückmeldung", |ui| {
            ui.add(TextEdit::singleline(&mut v.author).hint_text("Name der bearbeitenden Person"));
            ui.add(TextEdit::multiline(&mut v.reply).hint_text("Kommentar zum Vorgang"));
            if ui
                .add_enabled(
                    !v.author.trim().is_empty()
                        && !v.author.contains(" · ")
                        && !v.reply.trim().is_empty(),
                    Button::new("Kommentar übernehmen"),
                )
                .clicked()
            {
                let stamp = chrono::Utc::now().to_rfc3339();
                let line = format!("{} · {stamp} · {}", v.author.trim(), v.reply.trim());
                q.comments.insert(uuid(&format!("{}:{line}", q.guid)), line);
                q.log
                    .push(format!("{stamp} · Kommentar von {}", v.author.trim()));
                v.reply.clear()
            }
        });
        for msg in q.comments.values() {
            ui.label(msg);
        }
        ui.collapsing("Prüfverlauf", |ui| {
            for line in &q.log {
                ui.label(line);
            }
        });
        let h = h.clone();
        if self.issues[self.selected] != item {
            self.issues[self.selected] = item;
        }
        let q = &self.issues[self.selected];
        band(ui, "Lokaler Austausch");
        ui.label("Neue Datei verwenden. Keine Freigabe und kein Versand.");
        ui.push_id("export", |ui| file(ui, v));
        let path = Path::new(v.path.trim());
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_lowercase();
        let is_bcf = matches!(ext.as_str(), "bcf" | "bcfzip");
        if ui
            .add_enabled(q.active() && is_bcf, Button::new("BCF 3.0 speichern"))
            .clicked()
        {
            let src = format!(
                "{} · {} · {} · {}",
                if p.bezug.beispiel {
                    "Beispieldaten"
                } else {
                    "PLAN"
                },
                p.bezug.projekt_id,
                h.pair.join(" × "),
                q.log.join(" / ")
            );
            let data = bcf::export(q, &h, &src).map_err(|e| e.to_string())?;
            self.current(p, v)?;
            fresh(path, &data)?;
            v.msg = "BCF lokal gespeichert.".into();
            return Ok(());
        }
        if ui
            .add_enabled(is_bcf, Button::new("Rückmeldung einlesen"))
            .clicked()
        {
            let n = self.accept_bcf(&load(path, 32_000_000)?)?;
            v.msg = format!("{n} neue Kommentare.");
        }
        if !p.bezug.beispiel && self.bound.is_none() {
            ui.label("Für eine Rückgabe den PLAN-Auftrag verknüpfen.");
            return Ok(());
        }
        if ui
            .add_enabled(
                ext == "json",
                Button::new("PLAN-Entwurf prüfen und speichern"),
            )
            .clicked()
        {
            self.current(p, v)?;
            match self.exchange_hit(p, v.hit) {
                Err(e) => {
                    v.msg = e.clone();
                    ui.label(e);
                }
                Ok(data) => {
                    let id = data["request"]["operationId"].as_str().unwrap().to_string();
                    ui.label(format!("coordination.topicDraft · {id}"));
                    {
                        fresh(path, &serde_json::to_vec_pretty(&data).unwrap())?;
                        self.returns.insert(id, data);
                        v.msg = "Entwurf gespeichert. Keine Übernahme in PLAN.".into()
                    }
                }
            }
        }
        Ok(())
    }
}
impl Stand {
    fn alignment_view(&self, ui: &mut Ui, v: &mut View) {
        let key = self
            .models
            .iter()
            .map(|m| format!("{}{:?}{:?}{}{}", m.hash, m.refs, m.shift, m.turn, m.angle))
            .collect::<String>();
        if v.registration.as_ref().is_none_or(|(k, _)| *k != key) {
            let limits: Vec<_> = self
                .models
                .iter()
                .enumerate()
                .flat_map(|(i, m)| {
                    m.bodies.iter().map(move |b| {
                        let mut lo = [f64::INFINITY; 3];
                        let mut hi = [f64::NEG_INFINITY; 3];
                        for n in 0..8 {
                            let p = m.at(std::array::from_fn(|j| {
                                if n & (1 << j) == 0 {
                                    b.lo[j]
                                } else {
                                    b.hi[j]
                                }
                            }));
                            for j in 0..3 {
                                lo[j] = lo[j].min(p[j]);
                                hi[j] = hi[j].max(p[j]);
                            }
                        }
                        (i, lo, hi)
                    })
                })
                .collect();
            let mut canvas = ColorImage::new([900, 380], PAPER);
            for (offset, axis) in [(0, 1), (450, 2)] {
                let mut lo = [f64::INFINITY; 3];
                let mut hi = [f64::NEG_INFINITY; 3];
                for p in limits
                    .iter()
                    .flat_map(|(_, a, b)| [*a, *b])
                    .chain(self.models.iter().flat_map(|m| m.refs.map(|p| m.at(p))))
                {
                    for j in 0..3 {
                        lo[j] = lo[j].min(p[j]);
                        hi[j] = hi[j].max(p[j])
                    }
                }
                let scale =
                    (416. / (hi[0] - lo[0]).max(1.)).min(348. / (hi[axis] - lo[axis]).max(1.));
                let project = |p: V| {
                    (
                        (225. + scale * (p[0] - (hi[0] + lo[0]) * 0.5)) as usize + offset,
                        (190. - scale * (p[axis] - (hi[axis] + lo[axis]) * 0.5)) as usize,
                    )
                };
                for &(m, a, b) in &limits {
                    let (x0, y1) = project(a);
                    let (x1, y0) = project(b);
                    let color = [NAVY, TEAL, Color32::from_rgb(195, 114, 20)][m];
                    for x in x0..=x1 {
                        canvas[(x, y0)] = color;
                        canvas[(x, y1)] = color
                    }
                    for y in y0..=y1 {
                        canvas[(x0, y)] = color;
                        canvas[(x1, y)] = color
                    }
                }
                for (i, m) in self.models.iter().enumerate() {
                    for p in m.refs {
                        let (x, y) = project(m.at(p));
                        let color = [NAVY, TEAL, Color32::from_rgb(195, 114, 20)][i];
                        let radius = 8 - 2 * i;
                        for d in 0..=radius * 2 {
                            canvas[(x + d - radius, y)] = color;
                            canvas[(x, y + d - radius)] = color;
                        }
                    }
                }
            }
            v.registration = Some((
                key,
                ui.ctx()
                    .load_texture("Lagebezug", canvas, TextureOptions::LINEAR),
            ));
        }
        ui.label("XY links · XZ rechts · Hüllkonturen und Kontrollpunkte. Die Prüfung verwendet die Körper.");
        let width = ui.available_width().min(900.);
        ui.image((
            v.registration.as_ref().unwrap().1.id(),
            vec2(width, width * 380. / 900.),
        ));
        ui.horizontal_wrapped(|ui| {
            for (i, m) in self.models.iter().enumerate() {
                ui.colored_label(
                    [NAVY, TEAL, Color32::from_rgb(174, 100, 15)][i],
                    format!("{} · {:.2} mm", m.name, m.residual(self.target)),
                );
            }
        });
    }
}
