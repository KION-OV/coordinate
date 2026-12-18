//! Räumliche Vorauswahl. Ein früherer Befund wird auch außerhalb der Suchbox nachgemessen.
use super::*;
use std::collections::BTreeSet;
struct Node {
    lo: V,
    hi: V,
    range: std::ops::Range<usize>,
    children: Option<Box<[Node; 2]>>,
}
impl Node {
    fn build(b: &[Body], ids: &mut [usize], start: usize) -> Self {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for &i in ids.iter() {
            for k in 0..3 {
                lo[k] = lo[k].min(b[i].lo[k]);
                hi[k] = hi[k].max(b[i].hi[k]);
            }
        }
        let range = start..start + ids.len();
        let children = if ids.len() <= 12 {
            None
        } else {
            let axis = glam::DVec3::from_array(sub(hi, lo)).max_position();
            let center = |i: usize| b[i].lo[axis] + b[i].hi[axis];
            let n = ids.len() / 2;
            ids.select_nth_unstable_by(n, |&i, &j| center(i).total_cmp(&center(j)).then(i.cmp(&j)));
            let (l, r) = ids.split_at_mut(n);
            Some(Box::new([
                Node::build(b, l, start),
                Node::build(b, r, start + n),
            ]))
        };
        Self {
            lo,
            hi,
            range,
            children,
        }
    }
    fn find(&self, b: &Body, margin: f64, ids: &[usize], out: &mut Vec<usize>) {
        if (0..3).any(|k| self.lo[k] > b.hi[k] + margin || self.hi[k] < b.lo[k] - margin) {
            return;
        }
        if let Some(children) = &self.children {
            for c in children.iter() {
                c.find(b, margin, ids, out)
            }
        } else {
            out.extend_from_slice(&ids[self.range.clone()])
        }
    }
}
pub(super) struct Index {
    tree: Node,
    ids: Vec<usize>,
    tracked: BTreeMap<String, Vec<usize>>,
}
impl Index {
    pub(super) fn new(
        bodies: &[Body],
        old: &HashSet<([String; 2], [String; 2])>,
        names: &[String; 2],
    ) -> Self {
        let mut ids: Vec<usize> = (0..bodies.len()).collect();
        let tree = Node::build(bodies, &mut ids, 0);
        let mut objects = BTreeMap::<&str, Vec<usize>>::new();
        for (i, b) in bodies.iter().enumerate() {
            objects.entry(&b.id).or_default().push(i)
        }
        let mut tracked = BTreeMap::<String, Vec<usize>>::new();
        for (m, [a, b]) in old {
            if m == names {
                if let Some(indices) = objects.get(b.as_str()) {
                    tracked
                        .entry(a.clone())
                        .or_default()
                        .extend_from_slice(indices)
                }
            }
        }
        Self { tree, ids, tracked }
    }
    pub(super) fn candidates(&self, b: &Body, margin: f64) -> Vec<usize> {
        let mut out = vec![];
        self.tree.find(b, margin, &self.ids, &mut out);
        if let Some(old) = self.tracked.get(&b.id) {
            out.extend_from_slice(old)
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}
// Bauteile können aus vielen getrennten Teilen bestehen. Für die Nachprüfung
// zählen auch entfallene Teilkörper desselben Bauteilpaars.
pub(super) fn coverage(models: &[Model]) -> BTreeMap<(String, String, String), usize> {
    let mut count = BTreeMap::new();
    for m in models {
        for b in m.bodies.iter() {
            *count
                .entry((
                    m.name.clone(),
                    b.id.clone(),
                    if m.name == "PLAN" {
                        b.category()
                    } else {
                        String::new()
                    },
                ))
                .or_default() += 1
        }
    }
    count
}
pub(super) fn partial(models: &[Model]) -> BTreeSet<(String, String)> {
    let mut ids = BTreeSet::new();
    for m in models {
        for name in &m.skipped {
            if name.starts_with("Prüfumfang · ") {
                continue;
            }
            for id in name.split_whitespace() {
                ids.insert((m.name.clone(), id.into()));
            }
        }
        // Eine offene Gaubenwange sperrt nicht die Nachprüfung des geschlossenen
        // Dachfensters am selben Dach. Offene Paare prüft calculate je Kategorie.
        for b in m
            .bodies
            .iter()
            .filter(|b| b.open && !(m.name == "PLAN" && b.kind == "DORMER"))
        {
            ids.insert((m.name.clone(), b.id.clone()));
        }
    }
    ids
}
