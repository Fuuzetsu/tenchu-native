//! The cloud used by disguises and revival always lasts 60 ticks, including
//! the ten ticks after expansion reaches zero.
use super::{Point, View, tag};
use crate::{math, random::Random};
use glam::Vec3;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Puff {
    position: Vec3,
    velocity: Vec3,
    radius: f32,
    tile: u8,
    alpha: u8,
    remaining: u8,
    active: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Cloud {
    center: Vec3,
    puffs: [Puff; 30],
    pub life: u8,
}

impl Cloud {
    pub fn new(center: Vec3) -> Self {
        Self {
            center,
            puffs: [Puff::default(); 30],
            life: 60,
        }
    }

    pub fn advance(&mut self, rng: &mut Random) {
        let expansion = self.life.saturating_sub(10);
        for (i, p) in self.puffs.iter_mut().enumerate() {
            if !p.active {
                p.position = self.center
                    + Vec3::new(
                        (rng.unit() - 0.5) * 30.,
                        (rng.unit() - 0.5) * 20.,
                        (rng.unit() - 0.5) * 30.,
                    );
                let angle = math::wrap(i as f32 / 30. * std::f32::consts::TAU);
                p.velocity = Vec3::new(angle.sin() * 15., 0., angle.cos() * 15.);
                if expansion < 40 {
                    p.velocity *= 0.4;
                }
                p.radius = rng.unit() * 50. + 100.;
                p.tile = rng.below(4) as u8;
                p.alpha = 0;
                p.remaining = rng.below(40) as u8;
                p.active = true;
            } else {
                p.velocity *= if expansion > 10 { 0.9 } else { 0.98 };
                p.velocity.y -= 0.15;
                p.position += p.velocity;
                p.radius -= 0.5;
                p.alpha = p.remaining * 2;
                if p.remaining != 0 {
                    p.remaining -= 1;
                } else if self.life > 40 {
                    p.active = false;
                }
            }
        }
    }

    pub fn draw(&self, view: &mut View) {
        // Invisible particles still contribute to the common depth.
        let mut center = Vec3::ZERO;
        for p in &self.puffs {
            center.x += p.position.x;
            center.y += -p.position.y;
            center.z += p.position.z;
        }
        center /= 30.;
        let mut world = view.inverse_camera();
        world[3] = center.extend(1.).to_array();
        let (depth, reject) = view.test_point(math::transform(&world, [0., 0., 0., 1.]));
        if reject {
            return;
        }
        let start = view.header(depth, tag::QUADS, Some(6), world);
        let mut count = 0;
        for p in &self.puffs {
            if !p.active || p.remaining == 0 {
                continue;
            }
            let [x, y, z] = p.position.to_array();
            let r = p.radius;
            let u = (f32::from(p.tile) * 32. + 0.5) / 256.;
            let points = [0, 1, 3, 2].map(|i| Point {
                position: [
                    [x - r, x + r][i / 2] - center.x,
                    [-y - r, -y + r][i % 2] - center.y,
                    z - center.z,
                ],
                color: (u32::from(p.alpha) << 24) | 0x828278,
                uv: [[u, u + 31. / 256.][i % 2], [0.5 / 256., 31.5 / 256.][i / 2]],
            });
            view.words.extend_from_slice(bytemuck::cast_slice(&points));
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}
