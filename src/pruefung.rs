use super::*;
fn same_role(a: &Hit, b: &Hit) -> bool {
    a.role() == b.role()
        && (!matches!(a.shapes[0].kind.as_str(), "DORMER" | "ROOFLIGHT")
            || a.shapes[0].category() == b.shapes[0].category())
}
fn same(a: &Hit, b: &Hit) -> bool {
    a.models == b.models && a.pair == b.pair && same_role(a, b)
}
fn near(a: &Hit, b: &Hit) -> bool {
    same(a, b) && dist(a.point, b.point) <= 800.
}
impl Stand {
    pub(super) fn signature(&self) -> String {
        struct Sink(Sha256);
        impl std::io::Write for Sink {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                self.0.update(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut sink = std::io::BufWriter::new(Sink(Sha256::new()));
        serde_json::to_writer(
            &mut sink,
            &(&self.models, self.rule, &self.classes, self.target),
        )
        .unwrap();
        sink.flush().unwrap();
        format!("sha256:{:x}", sink.get_ref().0.clone().finalize())
    }
    #[cfg(test)]
    pub(super) fn run_checks(&mut self, p: &Plan) -> R<()> {
        self.calculate(p, &std::sync::atomic::AtomicBool::new(false))
    }
    pub(super) fn calculate(&mut self, p: &Plan, stop: &std::sync::atomic::AtomicBool) -> R<()> {
        self.validate(p)?;
        if !self.ready() {
            return Err("Bezugspunkte und Bestätigung fehlen.".into());
        }
        if self.rule > 10000 {
            return Err("Mindestabstand muss zwischen 0 und 10 000 mm liegen.".into());
        }
        for class in &self.classes {
            if !class.trim().is_empty()
                && !self.models.iter().any(|m| {
                    m.bodies
                        .iter()
                        .any(|b| b.kind.eq_ignore_ascii_case(class.trim()))
                })
            {
                return Err(format!("Klasse {class} hat im aktuellen Stand keine prüfbare Geometrie. Prüfsatz oder Lieferung prüfen."));
            }
        }
        let sig = self.signature();
        let mut hits = vec![];
        let tracked: HashSet<_> = self
            .issues
            .iter()
            .map(|q| (q.hits[0].models.clone(), q.lookup().clone()))
            .collect();
        let mut measured = BTreeMap::new();
        let mut count = 0usize;
        let coverage = index::coverage(&self.models);
        let partial = index::partial(&self.models);
        let counts = |h: &Hit| {
            std::array::from_fn(|i| {
                coverage
                    .get(&(
                        h.models[i].clone(),
                        h.pair[i].clone(),
                        if h.models[i] == "PLAN" {
                            h.shapes[i].category()
                        } else {
                            String::new()
                        },
                    ))
                    .copied()
                    .unwrap_or(0)
            })
        };
        let mut uncertain = HashSet::new();
        for i in 0..3 {
            for j in i + 1..3 {
                let (l, r) = (&self.models[i], &self.models[j]);
                let models = [l.name.clone(), r.name.clone()];
                let right_bodies: Vec<_> = r.bodies.iter().map(|b| r.placed(b)).collect();
                let index = index::Index::new(&right_bodies, &tracked, &models);
                let accept = |k: &str, n: usize| {
                    self.classes[n].trim().is_empty()
                        || k.eq_ignore_ascii_case(self.classes[n].trim())
                };
                for (ai, left) in l.bodies.iter().enumerate() {
                    if stop.load(std::sync::atomic::Ordering::Relaxed) {
                        return Err("Prüfung abgebrochen".into());
                    }
                    let a = l.placed(left);
                    for bi in index.candidates(&a, self.rule as f64) {
                        if stop.load(std::sync::atomic::Ordering::Relaxed) {
                            return Err("Prüfung abgebrochen".into());
                        }
                        let right = &right_bodies[bi];
                        if !(accept(&a.kind, 0) && accept(&right.kind, 1)
                            || accept(&a.kind, 1) && accept(&right.kind, 0))
                        {
                            continue;
                        }
                        let b = right;
                        if bounds(&a, b).1 > self.rule as f64
                            && !tracked.contains(&(models.clone(), [a.id.clone(), b.id.clone()]))
                        {
                            continue;
                        }
                        count += 1;
                        let pair = [a.id.clone(), b.id.clone()];
                        let (point, gap) = measure(&a, &b);
                        let surface = a.open || b.open;
                        if surface {
                            uncertain.insert((
                                models.clone(),
                                pair.clone(),
                                if i == 0 { a.category() } else { String::new() },
                            ));
                        }
                        if gap >= self.rule as f64 - 1e-7 && !(surface && gap <= 1e-6) {
                            if tracked.contains(&(models.clone(), pair.clone())) {
                                let v = measured
                                    .entry((
                                        models.clone(),
                                        pair,
                                        if i == 0 { a.category() } else { String::new() },
                                    ))
                                    .or_insert(f64::INFINITY);
                                *v = v.min(gap);
                            }
                            continue;
                        }
                        if hits.len() >= 50000 {
                            return Err("Über 50.000 Treffer. Prüfsatz eingrenzen.".into());
                        }
                        hits.push(Hit {
                            key: uuid(&format!("{sig}:{i}:{j}:{ai}:{bi}")),
                            models: models.clone(),
                            pair,
                            point,
                            gap,
                            shapes: [a.clone(), b.clone()],
                        })
                    }
                }
            }
        }
        let mut groups: Vec<Vec<Hit>> = vec![];
        let mut buckets = std::collections::BTreeMap::<
            ([String; 2], [String; 2]),
            Vec<(usize, Option<usize>)>,
        >::new();
        let mut history =
            std::collections::BTreeMap::<([String; 2], [String; 2]), Vec<usize>>::new();
        for (i, q) in self.issues.iter().enumerate() {
            let h = &q.hits[0];
            history
                .entry((h.models.clone(), q.lookup().clone()))
                .or_default()
                .push(i)
        }

        for h in hits {
            // Eine manuelle Trennung bleibt bei identischem Beleg erhalten.
            let key = (h.models.clone(), h.pair.clone());
            let prev = history.get(&key).and_then(|list| {
                list.iter().copied().find(|&i| {
                    self.issues[i]
                        .hits
                        .iter()
                        .any(|old| same_role(old, &h) && dist(h.point, old.point) < 1.)
                })
            });
            let bucket = buckets.entry(key).or_default();
            if let Some((index, _)) = bucket
                .iter()
                .find(|(k, old)| *old == prev && near(&groups[*k][0], &h))
            {
                groups[*index].push(h)
            } else {
                bucket.push((groups.len(), prev));
                groups.push(vec![h])
            }
        }
        let mut plan_z = BTreeMap::<(&str, String), [f64; 2]>::new();
        for b in self.models[0].bodies.iter() {
            let z = plan_z
                .entry((&b.id, b.category()))
                .or_insert([b.lo[2], b.hi[2]]);
            z[0] = z[0].min(b.lo[2]);
            z[1] = z[1].max(b.hi[2]);
        }
        let mut used = HashSet::new();
        let mut guids: HashSet<_> = self.issues.iter().map(|q| q.guid.clone()).collect();

        for g in groups {
            let h = &g[0];
            let index = history
                .get(&(h.models.clone(), h.pair.clone()))
                .into_iter()
                .flatten()
                .copied()
                .filter(|k| {
                    !used.contains(k)
                        && self.issues[*k]
                            .hits
                            .iter()
                            .any(|x| same_role(x, h) && dist(x.point, h.point) <= 800.)
                })
                .min_by(|a, b| {
                    let d = |k: usize| {
                        self.issues[k]
                            .hits
                            .iter()
                            .map(|x| dist(x.point, h.point))
                            .fold(f64::INFINITY, f64::min)
                    };
                    d(*a).total_cmp(&d(*b))
                })
                .unwrap_or_else(|| {
                    let k = self.issues.len();
                    let mut guid = uuid(&format!(
                        "{:?}",
                        (&p.bezug.projekt_id, &h.models, &h.pair, h.point)
                    ));
                    if !h.role().is_empty() {
                        guid = uuid(&format!("{guid}:{}", h.role()));
                        if matches!(h.shapes[0].kind.as_str(), "DORMER" | "ROOFLIGHT") {
                            guid = uuid(&format!("{guid}:{}", h.shapes[0].category()))
                        }
                    }
                    if !guids.insert(guid.clone()) {
                        guid = uuid(&format!("{guid}:{}", h.key))
                    }
                    let title = if p.bezug.beispiel && h.pair[0] == "UZ-04" && k == 0 {
                        "K-017 · LK-12 × UZ-04".into()
                    } else {
                        format!("K-{:03} · {} × {}", k + 18, h.pair[0], h.pair[1])
                    };
                    let title = if h.role().is_empty() {
                        title
                    } else {
                        format!("{title} · {}", h.role())
                    };
                    self.issues.push(Issue {
                        guid,
                        zoom: 1.,
                        title,
                        ..Default::default()
                    });
                    k
                });
            used.insert(index);
            let q = &mut self.issues[index];
            q.rule = Some((self.rule, self.classes.clone()));
            q.counts = counts(h);
            if q.replacement.take().is_some() {
                let old = q.hits[0].pair.join(" × ");
                q.title = q.title.replace(&old, &h.pair.join(" × "));
                q.log.push(format!(
                    "Neuer Treffer · {} · {}",
                    h.pair.join(" × "),
                    h.measurement()
                ));
            }
            q.hits = g;
            q.status = if q.closed { "Wieder offen" } else { "Offen" }.into();
            q.closed = false;
        }
        let revisions = self
            .models
            .iter()
            .map(|m| format!("{} {} {}", m.name, m.revision, m.hash))
            .collect::<Vec<_>>()
            .join(" / ");
        for (k, q) in self.issues.iter_mut().enumerate() {
            let h = &q.hits[0];
            if !used.contains(&k) {
                if self.run.as_ref() != Some(&sig) {
                    q.closed = false
                }
                let pair = q.lookup().clone();
                let mut current = h.clone();
                current.pair = pair.clone();
                let unverified = uncertain.contains(&(
                    h.models.clone(),
                    pair.clone(),
                    if h.models[0] == "PLAN" {
                        h.shapes[0].category()
                    } else {
                        String::new()
                    },
                )) || (0..2)
                    .any(|i| partial.contains(&(h.models[i].clone(), pair[i].clone())))
                    || q.counts != counts(&current);
                q.status = if unverified {
                    "Nicht prüfbar".into()
                } else if q.rule != Some((self.rule, self.classes.clone())) {
                    "Regel geändert · nicht vergleichbar".into()
                } else if let Some(gap) = measured.get(&(
                    h.models.clone(),
                    pair.clone(),
                    if h.models[0] == "PLAN" {
                        h.shapes[0].category()
                    } else {
                        String::new()
                    },
                )) {
                    format!("Abschluss prüfen · {:.2} mm", gap)
                } else {
                    "Nicht prüfbar".into()
                };
            }
        }
        let active: HashSet<_> = used
            .iter()
            .map(|&i| {
                let h = &self.issues[i].hits[0];
                (h.models.clone(), h.pair.clone(), h.role().to_owned())
            })
            .collect();
        for (k, q) in self.issues.iter_mut().enumerate() {
            if !used.contains(&k)
                && active.contains(&(
                    q.hits[0].models.clone(),
                    q.lookup().clone(),
                    q.hits[0].role().to_owned(),
                ))
            {
                q.status = "Ort erneut zuordnen".into()
            }
            let h = &q.hits[0];
            if h.models[0] == "PLAN" {
                if let Some(&next) = plan_z.get(&(q.lookup()[0].as_str(), h.shapes[0].category())) {
                    if let Some(old) = q
                        .plan_z
                        .filter(|old| old.iter().zip(next).any(|(a, b)| (a - b).abs() > 1e-5))
                    {
                        q.log.push(format!("{} · {} · PLAN Z von {:.2} bis {:.2} mm auf {:.2} bis {:.2} mm geändert",p.bezug.revision,q.lookup()[0],old[0],old[1],next[0],next[1]));
                    }
                    q.plan_z = Some(next);
                }
            }
            let line = format!(
                "{revisions} · {count} Detailprüfungen · {:?} · Soll {} mm · {} · {sig}",
                self.classes, self.rule, q.status
            );
            if q.log.last() != Some(&line) {
                q.log.push(line)
            }
        }
        self.run = Some(sig);
        Ok(())
    }
    pub(super) fn split(&mut self, k: usize) {
        let Some(q) = self.issues.get_mut(self.selected) else {
            return;
        };
        if q.hits.len() < 2 || k >= q.hits.len() {
            return;
        }
        let hit = q.hits.remove(k);
        let mut n = q.clone();
        n.guid = uuid(&format!("{}:{}", q.guid, hit.key));
        n.title.push_str(" · getrennt");
        n.hits = vec![hit];
        n.log.push("Treffer abgetrennt".into());
        q.log.push(format!("Getrennt in {}", n.guid));
        self.issues.push(n)
    }
    #[cfg(test)]
    pub(super) fn exchange(&self, p: &Plan) -> R<Value> {
        self.exchange_hit(p, 0)
    }
    pub(super) fn exchange_hit(&self, p: &Plan, selection: usize) -> R<Value> {
        let r = if p.bezug.beispiel {
            let r = self.request.as_ref().ok_or("PLAN-Auftrag fehlt")?;
            check_request(p, r)?;
            r
        } else {
            let r = self
                .bound
                .as_ref()
                .ok_or("PLAN-Auftrag zuerst verknüpfen")?;
            let b = &p.bezug;
            if r != &crate::planauftrag::auftrag(
                "coordinate",
                &b.projekt_id,
                &b.revision,
                &b.digest,
            )? {
                return Err("PLAN-Auftrag veraltet".into());
            }
            r
        };
        if !self.ready() || self.run.as_ref() != Some(&self.signature()) {
            return Err("Prüfstand veraltet".into());
        }
        let q = self.issues.get(self.selected).ok_or("Vorgang fehlt")?;
        let h = q.hits.get(selection).ok_or("Trefferauswahl geändert")?;
        if !q.active() || q.note.trim().is_empty() || q.title.trim().is_empty() {
            return Err("Offenen Vorgang mit Rückfrage wählen".into());
        }
        for id in r["focus"].as_array().unwrap() {
            let s = id.as_str().unwrap();
            if !h.pair.iter().any(|x| x == s)
                || self
                    .models
                    .iter()
                    .filter(|m| m.bodies.iter().any(|b| b.id == s))
                    .count()
                    != 1
            {
                return Err("Fokus fehlt oder ist mehrdeutig".into());
            }
        }
        let sources=self.models.iter().map(|m|json!({
 "model":m.name,"ifcProject":m.source,"originM":m.origin,"mmPerUnit":m.factor,"controlPointsMm":m.refs,
 "revision":m.revision,"hash":m.hash,"shiftMm":m.shift,"rotationDeg":m.turn as f64*90.+m.angle
 })).collect::<Vec<_>>();
        let hits=q.hits.iter().map(|t|json!({"hitId":t.key,"models":t.models,"objects":t.pair,"pointM":t.point.map(|v|v/1000.),"part":t.shapes[0].part,"role":t.role(),"measurement":t.measurement()})).collect::<Vec<_>>();
        let payload = json!({"fixtureOnly":p.bezug.beispiel,"selectedHit":h.key,"guid":q.guid,"subject":q.title,"question":q.note,"planZmm":q.plan_z,"assignee":q.owner,"comments":q.comments,"hits":hits,"viewpointM":h.point.map(|v|v/1000.),"zoom":q.zoom,"elevation":q.elevation,"run":self.run,"minimumMm":self.rule,"classes":self.classes,"sources":sources});
        let v = json!({"request":r,"result":{"type":"coordination.topicDraft","baseRevision":r["revisionId"],"undoRef":r["operationId"],"automaticApproval":false,"automaticPublication":false,"payload":payload}});
        let v = if p.bezug.beispiel {
            v
        } else {
            crate::planauftrag::rueckgabe(r, &p.bezug.digest, v["result"]["payload"].clone())?
        };
        if self
            .returns
            .get(r["operationId"].as_str().unwrap())
            .is_some_and(|x| *x != v)
        {
            return Err("Operation bereits mit anderem Inhalt verwendet.".into());
        }
        Ok(v)
    }
}
impl Issue {
    pub fn active(&self) -> bool {
        matches!(self.status.as_str(), "Offen" | "Wieder offen")
    }
}

impl Stand {
    pub(super) fn report(&self, p: &Plan) -> Value {
        let models=self.models.iter().map(|m|json!({"model":m.name,"sourceProject":m.source,"revision":m.revision,"hash":m.hash,"originM":m.origin,"mmPerUnit":m.factor,"pointsMm":m.refs,"shiftMm":m.shift,"turnDeg":m.turn as f64*90.+m.angle,"confirmed":m.confirmed,"bodies":m.bodies.len(),"skipped":m.skipped})).collect::<Vec<_>>();
        let issues=self.issues.iter().map(|q|json!({"guid":q.guid,"checkedObjects":q.lookup(),"title":q.title,"state":q.state(),"finding":q.status,"owner":q.owner,"question":q.note,"comments":q.comments,"history":q.log,"planZmm":q.plan_z,"currentHits":q.active(),"evidence":q.hits.iter().map(|h|json!({"id":h.key,"models":h.models,"objects":h.pair,"xyzM":h.point.map(|v|v/1000.),"part":h.shapes[0].part,"role":h.role(),"measurement":h.measurement()})).collect::<Vec<_>>()})).collect::<Vec<_>>();
        json!({"format":"coordinate.report/1","roofAndLandingDimensions":self.form.details,"storeyBindings":self.form.bindings,"supplements":self.form.extras,"volumeInventory":self.models.first().map(|m|p.volumes.inventory(m)),"fixtureOnly":p.bezug.beispiel,"plan":p.bezug,"run":self.run,"models":models,"targetMm":self.target,"minimumMm":self.rule,"classes":self.classes,"groupRadiusMm":800,"issues":issues})
    }
}
