use crate::{
    effects::{Material, Vertex, View},
    random::Random,
};
use glam::Vec3;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Step {
    p: Vec3,
    v: Vec3,
    surface: Vec3,
    drift: f32,
    life: u8,
}

impl Step {
    pub fn new(origin: Vec3, rng: &mut Random) -> Self {
        let offset = |rng: &mut Random| {
            Vec3::new(rng.below(40) as f32 - 20., 0., rng.below(40) as f32 - 20.)
        };
        Self {
            p: origin + offset(rng),
            v: Vec3::new(
                0.,
                (-rng.below(20)) as f32 * 0.1,
                rng.below(30) as f32 * 0.1,
            ),
            surface: origin + offset(rng),
            drift: rng.below(30) as f32 * 0.1,
            life: 20,
        }
    }

    pub fn tick(&mut self) {
        self.life -= 1;
        self.p += self.v;
        self.surface.z += self.drift;
    }

    pub fn finished(&self) -> bool {
        self.life == 0
    }

    pub fn draw(&self, view: &mut View, point: &mut [f32; 4]) {
        let size = f32::from(20 - self.life) * 2.;
        let uv = [0.5 / 256., 128.5 / 256., 63.5 / 256., 191.5 / 256.];
        let material = Material::Add(4);
        let alpha = (f32::from(self.life) * 1.5) as u32;
        view.project_card(
            self.p,
            Vertex::square(size + 20., uv),
            (alpha << 24) | 0x7d5a64,
            material,
            false,
            point,
        );
        view.project_card(
            self.surface,
            Vertex::square(size + 50., uv),
            (u32::from(self.life) << 24) | 0x7d5a64,
            material,
            true,
            point,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_splash_still_moves_the_ring_depth() {
        let step = Step {
            p: Vec3::Z * 2.,
            surface: Vec3::Z * -1.5,
            v: Vec3::ZERO,
            drift: 0.,
            life: 10,
        };
        let identity = glam::Mat4::IDENTITY.to_cols_array_2d();
        let mut view = View::new(identity, identity);
        let mut point = [0., 0., 0., 1.];
        step.draw(&mut view, &mut point);
        assert_eq!(view.offsets, [0]);
        assert_eq!(f32::from_bits(view.words[2]), 0.5);
        assert_eq!(point, [0., 0., 0.5, 1.]);
    }
}
