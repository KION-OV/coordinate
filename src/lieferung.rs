use super::*;
#[path = "wandform.rs"]
mod wandform;
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Selection {
    name: String,
    revision: String,
    refs: [String; 2],
    filename: String,
}
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(super) struct Form {
    models: [Selection; 2],
    target: [String; 2],
    levels: BTreeMap<usize, String>,
    openings: BTreeMap<String, String>,
    overrides: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) bindings: BTreeMap<String, (String, String)>,
    #[serde(default)]
    pub(super) details: BTreeMap<String, volumen::Detail>,
    #[serde(default)]
    pub(super) extras: Vec<ergaenzung::Extra>,
}
pub(super) fn numbers<const N: usize>(s: &str) -> R<[f64; N]> {
    let values = s
        .split_whitespace()
        .map(|x| {
            x.replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|v| v.abs() < 1e8)
                .ok_or("Ungültiges Maß")
        })
        .collect::<Result<Vec<_>, _>>()?;
    values
        .try_into()
        .map_err(|_| format!("{N} Maße mit Leerzeichen trennen."))
}

impl Form {
    pub(super) fn storey<'a>(&'a self, p: &Plan, id: &str, original: &'a str) -> R<&'a str> {
        match self.bindings.get(id) {
            Some((v, d)) if d == &p.bezug.digest => Ok(v),
            Some(_) => Err("Geschossbezug nach Revision neu bestätigen".into()),
            None => Ok(original),
        }
    }
    fn bindings_ui(&mut self, ui: &mut Ui, p: &Plan) -> bool {
        let mut changed = false;
        if p.volumes.furniture.is_empty() {
            return false;
        }
        ui.collapsing("Möbel · Geschossbezug prüfen", |ui| {
            ui.label(
                "Ein Klick auf das Zielgeschoss bestätigt die Zuordnung für diese PLAN-Revision.",
            );
            ScrollArea::vertical()
                .id_salt("furniture")
                .max_height(240.)
                .show(ui, |ui| {
                    for piece in &p.volumes.furniture {
                        ui.push_id(&piece.id, |ui| {
                            ui.label(format!("{} · Quelle {}", piece.id, piece.level));
                            let active = self
                                .storey(p, &piece.id, &piece.level)
                                .ok()
                                .and_then(|v| {
                                    p.bau.storeys.iter().position(|t| t.as_deref() == Some(v))
                                })
                                .and_then(|i| p.ebenen.get(i))
                                .map(String::as_str)
                                .unwrap_or("Zuordnung offen");
                            ComboBox::from_id_salt("level")
                                .selected_text(active)
                                .show_ui(ui, |ui| {
                                    for (i, key) in p.bau.storeys.iter().enumerate() {
                                        if let Some(key) = key {
                                            if ui
                                                .button(format!("{} · {key}", p.ebenen[i]))
                                                .clicked()
                                            {
                                                self.bindings.insert(
                                                    piece.id.clone(),
                                                    (key.clone(), p.bezug.digest.clone()),
                                                );
                                                changed = true;
                                                ui.close_menu();
                                            }
                                        }
                                    }
                                });
                            if self.bindings.contains_key(&piece.id)
                                && ui.button("PLAN-Bezug wiederherstellen").clicked()
                            {
                                self.bindings.remove(&piece.id);
                                changed = true
                            }
                        });
                    }
                });
        });
        changed
    }

    pub(super) fn elevation(&self, p: &Plan, i: usize) -> R<Option<f64>> {
        if let Some(value) = self.levels.get(&i).filter(|s| !s.trim().is_empty()) {
            return Ok(Some(numbers::<1>(value)?[0]));
        }
        Ok(p.bau.z.get(i).copied().flatten())
    }

    pub(super) fn plan(&self, p: &Plan, t: [V; 2], bases: &BTreeMap<String, f64>) -> R<Model> {
        let mut model = empty_plan(p, t)?;
        model.skipped.extend(p.bau.missing.iter().cloned());
        for token in bases.keys() {
            if !p.index(token).is_some_and(|i| p.teile[i].art == "Wand") {
                return Err(format!("PLAN-Wand {token} fehlt"));
            }
        }
        for layer in &p.bau.layers {
            let Some(z) = self.elevation(p, layer.level)? else {
                model
                    .skipped
                    .push(format!("{} · Geschosshöhe offen", layer.id));
                continue;
            };
            let mut coords = Vec::new();
            let mut holes = Vec::new();
            let mut faces = Vec::new();
            let lo = (z + layer.bottom) * 1000.;
            let hi = (z + layer.top) * 1000.;
            let invalid = || format!("{} · Plattenumriss oder Treppenöffnung ungültig", layer.id);
            let mut expected = 0.;
            for (i, ring) in layer.rings.iter().enumerate() {
                if i > 0 {
                    holes.push(coords.len() / 2)
                }
                let mut area = 0.;
                for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    let (x, y, u, v) = (a.x * 1000., a.y * 1000., b.x * 1000., b.y * 1000.);
                    coords.extend([x, y]);
                    area += x * v - y * u;
                    faces.extend([
                        [[x, y, lo], [u, v, lo], [u, v, hi]],
                        [[x, y, lo], [u, v, hi], [x, y, hi]],
                    ]);
                }
                expected += if i == 0 { area.abs() } else { -area.abs() };
            }
            let indices = earcutr::earcut(&coords, &holes, 2).map_err(|_| invalid())?;
            let at = |i: usize, z| [coords[i * 2], coords[i * 2 + 1], z];
            let mut actual = 0.;
            for tri in indices.chunks_exact(3) {
                let [a, b, c] = [tri[0], tri[1], tri[2]];
                let [x, y, _] = at(a, lo);
                let [u, v, _] = at(b, lo);
                let [m, n, _] = at(c, lo);
                actual += ((x - u) * (n - v) - (y - v) * (m - u)).abs();
                faces.extend([
                    [at(a, lo), at(c, lo), at(b, lo)],
                    [at(a, hi), at(b, hi), at(c, hi)],
                ]);
            }
            if expected <= 0.
                || (expected - actual).abs() > 1e-7 * expected
                || !crate::geometrie::closed(&faces)
            {
                return Err(invalid());
            }
            let body = crate::geometrie::body(layer.id.clone(), layer.kind.into(), faces);
            if !valid(&body) {
                return Err(invalid());
            }
            model.bodies.push(body);
        }
        let volumes = p.volumes.resolved(p, self)?;
        volumes.add(p, self, &mut model)?;
        ergaenzung::add(p, &self.extras, &mut model)?;
        let mut hosted = BTreeMap::<_, Vec<_>>::new();
        for o in &p.teile {
            if let Some(token) = &o.bezug {
                hosted.entry(token).or_default().push(o)
            }
        }

        for w in &p.teile {
            if let Some(s) = self
                .overrides
                .get(&w.token)
                .filter(|s| !s.trim().is_empty())
            {
                let [x, y, z, a, b, c] = numbers(s).map_err(|e| format!("{} · {e}", w.token))?;
                let body = Body {
                    part: String::new(),
                    open: false,
                    mesh: Default::default(),
                    id: w.token.clone(),
                    kind: w.art.to_uppercase(),
                    lo: [x, y, z].map(|x| x * 1000.),
                    hi: [a, b, c].map(|x| x * 1000.),
                };
                if !valid(&body) {
                    return Err(format!(
                        "{} · Obergrenze muss größer sein als Untergrenze",
                        w.token
                    ));
                }
                model.bodies.push(body);
                continue;
            }
            if w.art == "Treppenlauf" {
                match (
                    self.elevation(p, w.geschoss)?,
                    self.elevation(p, w.geschoss + 1)?,
                ) {
                    (Some(z), Some(top)) => {
                        model.bodies.extend(ausbau::stairs(p, &w.token, z, top)?)
                    }
                    _ => model
                        .skipped
                        .push(format!("{} · Treppenlauf ohne Höhenbezug", w.token)),
                }
                continue;
            }
            if w.art == "Tür" {
                continue;
            }
            if w.art != "Wand" {
                model.skipped.push(format!(
                    "{} {} · {}",
                    w.art,
                    w.token,
                    if w.bezug.is_some() {
                        "Aussparung ohne eigenen Vollkörper"
                    } else {
                        "kein eigener 3D-Körper"
                    }
                ));
                continue;
            }
            let Some(z) = bases
                .get(&w.token)
                .copied()
                .or(self.elevation(p, w.geschoss)?)
            else {
                model
                    .skipped
                    .push(format!("{} · Geschosshöhe offen", w.token));
                continue;
            };
            let len = w.laenge();
            if w.dicke <= 0. || w.hoehe <= 0. || len <= 0. {
                model.skipped.push(format!("{} · Wandmaße offen", w.token));
                continue;
            }
            let profile = w.local.and_then(|id| p.volumes.forms.get(&id));
            let mut profile_cuts = vec![];
            let mut cuts = vec![];
            let mut ok = true;
            for o in hosted.get(&w.token).into_iter().flatten() {
                let [a, b, c, d] =
                    if let Some(s) = self.openings.get(&o.token).filter(|s| !s.trim().is_empty()) {
                        numbers(s).map_err(|e| format!("{} · {e}", o.token))?
                    } else if let Some(cut) = p.bau.cuts.get(&o.token) {
                        *cut
                    } else {
                        model
                            .skipped
                            .push(format!("{} · Öffnung {} offen", w.token, o.token));
                        ok = false;
                        continue;
                    };
                if a < 0.
                    || b > len
                    || a >= b
                    || c < 0.
                    || (profile.is_none() && d > w.hoehe)
                    || c >= d
                {
                    return Err(format!("{} liegt außerhalb der Wand", o.token));
                }
                if profile.is_some() {
                    profile_cuts.push((
                        o.local.ok_or("BIM-10 · lokale Öffnungskennung fehlt")?,
                        [a, b, c, d],
                    ));
                } else if o.art == "Tür"
                    && !self
                        .overrides
                        .get(&o.token)
                        .is_some_and(|s| !s.trim().is_empty())
                {
                    model
                        .bodies
                        .extend(ausbau::door(p, w, &o.token, z, [a, b, c, d])?);
                }
                cuts.push([a, b, c, d])
            }
            if !ok {
                continue;
            }
            if let Some(profile) = profile {
                if p.teile
                    .iter()
                    .filter(|v| v.art == "Wand" && v.local == w.local)
                    .count()
                    != 1
                {
                    model.skipped.push(format!(
                        "{} · BIM-10 Wandbezug mehrdeutig, ungeprüft",
                        w.token
                    ));
                } else {
                    match volumes.tie(p, self, w, z, profile).and_then(|tie| {
                        wandform::bodies(w, z, profile, &profile_cuts, tie.as_ref())
                    }) {
                        Ok(parts) => model.bodies.extend(parts),
                        Err(e) => model
                            .skipped
                            .push(format!("{} · BIM-10 ungeprüft · {e}", w.token)),
                    }
                }
                continue;
            }
            let mut xs = vec![0., len];
            for c in &cuts {
                xs.extend([c[0], c[1]])
            }
            xs.sort_by(f64::total_cmp);
            xs.dedup();
            let (dx, dy) = ((w.b.x - w.a.x) / len, (w.b.y - w.a.y) / len);
            for x in xs.windows(2) {
                let mut ranges: Vec<(f64, f64)> = vec![(0., w.hoehe)];
                for &[a, b, c, d] in &cuts {
                    if x[0] >= b || x[1] <= a {
                        continue;
                    }
                    ranges = ranges
                        .into_iter()
                        .flat_map(|(lo, hi)| [(lo, hi.min(c)), (lo.max(d), hi)])
                        .filter(|(l, h)| l < h)
                        .collect()
                }
                for (lo, hi) in ranges {
                    let mut body = Body {
                        part: String::new(),
                        open: false,
                        mesh: Default::default(),
                        id: w.token.clone(),
                        kind: "WAND".into(),
                        lo: [x[0], -w.dicke / 2., z + lo].map(|v| v * 1000.),
                        hi: [x[1], w.dicke / 2., z + hi].map(|v| v * 1000.),
                    };
                    let at = |[a, b, h]: V| {
                        [
                            w.a.x * 1000. + dx * a - dy * b,
                            w.a.y * 1000. + dy * a + dx * b,
                            h,
                        ]
                    };
                    if dx == 0. || dy == 0. {
                        let (l, h) = (at(body.lo), at(body.hi));
                        body.lo = std::array::from_fn(|i| l[i].min(h[i]));
                        body.hi = std::array::from_fn(|i| l[i].max(h[i]))
                    } else {
                        body = crate::geometrie::body(
                            w.token.clone(),
                            "WAND".into(),
                            crate::geometrie::faces(&body)
                                .into_iter()
                                .map(|t| t.map(at))
                                .collect(),
                        )
                    }
                    model.bodies.push(body)
                }
            }
        }
        let present = model
            .bodies
            .iter()
            .map(|b| b.id.as_str())
            .collect::<HashSet<_>>();
        for token in p
            .bau
            .doors
            .keys()
            .filter(|id| !present.contains(id.as_str()))
        {
            model.skipped.push(format!(
                "{token} · Tür nicht prüfbar, Wandbezug, Ersatzkörper oder Öffnung prüfen"
            ));
        }
        Ok(model)
    }
    pub(super) fn link(&mut self, i: usize, name: &str, label: &str, file: &str) {
        let m = &mut self.models[i];
        m.name = name.into();
        m.revision = label.into();
        m.filename = file.into()
    }
    fn prepare(
        &self,
        p: &Plan,
        v: &View,
        remote: &[Option<cde::Source>; 2],
    ) -> R<([V; 2], Vec<Model>)> {
        let target = [
            numbers::<3>(&self.target[0])?,
            numbers::<3>(&self.target[1])?,
        ]
        .map(|p| p.map(|x| x * 1000.));
        let mut models = vec![self.plan(p, target, &BTreeMap::new())?];
        for (i, s) in self.models.iter().enumerate() {
            if s.name.trim().is_empty()
                || s.revision.trim().is_empty()
                || models
                    .iter()
                    .any(|m| m.name.eq_ignore_ascii_case(s.name.trim()))
            {
                return Err("Eindeutige Modellnamen und Revisionen angeben.".into());
            }
            let bytes = if let Some(source) = &remote[i] {
                if !source.matches(&s.name, &s.revision) {
                    return Err("Modellkennung oder Revision weicht vom CDE-Blatt ab.".into());
                }
                v.cde_bytes(source, p)?
            } else {
                let file = Path::new(v.paths[i].trim());
                if !file.extension().is_some_and(|x| {
                    x.eq_ignore_ascii_case("ifc") || x.eq_ignore_ascii_case("ifczip")
                }) {
                    return Err("Zwei IFC- oder IFCZIP-Dateien auswählen.".into());
                }
                load(file, 256_000_000)?
            };
            let digest = hash(&bytes);
            if models.iter().any(|m| m.hash == digest) {
                return Err("Dieselbe IFC-Datei ist zweimal ausgewählt.".into());
            }
            let refs = s.refs.clone().map(|x| {
                if x.trim().starts_with('#') {
                    x.trim().into()
                } else {
                    format!("m:{}", x.replace(',', "."))
                }
            });
            let (factor, refs, bodies, skipped, source, origin) = ifc::read_bytes(&bytes, &refs)?;
            models.push(Model {
                source,
                origin,
                name: s.name.trim().into(),
                revision: s.revision.trim().into(),
                hash: digest,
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
        Ok((target, models))
    }
}
fn edit(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        ui.add(
            TextEdit::singleline(value)
                .desired_width(225.)
                .hint_text(hint),
        )
        .changed()
    })
    .inner
}
impl Stand {
    pub(super) fn setup(&mut self, ui: &mut Ui, p: &Plan, v: &mut View) -> R<()> {
        ui.horizontal_wrapped(|ui| -> R<()> {
            if ui.button("PLAN-Auftrag verknüpfen").clicked() {
                let b = &p.bezug;
                let r = crate::planauftrag::auftrag(
                    "coordinate",
                    &b.projekt_id,
                    &b.revision,
                    &b.digest,
                )?;
                for id in r["focus"].as_array().ok_or("Fokus fehlt")? {
                    let id = id.as_str().ok_or("Fokus ungültig")?;
                    if p.index(id).is_none()
                        && !self
                            .models
                            .iter()
                            .any(|m| m.bodies.iter().any(|b| b.id == id))
                    {
                        return Err(format!(
                            "Fokus {id} zuerst in PLAN oder im Fachmodell auflösen."
                        ));
                    }
                }
                self.bound = Some(r);
                v.msg = "Lokaler Entwurfsauftrag verknüpft.".into()
            }
            if let Some(r) = &self.bound {
                ui.label(format!(
                    "{} · {} · Fokus {}",
                    r["modelId"], r["operationId"], r["focus"]
                ));
                if ui.button("Verknüpfung lösen").clicked() {
                    self.bound = None;
                    v.msg.clear()
                }
            }
            Ok(())
        })
        .inner?;
        let mut changed = false;
        let mut apply = false;
        CollapsingHeader::new("IFC-Dateien und PLAN-Geometrie").default_open(!self.loaded()).show(ui,|ui|{
 ui.label("Kontrollpunkte A und B in lokalen Projektkoordinaten. Drei Werte in Metern, durch Leerzeichen getrennt.");
 for i in 0..2{
 changed|=edit(ui,["PLAN A","PLAN B"][i],&mut self.form.target[i],"X Y Z");
 }
 for (i,m) in self.form.models.iter_mut().enumerate(){
 ui.push_id(i,|ui|{
 ui.separator();
 ui.label(format!("Fachmodell {} · {}",i+1,m.filename));
 if let Some(source)=&self.remote[i]{
 ui.label(source.title());
 if ui.button("CDE-Verknüpfung lösen").clicked(){self.remote[i]=None;changed=true}
 }else{
 ui.horizontal_wrapped(|ui|{
 changed|=ui.add(TextEdit::singleline(&mut v.paths[i]).hint_text("Pfad zur IFC-Datei").desired_width(260.)).changed();
 #[cfg(windows)]
 if ui.button("IFC wählen…").clicked(){if let Some(f)=rfd::FileDialog::new().add_filter("IFC",&["ifc","ifczip"]).pick_file(){v.paths[i]=f.display().to_string();changed=true}}
 });
 changed|=edit(ui,"Modell",&mut m.name,"stabile Kennung");
 changed|=edit(ui,"Revision",&mut m.revision,"Lieferstand");
 }
 changed|=edit(ui,"A",&mut m.refs[0],"#STEP-ID oder X Y Z in m");
 changed|=edit(ui,"B",&mut m.refs[1],"#STEP-ID oder X Y Z in m");
 });
 }
 ui.collapsing("Geschosse, Öffnungen und Bauteile ergänzen",|ui|{
 ui.label("Treppen, Zargen und geschlossenes Türblatt folgen dem PLAN-IFC-Modell. DOORSWING prüft den CAD-Schwenkbereich getrennt. Weitere Geometrie unter Geländer und Aufbauten ergänzen.");
 ui.label("OK Fertigfußboden in m. Lokale Korrekturen gelten für Wände und Platten. Leeren stellt PLAN wieder her.");
 for (i,name) in p.ebenen.iter().enumerate(){
 let source=p.bau.z.get(i).copied().flatten().map_or_else(||"offen".into(),|z|format!("{z:+.3} m"));
 let token=p.bau.storeys.get(i).and_then(|v|v.as_deref()).unwrap_or("Geschosskennung offen");
 ui.label(format!("{name} · PLAN {source} · {token}"));
 for layer in p.bau.layers.iter().filter(|l|l.level==i){ui.small(format!("{} · {} · relativ {:+.3} bis {:+.3} m · {} Aussparungen", layer.kind,layer.id,layer.bottom,layer.top,layer.rings.len()-1));}
 let mut z=self.form.levels.get(&i).cloned().unwrap_or_default();if ui.push_id(i,|ui|edit(ui,name,&mut z,"Korrektur in m")).inner{self.form.levels.insert(i,z);changed=true}}
 ui.label("Öffnungen in m ab Wandanfang und Wandunterkante. Ein lokaler Vollkörper ersetzt bei Bedarf die Geometrie eines Bauteils.");
 edit(ui,"Filter",&mut v.object,"Kennung oder Art");
 ScrollArea::vertical().id_salt("korrekturen").max_height(240.).show(ui,|ui|{
 for o in p.teile.iter().filter(|o|o.label().to_lowercase().contains(&v.object.to_lowercase())){
 ui.push_id(&o.token,|ui|{
 if let Some(host)=&o.bezug{
 if let Some([a,b,c,d])=p.bau.cuts.get(&o.token){ui.small(format!("PLAN · {a:.3} bis {b:.3} m · Höhe {c:.3} bis {d:.3} m"));}
 let mut val=self.form.openings.get(&o.token).cloned().unwrap_or_default();
 if edit(ui,&format!("{} in {host}",o.token),&mut val,"von bis unten oben"){self.form.openings.insert(o.token.clone(),val);changed=true}}
 let mut val=self.form.overrides.get(&o.token).cloned().unwrap_or_default();
 if edit(ui,&o.label(),&mut val,"minX Y Z maxX Y Z in m"){self.form.overrides.insert(o.token.clone(),val);changed=true}
 });
 }
 });
 });
 changed|=self.form.details_ui(ui,p);
 changed|=self.form.bindings_ui(ui,p);
 changed|=ergaenzung::editor(ui,p,&mut self.form.extras);
 apply=ui.button("Lieferung einlesen und abgleichen").clicked();
 });
        if changed {
            self.pending_update();
            v.msg.clear()
        }
        if apply {
            self.start(p, v, true)?;
        }
        if self.pending {
            ui.label("Eingaben geändert. Bitte Lieferung erneut einlesen.");
        }
        Ok(())
    }
    pub(super) fn read_form(&mut self, p: &Plan, v: &View) -> R<()> {
        let (target, models) = self.form.prepare(p, v, &self.remote)?;
        let mut next = self.clone();
        next.target = target;
        let unchanged = self.target == target
            && models.len() == self.models.len()
            && models.iter().zip(&self.models).all(|(m, n)| {
                m.name == n.name
                    && m.revision == n.revision
                    && m.hash == n.hash
                    && m.refs == n.refs
                    && m.skipped == n.skipped
                    && m.bodies == n.bodies
            });
        if unchanged && self.suspended_run.as_ref() == Some(&self.signature()) {
            next.run = self.suspended_run.clone();
        }
        next.suspended_run = None;
        if !unchanged {
            next.previous = self.placements();
            next.models = models;
            next.run = None
        }
        for (i, m) in next.form.models.iter_mut().enumerate() {
            if let Some(src) = &self.remote[i] {
                m.filename = src.name().into();
                continue;
            }
            m.filename = Path::new(&v.paths[i])
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        }
        next.pending = false;
        next.direct = true;
        next.request = None;
        next.validate(p)?;
        *self = next;
        Ok(())
    }
    pub(super) fn check_direct(&self, p: &Plan, v: &View) -> R<()> {
        let (t, m) = self.form.prepare(p, v, &self.remote)?;
        if t != self.target
            || m.len() != self.models.len()
            || m.iter().zip(&self.models).any(|(a, b)| {
                a.hash != b.hash
                    || a.revision != b.revision
                    || a.name != b.name
                    || a.refs != b.refs
                    || a.skipped != b.skipped
                    || a.bodies != b.bodies
            })
        {
            return Err("Geänderte Lieferung. Bitte neu einlesen.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn eigene_lieferung_speichern() {
    let mut p = Plan::beispiel();
    p.bezug.beispiel = false;
    p.snapshot = None;
    let dir = std::env::temp_dir().join(format!("coord-fach-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut v = View::default();
    let mut s = Stand::default();
    s.form.target = ["1 0 3.2".into(), "2 0 6.4".into()];
    for (i, m) in s.form.models.iter_mut().enumerate() {
        let path = dir.join(format!("{i}.ifc"));
        fs::write(
            &path,
            super::faelle::IFC.replace(
                "1234567890123456789012",
                &format!("123456789012345678901{i}"),
            ),
        )
        .unwrap();
        v.paths[i] = path.display().to_string();
        m.name = format!("M{i}");
        m.revision = "Revision 1".into();
        m.refs = ["#9".into(), "#10".into()];
    }
    s.read_form(&p, &v).unwrap();
    for m in &mut s.models {
        m.confirmed = true
    }
    s.run_checks(&p).unwrap();
    assert_eq!(s.issues.len(), 1);
    s.issues[0].owner = "Büro".into();
    let file = dir.join("stand.json");
    let draft = crate::entwurf::Stand {
        koord: s.clone(),
        ..Default::default()
    };
    crate::entwurf::speichern(&file, &p, &draft).unwrap();
    let copy = crate::entwurf::lesen(&file, &p).unwrap();
    assert_eq!(copy.koord.issues[0].state(), "Zugewiesen");
    let mut s = copy.koord;
    let guid = s.issues[0].guid.clone();
    let mut answer = s.issues[0].clone();
    answer.note = "Neue Kennung bestätigt".into();
    let reply = bcf::export(&answer, &answer.hits[0], "R1").unwrap();
    let old = s.issues[0].hits[0].pair[0].clone();
    let new = "2234567890123456789010";
    fs::write(
        &v.paths[0],
        super::faelle::IFC.replace("1234567890123456789012", new),
    )
    .unwrap();
    s.form.models[0].revision = "Revision 2".into();
    s.read_form(&p, &v).unwrap();
    for m in &mut s.models {
        m.confirmed = true
    }
    assert!(s.remap("M0", &old, new, "").is_err());
    s.remap("M0", &old, new, "Bauteilliste R2").unwrap();
    s.run_checks(&p).unwrap();
    assert_eq!(s.issues.len(), 1);
    assert_eq!(s.issues[0].hits[0].pair[0], new);
    assert_eq!(s.issues[0].guid, guid);
    assert_eq!(s.accept_bcf(&reply).unwrap(), 1);
    assert_eq!(s.accept_bcf(&reply).unwrap(), 0);
    let second = crate::entwurf::Stand {
        koord: s.clone(),
        ..Default::default()
    };
    let next_file = dir.join("stand2.json");
    crate::entwurf::speichern(&next_file, &p, &second).unwrap();
    assert_eq!(crate::entwurf::lesen(&next_file, &p).unwrap(), second);
    fs::remove_file(next_file).unwrap();
    fs::write(&v.paths[0], "fremde Revision").unwrap();
    assert!(s.check_direct(&p, &v).is_err());
    for f in &v.paths {
        fs::remove_file(f).unwrap()
    }
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap()
}

#[cfg(test)]
#[test]
#[ignore = "Lokale synthetische PLAN-Datei mit drei Geschossen"]
fn format_z_und_treppenloch() -> R<()> {
    let path = std::env::var("COORDINATE_PLAN_TEST").unwrap();
    let p = Plan::oeffnen(Path::new(&path), &std::sync::atomic::AtomicBool::new(false))?;
    let form = Form::default();
    let model = form.plan(&p, [[0.; 3]; 2], &BTreeMap::new())?;
    assert_eq!(p.bau.layers.len(), 7);
    assert!(p.bau.missing.is_empty());
    for (i, want) in [-2.88, 0., 3.33].iter().enumerate() {
        assert!((p.bau.z[i].unwrap() - want).abs() < 1e-8)
    }
    assert!(!p.bau.cuts.is_empty());
    let layer = p
        .bau
        .layers
        .iter()
        .find(|l| l.kind == "SLAB" && l.level == 1)
        .unwrap();
    let slab = model.bodies.iter().find(|b| b.id == layer.id).unwrap();
    assert!((slab.lo[2] + 330.).abs() < 1e-6);
    let hole = &layer.rings[1];
    let x = (hole[0].x + hole[2].x) * 500.;
    let y = (hole[0].y + hole[2].y) * 500.;
    let probe = Body {
        id: "probe".into(),
        kind: "TEST".into(),
        lo: [x - 5., y - 5., -500.],
        hi: [x + 5., y + 5., 0.],
        part: String::new(),
        open: false,
        mesh: Default::default(),
    };
    assert!(measure(slab, &probe).1 > 0.);
    let mut correction = form.clone();
    correction.levels.insert(1, "0.1".into());
    let changed = correction.plan(&p, [[0.; 3]; 2], &BTreeMap::new())?;
    assert!((changed.bodies.iter().find(|b| b.id == layer.id).unwrap().lo[2] + 230.).abs() < 1e-6);
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "Synthetisches PLAN-Referenzhaus"]
fn referenzhaus_bewegung_und_treppe() -> R<()> {
    use std::io::Read;
    let path = std::env::var("COORDINATE_PLAN_TEST").unwrap();
    let p = Plan::oeffnen(Path::new(&path), &std::sync::atomic::AtomicBool::new(false))?;
    let target = [[0.; 3], [1000., 0., 0.]];
    let m = Form::default().plan(&p, target, &BTreeMap::new())?;
    assert_eq!(p.bau.stairs.len(), 2);
    for (id, s) in &p.bau.stairs {
        let parts = m.bodies.iter().filter(|b| &b.id == id).collect::<Vec<_>>();
        assert_eq!(parts.len(), s.rises * 2 + 1);
        let start = p.bau.z[s.lower].unwrap() * 1000.;
        let end = p.bau.z[s.lower + 1].unwrap() * 1000.;
        assert!((parts[0].hi[2] - start - (end - start) / s.rises as f64).abs() < 1e-6);
        assert!((parts.last().unwrap().hi[2] - end).abs() < 1e-6);
    }
    assert_eq!(
        m.bodies.iter().filter(|b| b.kind == "DOORLEAF").count(),
        p.anzahl("Tür")
    );
    let door = p.teile.iter().find(|t| t.art == "Tür").unwrap();
    let back = p.bau.doors[&door.token].1;
    let dx = door.b.x - door.a.x;
    let dy = door.b.y - door.a.y;
    let swing = if back { -1. } else { 1. };
    let body = |k: &str| {
        m.bodies
            .iter()
            .find(|b| b.id == door.token && b.kind == k)
            .unwrap()
    };
    let probe = |y: f64| {
        let mid = [
            (door.a.x + 0.5 * dx - y * swing * dy) * 1000.,
            (door.a.y + 0.5 * dy + y * swing * dx) * 1000.,
            body("DOORLEAF").lo[2] + 250.,
        ];
        Body {
            id: "probe".into(),
            kind: "TEST".into(),
            lo: mid.map(|a| a - 10.),
            hi: mid.map(|a| a + 10.),
            open: false,
            part: String::new(),
            mesh: Default::default(),
        }
    };
    assert!(measure(body("DOORLEAF"), &probe(0.)).1 < 0.);
    assert!(measure(body("DOORSWING"), &probe(0.5)).1 < 0.);
    assert!(measure(body("DOORSWING"), &probe(-0.5)).1 > 0.);
    assert!(measure(body("DOORLEAF"), &probe(0.5)).1 > 0.);
    for b in m
        .bodies
        .iter()
        .filter(|b| Some(&b.id) == door.bezug.as_ref())
    {
        assert!(measure(b, &probe(0.)).1 > 0.)
    }
    let mut other = empty_plan(&p, target)?;
    other.name = "Rohr".into();
    other.bodies.push(probe(0.5));
    let mut third = empty_plan(&p, target)?;
    third.name = "Lüftung".into();
    let mut state = Stand {
        models: vec![m.clone(), other, third],
        target,
        rule: 0,
        ..Default::default()
    };
    state.run_checks(&p)?;
    assert!(state
        .issues
        .iter()
        .all(|q| q.hits.iter().all(|h| h.models[0] != h.models[1])));
    let q = state
        .issues
        .iter()
        .find(|q| q.hits[0].pair[0] == door.token && q.hits[0].role() == "Schwenkbereich")
        .unwrap();
    let guid = q.guid.clone();
    let mut topic = q.clone();
    topic.note = "Bewegungsfreiheit prüfen".into();
    let bytes = bcf::export(&topic, &topic.hits[0], &p.bezug.revision).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    for (file, expected) in [
        ("markup.bcf", "Schwenkbereich"),
        ("viewpoint.bcfv", door.token.as_str()),
    ] {
        let mut xml = String::new();
        zip.by_name(&format!("{guid}/{file}"))
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains(expected));
    }
    state.models[1].revision = "B".into();
    state.models[1].bodies[0] = probe(-0.5);
    state.run_checks(&p)?;
    assert!(state
        .issues
        .iter()
        .find(|q| q.guid == guid)
        .unwrap()
        .status
        .starts_with("Abschluss prüfen"));
    state.models[0]
        .bodies
        .iter_mut()
        .find(|b| b.kind == "STAIR")
        .unwrap()
        .id = "falsch".into();
    assert!(state.validate(&p).is_err());
    Ok(())
}
