//! Kollisionsschnitt an einer rechtwinkligen Kreuzung. Abmessungen in Millimetern.
use crate::{anzeige::*, design::*, plan::Plan};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
const UNTERZUG: [[i32; 2]; 3] = [[-175, 175], [-3000, 3000], [2700, 3250]];
fn schnitt(a: [[i32; 2]; 3], b: [[i32; 2]; 3]) -> [i32; 3] {
    std::array::from_fn(|i| (a[i][1].min(b[i][1]) - a[i][0].max(b[i][0])).max(0))
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fach {
    oberkante: i32,
    abstand: i32,
    gruppe: bool,
}
impl Default for Fach {
    fn default() -> Self {
        Self {
            oberkante: 2780,
            abstand: 50,
            gruppe: false,
        }
    }
}
impl Fach {
    fn ueberlappung(&self) -> [i32; 3] {
        schnitt(
            UNTERZUG,
            [
                [-1800, 1800],
                [-250, 250],
                [self.oberkante - 300, self.oberkante],
            ],
        )
    }
    fn versatz(&self) -> i32 {
        (self.oberkante + self.abstand - 2700).max(0)
    }
    fn status(&self) -> &'static str {
        if self.ueberlappung()[2] > 0 {
            "Kollision"
        } else if self.versatz() > 0 {
            "Zu nah"
        } else {
            "Frei"
        }
    }
    pub fn gueltig(&self) -> bool {
        (2200..=3000).contains(&self.oberkante)
            && (0..=200).contains(&self.abstand)
            && (!self.gruppe || self.versatz() > 0)
    }
    pub fn vorschlag(&self) -> Self {
        Self {
            gruppe: self.versatz() > 0,
            ..self.clone()
        }
    }
    pub fn empfehlung(&self) -> String {
        if self.versatz() == 0 {
            return "Der gewählte Abstand ist im Schnitt eingehalten. Vor dem Schließen des Vorgangs die nächste Fachlieferung prüfen.".into();
        }
        format!("Die Meldungen aus Schnitt und Modell betreffen dieselbe Kreuzung. Ich fasse sie als K-017 zusammen. Eine Absenkung des Kanals um {} mm würde den Zielabstand erreichen. Raumhöhe danach prüfen.",self.versatz())
    }
    pub fn fakten(&self) -> Vec<(&'static str, String)> {
        let [x, y, z] = self.ueberlappung();
        vec![
            ("Fachmodelle", "Tragwerk / Luft".into()),
            ("Schnittkörper", format!("{x} × {y} × {z} mm")),
            (
                "Volumen",
                format!("{} l", zahl((x * y * z) as f64 * 1e-6, 1)),
            ),
            (
                "Meldungen",
                if self.gruppe {
                    "1 Vorgang".into()
                } else if self.versatz() > 0 {
                    "2 offen".into()
                } else {
                    "Keine".into()
                },
            ),
        ]
    }
    pub fn zeigen(&mut self, ui: &mut Ui, _: &Plan) {
        let diff = self.versatz();
        werte(
            ui,
            &[
                ("Prüfung", self.status().into()),
                ("Überdeckung", format!("{} mm", self.ueberlappung()[2])),
                (
                    "Lichte Fuge",
                    format!("{} mm", (2700 - self.oberkante).max(0)),
                ),
                ("Absenkung", format!("{} mm", diff)),
            ],
        );
        band(ui, "Kreuzung im Schnitt · Höhen in mm");
        let (p, r, _) = flaeche(ui, flaechenhoehe(ui), false);
        let y = |k: i32| r.bottom() - 10. - (k - 1800) as f32 / 1600. * (r.height() - 28.);
        let mid = r.center().x;
        let half = r.width() * 0.1;
        let beam = Rect::from_min_max(pos2(mid - half, y(3250)), pos2(mid + half, y(2700)));
        let duct = |z: i32| {
            Rect::from_min_max(
                pos2(r.left() + 63., y(z)),
                pos2(r.right() - 13., y(z - 300)),
            )
        };
        for m in [2000, 2300, 2700, 3000, 3250] {
            let h = y(m);
            p.text(
                pos2(r.left(), h),
                Align2::LEFT_CENTER,
                m.to_string(),
                sem(12.),
                SUB,
            );
            p.line_segment(
                [pos2(r.left() + 45., h), pos2(r.right(), h)],
                Stroke::new(1_f32, EDGE),
            );
        }
        let target = duct(self.oberkante - diff);
        let channel = duct(self.oberkante);
        p.rect_filled(beam, 1, NAVY);
        p.text(
            beam.center_top() + vec2(0., 11.),
            Align2::CENTER_TOP,
            "UZ-04",
            sem(12.),
            WHITE,
        );
        p.rect_filled(
            channel,
            3,
            Color32::from_rgba_unmultiplied(0, 177, 200, 119),
        );
        p.rect_stroke(channel, 3, Stroke::new(1.7_f32, TEAL), StrokeKind::Inside);
        p.text(
            channel.left_center() + vec2(8., 0.),
            Align2::LEFT_CENTER,
            "LK-12",
            sem(13.),
            INK,
        );
        if self.ueberlappung()[2] > 0 {
            p.rect_filled(beam.intersect(channel), 1, RED);
        }
        if diff > 0 {
            let pts = [
                target.left_top(),
                target.right_top(),
                target.right_bottom(),
                target.left_bottom(),
                target.left_top(),
            ];
            p.extend(Shape::dashed_line(&pts, Stroke::new(1.6_f32, NAVY), 7., 4.));
            p.text(
                target.center_bottom() + vec2(0., 6.),
                Align2::CENTER_TOP,
                "Variante",
                sem(12.),
                NAVY,
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Oberkante");
            ui.add(
                DragValue::new(&mut self.oberkante)
                    .range(2200..=3000)
                    .speed(5)
                    .suffix(" mm"),
            );
            ui.label("Zielabstand");
            ui.add(
                DragValue::new(&mut self.abstand)
                    .range(0..=200)
                    .suffix(" mm"),
            );
            if ui.button("Absenkung testen").clicked() {
                self.oberkante -= self.versatz();
            }
        });
        if self.versatz() == 0 {
            self.gruppe = false;
        }
        if self.gruppe {
            ui.colored_label(TEAL, "K-017 bündelt Modell- und Schnittprüfung im Entwurf.");
        }
        ui.label(txt("Rot zeigt den Schnittkörper. Die gestrichelte Kontur zeigt eine mögliche neue Lage. Die Breiten sind schematisch."));
    }
}
pub fn pruefe(p: &Plan) -> String {
    format!("{} Wände und {} Luftauslässe erkannt. Für eine Kollisionsprüfung den Höhenbezug beider Modelle und die Abmessungen der Kanäle ergänzen.",p.anzahl("Wand"),p.anzahl("Luftauslass"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beruehrung_und_freiraum() {
        let mut f = Fach::default();
        assert_eq!(f.ueberlappung(), [350, 500, 80]);
        assert_eq!(f.versatz(), 130);
        f.oberkante = 2700;
        assert_eq!(f.status(), "Zu nah");
        f.oberkante -= f.versatz();
        assert_eq!(f.status(), "Frei");
        assert!(!f.vorschlag().gruppe);
        let mut a = UNTERZUG;
        a[1] = [3010, 3200];
        assert_eq!(schnitt(UNTERZUG, a)[1], 0);
    }
}
