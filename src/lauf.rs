use super::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
    Arc,
};
pub(super) struct Job {
    base: Stand,
    rx: Receiver<R<Stand>>,
    stop: Arc<AtomicBool>,
    import: bool,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed)
    }
}
impl Stand {
    pub(super) fn start(&self, p: &Plan, v: &mut View, import: bool) -> R<()> {
        let mut copy = self.clone();
        let p = p.clone();
        let paths = v.paths.clone();
        let access = v.cde.access();
        let delivery = v.delivery.clone();
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        std::thread::Builder::new()
            .name("Fachprüfung".into())
            .stack_size(12 * 1024 * 1024)
            .spawn(move || {
                let result = (|| {
                    let mut src = View {
                        paths,
                        delivery,
                        ..Default::default()
                    };
                    src.set_access(access);
                    if import {
                        copy.read_form(&p, &src)?
                    } else {
                        copy.current(&p, &src)?;
                        if cancelled.load(Ordering::Relaxed) {
                            return Err("Abgebrochen".into());
                        }
                        copy.calculate(&p, &cancelled)?;
                    }
                    copy.sources(&p, &src)?;
                    Ok(copy)
                })();
                let _ = tx.send(result);
            })
            .map_err(|e| e.to_string())?;
        v.job = Some(Job {
            base: self.clone(),
            rx,
            stop,
            import,
        });
        v.msg.clear();
        Ok(())
    }
    pub(super) fn progress(&mut self, ui: &mut Ui, v: &mut View) -> R<bool> {
        let Some(job) = &v.job else { return Ok(false) };
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(if job.import {
                "IFC-Geometrie wird aufgelöst …"
            } else {
                "Quellen und Bauteilpaare werden geprüft …"
            });
        });
        if ui.button("Abbrechen").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
            v.job = None;
            v.msg = "Abgebrochen. Bisheriger Stand erhalten.".into();
            return Ok(true);
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100));
        let result = match job.rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return Ok(true),
            Err(_) => Err("Prüfung unterbrochen".into()),
        };
        let job = v.job.take().unwrap();
        if &job.base != self {
            return Err("Entwurf inzwischen verändert. Ergebnis verworfen.".into());
        }
        *self = result?;
        v.hit = 0;
        if job.import {
            v.delivery = None;
            v.msg = "Geometrie eingelesen. Lage prüfen.".into()
        } else {
            v.msg = "Prüflauf abgeschlossen.".into()
        }
        Ok(false)
    }
    fn sources(&self, p: &Plan, v: &View) -> R<()> {
        if p.bezug.beispiel {
            return Ok(());
        }
        self.live_plan(p)?;
        if self.direct {
            self.cde_check(p, v)?;
            for (i, path) in v.paths.iter().enumerate() {
                if self.remote[i].is_some() {
                    continue;
                }
                let h = hash(&load(Path::new(path.trim()), 256_000_000)?);
                if !self.models.iter().skip(1).any(|m| m.hash == h) {
                    return Err("IFC während der Prüfung geändert.".into());
                }
            }
        } else {
            self.current(p, v)?
        }
        Ok(())
    }
}
