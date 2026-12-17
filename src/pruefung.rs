use super::*;
fn same(a: &Hit, b: &Hit) -> bool {
    a.models == b.models && a.pair == b.pair
}
fn near(a: &Hit, b: &Hit) -> bool {
    same(a, b) && dist(a.point, b.point) <= 800.
}
impl Stand {
    pub(super) fn signature(&self) -> String {
        hash(&serde_json::to_vec(&(&self.models, self.rule, &self.classes, self.target)).unwrap())
    }
    pub(super) fn run_checks(&mut self, p: &Plan) -> R<()> {
        self.validate(p)?;
        if !self.ready() {
            return Err("Bezugspunkte und Bestätigung fehlen.".into());
        }
        let sig = self.signature();
        let mut hits = vec![];
        let tracked: HashSet<_> = self
            .issues
            .iter()
            .map(|q| (q.hits[0].models.clone(), q.hits[0].pair.clone()))
            .collect();
        let mut measured = BTreeMap::new();
        let mut count = 0;
        for i in 0..3 {
            for j in i + 1..3 {
                let (l, r) = (&self.models[i], &self.models[j]);
                let models = [l.name.clone(), r.name.clone()];
                let accept = |k: &str, n: usize| {
                    self.classes[n].trim().is_empty()
                        || k.eq_ignore_ascii_case(self.classes[n].trim())
                };
                for (ai, left) in l.bodies.iter().enumerate() {
                    let a = l.placed(left);
                    for (bi, right) in r.bodies.iter().enumerate() {
                        count += 1;
                        if count > 5_000_000 {
                            return Err("Mehr als fünf Millionen Paare. Bitte kleinere Teillieferung wählen.".into());
                        }
                        if !(accept(&a.kind, 0) && accept(&right.kind, 1)
                            || accept(&a.kind, 1) && accept(&right.kind, 0))
                        {
                            continue;
                        }
                        let b = r.placed(right);
                        let pair = [a.id.clone(), b.id.clone()];
                        let (point, gap) = measure(&a, &b);
                        if gap >= self.rule as f64 - 1e-7 {
                            if tracked.contains(&(models.clone(), pair.clone())) {
                                let v = measured
                                    .entry((models.clone(), pair))
                                    .or_insert(f64::INFINITY);
                                *v = v.min(gap);
                            }
                            continue;
                        }
                        if hits.len() >= 2000 {
                            return Err("Über 2.000 Treffer. Prüfsatz eingrenzen.".into());
                        }
                        hits.push(Hit {
                            key: uuid(&format!("{sig}:{i}:{j}:{ai}:{bi}")),
                            models: models.clone(),
                            pair,
                            point,
                            gap,
                            shapes: [a.clone(), b],
                        })
                    }
                }
            }
        }
        let mut groups: Vec<Vec<Hit>> = vec![];
        for h in hits {
            // Eine manuelle Trennung bleibt bei identischem Beleg erhalten.
            let previous = |h: &Hit| {
                self.issues.iter().position(|q| {
                    q.hits
                        .iter()
                        .any(|old| same(h, old) && dist(h.point, old.point) < 1.)
                })
            };
            let prev = previous(&h);
            if let Some(g) = groups
                .iter_mut()
                .find(|g| near(&g[0], &h) && previous(&g[0]) == prev)
            {
                g.push(h)
            } else {
                groups.push(vec![h])
            }
        }
        let mut used = HashSet::new();

        for g in groups {
            let h = &g[0];
            let index = self
                .issues
                .iter()
                .enumerate()
                .filter(|(k, q)| !used.contains(k) && q.hits.iter().any(|x| near(x, h)))
                .min_by(|(_, a), (_, b)| {
                    let d = |q: &Issue| {
                        q.hits
                            .iter()
                            .map(|x| dist(x.point, h.point))
                            .fold(f64::INFINITY, f64::min)
                    };
                    d(a).total_cmp(&d(b))
                })
                .map(|(k, _)| k)
                .unwrap_or_else(|| {
                    let k = self.issues.len();
                    let guid = uuid(&format!(
                        "{:?}",
                        (&p.bezug.projekt_id, &h.models, &h.pair, h.point)
                    ));
                    let title = if p.bezug.beispiel && h.pair[0] == "UZ-04" && k == 0 {
                        "K-017 · LK-12 × UZ-04".into()
                    } else {
                        format!("K-{:03} · {} × {}", k + 18, h.pair[0], h.pair[1])
                    };
                    self.issues.push(Issue {
                        guid,
                        title,
                        ..Default::default()
                    });
                    k
                });
            used.insert(index);
            let q = &mut self.issues[index];
            q.rule = Some((self.rule, self.classes.clone()));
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
                q.closed = false;
                q.status = if q.rule != Some((self.rule, self.classes.clone())) {
                    "Regel geändert · nicht vergleichbar".into()
                } else if let Some(gap) = measured.get(&(h.models.clone(), h.pair.clone())) {
                    format!("Abschluss prüfen · {:.2} mm", gap)
                } else {
                    "Nicht prüfbar".into()
                };
            }
        }
        let active: Vec<_> = used
            .iter()
            .map(|&i| self.issues[i].hits[0].clone())
            .collect();
        for (k, q) in self.issues.iter_mut().enumerate() {
            if !used.contains(&k) && active.iter().any(|h| same(h, &q.hits[0])) {
                q.status = "Ort erneut zuordnen".into()
            }
            let line = format!(
                "{revisions} · {:?} · Soll {} mm · {} · {sig}",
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
    pub(super) fn exchange(&self, p: &Plan) -> R<Value> {
        let r = self.request.as_ref().ok_or("PLAN-Auftrag fehlt")?;
        check_request(p, r)?;
        if !self.ready() || self.run.as_ref() != Some(&self.signature()) {
            return Err("Prüfstand veraltet".into());
        }
        let q = self.issues.get(self.selected).ok_or("Vorgang fehlt")?;
        let h = &q.hits[0];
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
        let v = json!({"request":r,"result":{"type":"coordination.topicDraft","baseRevision":r["revisionId"],"undoRef":r["operationId"],"automaticApproval":false,"automaticPublication":false,"payload":{"fixtureOnly":p.bezug.beispiel,"issue":q,"unit":"mm","viewpointM":h.point.map(|v|v/1000.),"run":self.run,"minimumMm":self.rule,"classes":self.classes,"sources":self.models.iter().map(|m|json!({"model":m.name,"ifcProject":m.source,"originM":m.origin,"mmPerUnit":m.factor,"controlPointsMm":m.refs,"revision":m.revision,"hash":m.hash,"shiftMm":m.shift,"quarterTurns":m.turn})).collect::<Vec<_>>()}}});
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
