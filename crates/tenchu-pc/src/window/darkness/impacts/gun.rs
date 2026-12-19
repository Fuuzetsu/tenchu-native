//! Keep the shared 30 Hz muzzle and impact envelopes on the Xbox logic
//! clock. Sparks already carry their full segment for the current tick.
use super::{Particle, Scene, Source, UNITS};
use crate::{lighting, render_effects};
use glam::{Mat4, Vec3};
use tenchu_core::effects::GunPart;
use tenchu_rfd::Gunfire;

#[derive(serde::Serialize, serde::Deserialize)]
struct Flash {
    tick: u32,
    center: Vec3,
    direction: Vec3,
    part: GunPart,
}

impl Flash {
    fn age(&self, time: u32) -> f32 {
        (time - self.tick) as f32 * (30. / tenchu_rfd::TICKS_PER_SECOND as f32)
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Shots {
    flashes: Vec<Flash>,
    sparks: Vec<(Vec3, Vec3, u8)>,
}

impl Shots {
    pub(super) fn advance(&mut self, time: u32, events: &[Gunfire]) {
        self.sparks.clear();
        self.flashes.retain(|f| f.age(time) < 16.);
        for &event in events {
            let (position, direction, part) = match event {
                Gunfire::Muzzle {
                    position,
                    direction,
                } => (position, direction.normalize_or_zero(), GunPart::Muzzle),
                Gunfire::Impact { position, body } => (
                    position,
                    Vec3::ZERO,
                    if body {
                        GunPart::Body
                    } else {
                        GunPart::Surface
                    },
                ),
                Gunfire::Spark { head, tail, alpha } => {
                    if alpha != 0 {
                        self.sparks.push((head * UNITS, tail * UNITS, alpha));
                    }
                    continue;
                }
            };
            self.flashes.push(Flash {
                tick: time,
                center: position * UNITS,
                direction,
                part,
            });
        }
    }

    pub(super) fn lights(&self, time: u32) -> impl Iterator<Item = Source> + '_ {
        self.flashes
            .iter()
            .rev()
            .filter(|f| matches!(f.part, GunPart::Muzzle))
            .filter_map(move |f| lighting::gun_muzzle(f.center, f.age(time)))
            .take(2)
    }

    pub(super) fn append(&self, time: u32, camera: Mat4, out: &mut Vec<Particle>) {
        if self.flashes.is_empty() && self.sparks.is_empty() {
            return;
        }
        let basis = Scene::billboard(camera);
        let visible = |p: Vec3| (camera * p.extend(1.)).w > 0.;
        let mut patch = |position, axes, color, glow, rounded, opacity| {
            if opacity <= 0. || !visible(position) {
                return;
            }
            let vertices =
                render_effects::soft_patch(position, axes, color, glow, rounded, opacity);
            out.extend(vertices.into_iter().map(|v| Particle {
                material: Particle::SOFT,
                clip: (camera * Vec3::from_array(v.position).extend(1.)).to_array(),
                color: [v.color[0], v.color[1], v.color[2], v.opacity],
                uv: v.uv,
            }));
        };
        for f in &self.flashes {
            let age = f.age(time);
            if matches!(f.part, GunPart::Muzzle) && age < 3. {
                // Soften the flash over the Xbox fire card's initial radius.
                let radius = 20. * UNITS;
                patch(
                    f.center,
                    [basis.x_axis * radius, basis.y_axis * radius],
                    [1.6, 0.52, 0.09],
                    true,
                    true,
                    0.42 * (1. - age / 3.).powi(2),
                );
            }
            render_effects::gun_impact(basis, f.center, f.direction, f.part, age, &mut patch);
        }
        for &(head, tail, alpha) in &self.sparks {
            let along = (head - tail) * 0.5;
            let Some(across) = along.cross(basis.z_axis).try_normalize() else {
                continue;
            };
            patch(
                (head + tail) * 0.5,
                [across * 5., along],
                [2.4, 0.9, 0.18],
                true,
                true,
                f32::from(alpha) / 255.,
            );
        }
    }
}
