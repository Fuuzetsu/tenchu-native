mod basin;
mod pillar;
mod stream;

use crate::{
    effects::{Material, Vertex, View},
    random::Random,
};
pub(super) use basin::Basin;
use glam::Vec3;
pub(super) use pillar::Pillar;
pub(super) use stream::Stream;

pub(super) const SOURCE: Vec3 = Vec3::new(7501., -44., -8344.7);
pub(super) const POOL: Vec3 = Vec3::new(7501.6, 14083.3, -5892.9);

#[derive(Default, Clone, Copy)]
struct Droplet {
    p: Vec3,
    v: Vec3,
    active: bool,
    size: f32,
    tile: u8,
    alpha: u8,
    timer: u16,
}

impl Droplet {
    fn visible(&self) -> bool {
        self.active && self.timer != 0
    }

    fn square(&self, [u, v, right, bottom]: [f32; 4]) -> [Vertex; 4] {
        let s = self.size;
        std::array::from_fn(|i| Vertex {
            x: [-s, s][i % 2],
            y: [-s, s][i / 2],
            u: [u, right][i % 2] / 256.,
            v: [v, bottom][i / 2] / 256.,
        })
    }

    fn tile(&self) -> [Vertex; 4] {
        let u = f32::from(self.tile) * 48. + 64.5;
        self.square([u, 160.5, u + 47., 207.5])
    }

    fn tick(&mut self, rng: &mut Random) {
        if !self.active {
            self.p = SOURCE;
            self.p.x += (rng.unit() - 0.5) * 300.;
            self.p.y += rng.unit() * 10.;
            self.p.z -= rng.unit() * 100.;
            self.v = Vec3::new(0., 0., rng.unit() * 2. + 2.6);
            self.tile = rng.below(6) as u8;
            self.size = rng.unit() * 6. + 10.;
            self.timer = rng.below(50) as u16;
            self.active = true;
        } else {
            self.v.y += 0.2;
            self.p += self.v;
            if self.timer.is_multiple_of(10) && self.tile < 3 {
                self.tile += 1;
            }
            self.size += 2.;
            self.alpha = self.timer as u8;
            if self.timer != 0 {
                self.timer -= 1;
            } else {
                self.active = false;
            }
        }
    }
}

pub(super) struct Spray(Vec<Droplet>);

impl Default for Spray {
    fn default() -> Self {
        Self(vec![Droplet::default(); 100])
    }
}

impl Spray {
    pub(super) fn run(&mut self, view: &mut View, cut: i32, advance: bool, rng: &mut Random) {
        if advance {
            for d in &mut self.0 {
                d.tick(rng);
            }
        }
        for (i, d) in self.0[..50].iter().enumerate() {
            if !d.visible() || cut == 2 && !i.is_multiple_of(2) {
                continue;
            }
            let vertices = if d.tile <= 3 {
                d.tile()
            } else {
                d.square([0.5, 128.5, 63.5, 191.5])
            };
            view.billboard(
                d.p,
                vertices,
                (u32::from(d.alpha.saturating_mul(2)) << 24) | 0x666678,
                Material::Add(4),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offscreen_particles_follow_the_reference_through_the_full_pillar_lifetime() {
        let mut rng = Random(0x0412_3698);
        let mut stream = Stream::new(&mut rng);
        let mut basin = Basin::default();
        let mut crest = Spray::default();
        let mut pillar = Pillar::default();
        let identity = glam::Mat4::IDENTITY.to_cols_array_2d();
        let mut view = View::new(identity, identity, [1, 2, 3]);
        for _ in 0..80 {
            stream.tick(&mut rng);
            basin.run(&mut view, 12, true, &mut rng);
            crest.run(&mut view, 12, true, &mut rng);
            pillar.tick(POOL, &mut rng);
            pillar.draw(&mut view);
        }
        assert!(view.offsets.is_empty());
        assert_eq!(rng.0, 0x43fb_a80a);
        basin.run(&mut view, 2, false, &mut rng);
        crest.run(&mut view, 2, false, &mut rng);
        assert_eq!(rng.0, 0x43fb_a80a);
    }
}
