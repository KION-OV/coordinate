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
fn preview(ui: &mut Ui, h: &Hit) {
    let (x, y, span) = bcf::frame(h);
    let size = ui.available_width().min(255.);
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 5., PAPER);
    let map =
        |a: V| r.center() + vec2(((a[0] - x) / span) as f32, ((y - a[1]) / span) as f32) * size;
    let boxes = h
        .shapes
        .each_ref()
        .map(|b| Rect::from_two_pos(map(b.lo), map(b.hi)));
    for (b, c) in boxes.iter().zip([NAVY, TEAL]) {
        p.rect_filled(*b, 1., c);
    }
    if boxes[0].intersects(boxes[1]) {
        p.rect_filled(
            boxes[0].intersect(boxes[1]),
            0.,
            if h.gap < 0. {
                RED
            } else {
                Color32::from_rgb(213, 139, 23)
            },
        );
    }
    ui.label(format!(
        "Draufsicht · XYZ {:.3} / {:.3} / {:.3} m · {} {:.2} mm",
        x / 1000.,
        y / 1000.,
        h.point[2] / 1000.,
        if h.gap < 0. {
            "Überdeckung"
        } else {
            "Abstand"
        },
        h.gap.abs()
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
 format!("{} · Aus A und B ergibt sich {:?} mm und {}° um Z. Rest {:.2} mm. Bitte Lage prüfen und bestätigen.",n.name,n.shift,n.turn*90,n.residual(self.target))}).collect::<Vec<_>>().join("\n");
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
        if p.bezug.beispiel {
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
        if !self.loaded() {
            return Ok(());
        }
        ui.label(format!(
            "PLAN A / B in mm · {:?} / {:?} · Toleranz 1 mm",
            self.target[0], self.target[1]
        ));
        let mut invalidate = false;
        for (i, m) in self.models.iter_mut().enumerate() {
            ui.separator();
            ui.label(bold(
                &format!(
                    "{} · {} · {} · {} Körper · {} ausgelassen",
                    m.name,
                    m.revision,
                    if m.factor == 1. { "mm" } else { "m" },
                    m.bodies.len(),
                    m.skipped.len()
                ),
                14.,
            ));
            ui.collapsing(format!("Quellen und offene Geometrie · {}", m.name), |ui| {
                ui.label(format!(
                    "{} · {} · Weltursprung {:?} m",
                    m.source, m.hash, m.origin
                ));
                for s in &m.skipped {
                    ui.label(s);
                }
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
                if ui.button(format!("Z {}° ↻", m.turn * 90)).clicked() {
                    m.turn = (m.turn + 1) % 4;
                    m.confirmed = false;
                    invalidate = true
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
        ui.label(txt("0 mm prüft nur positive Überdeckung. Klassen z. B. IFCBEAM und IFCDUCTSEGMENT. Nur vollständige orthogonale Körper."));
        if invalidate {
            self.run = None;
            v.msg.clear()
        }
        if !self.ready() {
            ui.colored_label(RED, "Prüfung gesperrt. Beide Bezüge prüfen und bestätigen.");
            return Ok(());
        }
        if primary(ui, "Prüfen und Treffer gruppieren").clicked() {
            self.current(p, v)?;
            self.run_checks(p)?;
            v.hit = 0;
            v.msg = "Prüflauf abgeschlossen.".into()
        }
        if self.run.is_none() {
            ui.label("Neue Prüfung erforderlich.");
            return Ok(());
        }
        let active: Vec<_> = self.issues.iter().filter(|q| q.active()).collect();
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
                        v.filter = name
                    }
                }
            }
            if ui.button("Alle").clicked() {
                v.filter.clear()
            }
        });
        ui.add(TextEdit::singleline(&mut v.filter).hint_text("Vorgang, Modell oder Bauteil"));
        ScrollArea::vertical()
            .id_salt("issues")
            .max_height(155.)
            .show(ui, |ui| {
                for (k, q) in self.issues.iter().enumerate() {
                    let h = &q.hits[0];
                    if !format!("{} {} {}", q.title, h.models.join(" × "), h.pair.join(" "))
                        .to_lowercase()
                        .contains(&v.filter.to_lowercase())
                    {
                        continue;
                    }
                    if ui
                        .selectable_label(
                            k == self.selected,
                            format!("{} · {} · {}", q.title, q.hits.len(), q.status),
                        )
                        .clicked()
                    {
                        self.selected = k;
                        v.hit = 0;
                        v.msg.clear()
                    }
                }
            });

        let Some(q) = self.issues.get_mut(self.selected) else {
            return Ok(());
        };
        band(ui, &q.title);
        ui.label(format!("{} · {}", q.guid, q.status));
        if !q.active() {
            ui.label("Belege der letzten Konfliktlage");
            if q.status.starts_with("Abschluss prüfen") {
                ui.checkbox(&mut q.closed, "Nachprüfung abgeschlossen");
            }
        }
        v.hit = v.hit.min(q.hits.len() - 1);
        ui.horizontal_wrapped(|ui| {
            for i in 0..q.hits.len() {
                ui.selectable_value(&mut v.hit, i, format!("Treffer {}", i + 1));
            }
        });
        let h = &q.hits[v.hit];
        ui.label(format!(
            "{} · {} · {}",
            h.models.join(" × "),
            h.pair.join(" × "),
            h.key
        ));
        preview(ui, h);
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
        for msg in q.comments.values() {
            ui.label(msg);
        }
        ui.collapsing("Prüfverlauf", |ui| {
            for line in &q.log {
                ui.label(line);
            }
        });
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
            let data = bcf::export(q, h, &src).map_err(|e| e.to_string())?;
            self.current(p, v)?;
            fresh(path, &data)?;
            v.msg = "BCF lokal gespeichert.".into();
            return Ok(());
        }
        if ui
            .add_enabled(is_bcf, Button::new("Rückmeldung einlesen"))
            .clicked()
        {
            let n = bcf::feedback(&load(path, 32_000_000)?, q).map_err(|e| e.to_string())?;
            v.msg = format!("{n} neue Kommentare.");
        }
        match self.exchange(p) {
            Err(e) => {
                ui.label(e);
            }
            Ok(data) => {
                let id = data["request"]["operationId"].as_str().unwrap().to_string();
                ui.label(format!("coordination.topicDraft · {id}"));
                if ui
                    .add_enabled(ext == "json", Button::new("PLAN-Entwurf speichern"))
                    .clicked()
                {
                    self.current(p, v)?;
                    fresh(path, &serde_json::to_vec_pretty(&data).unwrap())?;
                    self.returns.insert(id, data);
                    v.msg = "Entwurf gespeichert. Keine Übernahme in PLAN.".into()
                }
            }
        }
        Ok(())
    }
}
