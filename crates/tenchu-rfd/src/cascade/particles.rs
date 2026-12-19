use super::{Source, View};
use crate::{
    effects::{Material, Vertex},
    random::Random,
};
use glam::Vec3;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Particle {
    active: bool,
    p: Vec3,
    velocity: Vec3,
    size: f32,
    alpha: u8,
    life: u16,
    tile: u8,
}

impl Particle {
    pub(super) fn drop(&mut self, source: Source, rng: &mut Random) {
        if !self.active {
            self.p = source.origin;
            self.p.x += rng.unit() * 10.;
            self.p.z += rng.unit() * 10.;
            self.velocity = source.flow;
            self.velocity.x += (rng.unit() - 0.5) * 10.;
            self.velocity.z += (rng.unit() - 0.5) * 10.;
            self.velocity.y += (rng.unit() - 0.5) * 4.;
            self.size = 50.;
            self.active = true;
        } else {
            super::sheet::drift(&mut self.velocity);
            self.p += self.velocity;
            self.size += 2.;
            if self.p.y - source.origin.y > source.height {
                self.active = false;
            }
        }
    }

    pub(super) fn splash(&mut self, center: Vec3, mist: bool, rng: &mut Random) {
        if !self.active {
            let width = if mist { 300. } else { 200. };
            self.p = center;
            self.p.x += (rng.unit() - 0.5) * width;
            self.p.z += (rng.unit() - 0.5) * width;
            self.velocity = Vec3::new(rng.unit() - 0.5, rng.unit() - 1., rng.unit() - 0.5);
            if mist {
                self.velocity.y *= 2.;
                self.life = rng.below(200) as u16 + 200;
                self.size = rng.unit() * 100. + 200.;
                self.alpha = (self.life / 20) as u8;
            } else {
                self.life = rng.below(40) as u16;
                self.size = rng.unit() * 90. + 90.;
                self.alpha = self.life as u8 * 2;
            }
            self.tile = rng.below(4) as u8;
            self.active = true;
            return;
        }
        if !mist {
            self.velocity.y += 0.2;
        }
        self.p += self.velocity;
        self.life = self.life.saturating_sub(1);
        if !mist {
            self.size += 4.;
            if self.alpha >= 2 {
                self.alpha -= 2;
            }
        } else if self.life.is_multiple_of(20) {
            self.alpha = self.alpha.saturating_sub(1);
        }
        if self.life.is_multiple_of(if mist { 4 } else { 10 }) {
            self.tile = (self.tile + 1) & 3;
        }
        self.active = self.life != 0;
    }

    pub(super) fn draw(&self, view: &mut View, index: usize, drop: bool) {
        if !self.active || self.size > 512. || (!drop && index % 2 == usize::from(self.life % 2)) {
            return;
        }
        let s = self.size;
        let (xy, u, v, length, color, material) = if drop {
            (
                [[-s, -s], [s, -s], [-s, s], [s, s]],
                0.5,
                128.5,
                63.,
                0x14666678,
                Material::Add(4),
            )
        } else {
            let alpha = u32::from(self.alpha / 4);
            (
                [[s, 0.], [0., s], [0., -s], [-s, 0.]],
                f32::from(self.tile) * 32. + 0.5,
                192.5,
                31.,
                (alpha << 24) | 0x666678,
                Material::Alpha(6),
            )
        };
        let vertices = std::array::from_fn(|i| {
            let [x, y] = xy[i];
            Vertex {
                x,
                y,
                u: (u + (i % 2) as f32 * length) / 256.,
                v: (v + (i / 2) as f32 * length) / 256.,
            }
        });
        view.billboard(self.p, vertices, color, material);
    }
}

pub(super) fn pool(
    particles: &mut [Particle],
    center: Vec3,
    mist: bool,
    advance: bool,
    rng: &mut Random,
    view: &mut View,
) {
    if advance {
        for p in particles.iter_mut() {
            p.splash(center, mist, rng);
        }
    }
    for (i, point) in particles.iter().enumerate() {
        point.draw(view, i, false);
    }
}
