//! Normierte Teilkörper nach PLAN 556cd13, moebel/katalog und werkstatt.
use super::*;
#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Family {
    Sofa,
    Chair,
    Coffee,
    Shelf,
    Dining,
    Bed,
    Single,
    Night,
    Wardrobe,
    Desk,
    Bench,
    Kitchen,
    Fridge,
    Basin,
    Toilet,
    Shower,
    Washer,
    Joinery,
    #[serde(other)]
    Unknown,
}
#[derive(Clone, Deserialize)]
pub(crate) struct Piece {
    pub id: String,
    #[serde(default)]
    pub level: String,
    family: Option<Family>,
    centre: Option<Pt>,
    angle: Option<f64>,
    size: Option<V>,
    offset: Option<f64>,
    shop: Option<Value>,
    asset: Option<Value>,
}
impl Piece {
    pub(super) fn geometry(&self, p: &Plan, form: &Form) -> R<Vec<Body>> {
        let token = form.storey(p, &self.id, &self.level)?;
        let i = p
            .bau
            .storeys
            .iter()
            .position(|v| v.as_deref() == Some(token))
            .ok_or("Geschoss zuordnen")?;
        let base = form.elevation(p, i)?.ok_or("Geschosshöhe fehlt")?
            + self.offset.ok_or("Höhenversatz fehlt")?;
        let centre = self.centre.ok_or("Mittelpunkt fehlt")?;
        let (sin, cos) = self.angle.ok_or("Winkel fehlt")?.sin_cos();
        let size = self.size.ok_or("Abmessungen fehlen")?;
        if size.iter().any(|&v| v <= 0.) {
            return Err("Abmessungen ungültig".into());
        }
        let [w, d, h] = size;
        let mut out = Vec::new();
        let family = self.family.ok_or("Möbeltyp fehlt")?;
        let mut part = |[x, y, u, v]: [f64; 4], lo: f64, hi: f64| {
            let at = |s: f64| {
                let a = (s - 0.5) * w;
                let b = (y + v - 1.) * d / 2.;
                [
                    centre.x + a * cos - b * sin,
                    centre.y + a * sin + b * cos,
                    base + h * hi,
                ]
            };
            let name = format!("Möbel {family:?} · Teil {} · {}", out.len() + 1, token);
            out.push(beam(
                &self.id,
                "FURNITURE",
                name,
                at(x),
                at(u),
                (v - y) * d,
                (hi - lo) * h,
                0.,
            ));
        };
        if let Some(shop) = &self.shop {
            let mut board = |[x, y, z]: V, [a, b, c]: V| {
                part(
                    [
                        x / (1000. * w),
                        y / (1000. * d),
                        (x + a) / (1000. * w),
                        (y + b) / (1000. * d),
                    ],
                    z / (1000. * h),
                    (z + c) / (1000. * h),
                )
            };
            if !shop["system"].is_null() {
                let mut x = 0.;
                for bay in shop["system"]["bays"].as_array().ok_or("Module fehlen")? {
                    let width = bay["width"]
                        .as_f64()
                        .filter(|v| *v > 0.)
                        .ok_or("Modulbreite fehlt")?;
                    if bay["kind"]
                        .as_str()
                        .ok_or("Front fehlt")?
                        .eq_ignore_ascii_case("purchase")
                    {
                        board([x, 0., 0.], [width, 600., 800.])
                    }
                    x += width;
                }
            }
            for b in shop["boards"].as_array().ok_or("Werkstattteile fehlen")? {
                let vector = |key: &str| {
                    serde_json::from_value::<V>(b[key].clone()).map_err(|_| "Werkstattmaße fehlen")
                };
                board(vector("pos")?, vector("dims")?)
            }
        } else if self.asset.is_some() {
            return Err("Parametrisches Bibliotheksmodell · Teilkörper manuell ergänzen".into());
        } else {
            catalog(family, part)?
        }
        let parts = out.into_iter().collect::<R<Vec<_>>>()?;
        if parts.is_empty() || !parts.iter().all(valid) {
            return Err("Keine gültigen Teilkörper".into());
        }
        Ok(parts)
    }
}
fn catalog(family: Family, mut part: impl FnMut([f64; 4], f64, f64)) -> R<()> {
    use Family::*;
    let full = [0., 0., 1., 1.];
    match family {
        Bed | Single => {
            part(full, 0., 0.35);
            part([0., 0., 1., 0.05], 0.35, 1.);
            part([0.02, 0.05, 0.98, 0.99], 0.35, 0.52);
            part([0.015, 0.32, 0.985, 0.99], 0.52, 0.58);
            part([0.015, 0.27, 0.985, 0.36], 0.58, 0.61);
            let n = if family == Bed { 2 } else { 1 };
            for i in 0..n {
                let x = i as f64 / n as f64;
                part(
                    [x + 0.055, 0.09, x + 1. / n as f64 - 0.055, 0.235],
                    0.52,
                    0.65,
                )
            }
        }
        Sofa | Chair => {
            part(full, 0., 0.35);
            part([0., 0., 1., 0.24], 0.35, 1.);
            for x in [0., 0.9] {
                part([x, 0.24, x + 0.1, 1.], 0.35, 0.8)
            }
            let n = if family == Sofa { 3 } else { 1 };
            for i in 0..n {
                let x = 0.1 + 0.8 * i as f64 / n as f64;
                part([x, 0.24, x + 0.8 / n as f64, 1.], 0.35, 0.55)
            }
        }
        Coffee | Dining | Desk | Bench => {
            let (t, b, h) = match family {
                Dining => (0.27, 0.73, 0.86),
                Desk => (0., 0.5, 0.84),
                _ => (0., 1., 1.),
            };
            for x in [0.04, 0.9] {
                for y in [t + 0.03, b - 0.09] {
                    part([x, y, x + 0.06, y + 0.06], 0., h - 0.085)
                }
            }
            part([0., t, 1., b], h - 0.085, h);
            if matches!(family, Dining | Desk) {
                let seats: &[f64] = if family == Desk {
                    &[0.5]
                } else {
                    &[0.25, 0.75]
                };
                for &x in seats {
                    for upper in [false, true] {
                        if upper && family == Desk {
                            continue;
                        }
                        let (y, d) = if upper {
                            (0., t - 0.02)
                        } else {
                            (b + 0.02, 0.98 - b)
                        };
                        for u in [x - 0.13, x + 0.1] {
                            for v in [y, y + d - 0.03] {
                                part([u, v, u + 0.03, v + 0.03], 0., 0.48)
                            }
                        }
                        part([x - 0.14, y, x + 0.14, y + d], 0.48, 0.54);
                        let v = if upper { y } else { y + d - 0.035 };
                        part([x - 0.14, v, x + 0.14, v + 0.035], 0.54, 1.)
                    }
                }
            }
        }
        Shelf | Joinery => {
            for x in [0., 0.965] {
                part([x, 0., x + 0.035, 1.], 0., 1.)
            }
            for i in 0..=5 {
                let z = i as f64 * 0.196;
                part([0.035, 0., 0.965, 1.], z, z + 0.02)
            }
        }
        Wardrobe | Night | Kitchen | Washer | Fridge => {
            let n = match family {
                Wardrobe => 3,
                Kitchen => 4,
                _ => 1,
            };
            for i in 0..n {
                let x = i as f64 / n as f64;
                part(
                    [x, 0., x + 1. / n as f64, 0.95],
                    0.,
                    if family == Kitchen { 0.99 } else { 1. },
                );
                part([x, 0.95, x + 1. / n as f64, 1.], 0.03, 0.98)
            }
            if family == Kitchen {
                part([0.08, 0.15, 0.27, 0.8], 0.99, 1.);
                part([0.68, 0.12, 0.9, 0.85], 0.99, 1.)
            }
        }
        Basin | Shower | Toilet => {
            part(full, 0., 0.8);
            part([0., 0., 1., 0.15], 0.8, 1.);
            for r in [
                [0., 0.15, 0.1, 1.],
                [0.9, 0.15, 1., 1.],
                [0.1, 0.9, 0.9, 1.],
            ] {
                part(r, 0.8, 1.)
            }
            part([0.46, 0.24, 0.54, 0.3], 0.8, 0.81)
        }
        Unknown => return Err("Unbekannter Möbeltyp".into()),
    }
    Ok(())
}
