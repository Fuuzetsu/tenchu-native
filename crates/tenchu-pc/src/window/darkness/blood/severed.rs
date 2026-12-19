use super::*;
use crate::visuals::surfaces::Surfaces;
use tenchu_rfd::{SeveredSpray, TICKS_PER_SECOND};

#[derive(serde::Serialize, serde::Deserialize)]
struct Pair {
    started: u32,
    spray: SeveredSpray,
}

// Keep the finished entry until the game removes the actor or resets
// the detached pose. Repainting a paused frame must not restart a burst.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Bursts(BTreeMap<usize, Option<Pair>>);

impl Bursts {
    pub fn clear(&mut self) {
        for pair in self.0.values_mut() {
            *pair = None;
        }
    }

    pub fn advance(
        &mut self,
        game: &Game,
        s: &settings::Blood,
        blood: &mut Blood,
        ground: &Surfaces,
    ) {
        let cuts = game.separations();
        self.0
            .retain(|id, _| cuts.iter().any(|cut| cut.actor == *id));
        if !s.severed_bleeding() {
            self.clear();
            return;
        }
        let now = game.state().unpaused;
        let duration = TICKS_PER_SECOND * u32::from(s.severed_seconds);
        for (i, cut) in cuts.iter().enumerate() {
            let entry = self.0.entry(cut.actor).or_insert_with(|| {
                Some(Pair {
                    started: now,
                    spray: SeveredSpray::new(now ^ i as u32),
                })
            });
            let Some(pair) = entry else {
                continue;
            };
            if now - pair.started >= duration {
                *entry = None;
                continue;
            }
            pair.spray.tick(cut, s.severed, |a, b| {
                blood.spray_contact(ground, a * UNITS, b * UNITS, &[tile(0), tile(4), tile(8)])
            });
        }
    }

    pub fn append(&self, s: &settings::Blood, view: Mat4, basis: Mat3, out: &mut Vec<Particle>) {
        if !s.severed_bleeding() || self.0.is_empty() {
            return;
        }
        let material = match s.severed_style {
            BloodStyle::Off => return,
            BloodStyle::Modern => Particle::SOFT,
            BloodStyle::Original => Particle::BLOOD,
            BloodStyle::OriginalHd => Particle::BLOOD_HD,
        };
        for pair in self.0.values().flatten() {
            for drop in pair.spray.droplets() {
                let p = drop.position * UNITS;
                let [x, y, z, w] = (view * p.extend(1.)).to_array();
                if z <= 0. || z > w || x.abs() > w * 1.5 || y.abs() > w * 1.5 {
                    continue;
                }
                let modern = material == Particle::SOFT;
                let (points, color, uv) = if modern {
                    (
                        // Shared effect velocities are per 30 Hz tick.
                        Blood::drop_points(basis, p, drop.movement * (2. * UNITS), true, 2.5),
                        [0.38, 0.008, 0.016],
                        [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]],
                    )
                } else {
                    let right = basis.x_axis * (drop.radius * UNITS);
                    let up = -basis.y_axis * (drop.radius * UNITS);
                    (
                        [p - right, p - up, p + up, p + right],
                        [64. / 255., 0., 0.],
                        drop.uv,
                    )
                };
                let [r, g, b] = color;
                let alpha = drop.alpha * f32::from(s.amount) / 100.;
                let points = points.map(|v| (view * v.extend(1.)).to_array());
                for i in [0, 1, 2, 2, 1, 3] {
                    out.push(Particle {
                        clip: points[i],
                        color: [r, g, b, alpha],
                        uv: uv[i],
                        material,
                    });
                }
            }
        }
    }
}
