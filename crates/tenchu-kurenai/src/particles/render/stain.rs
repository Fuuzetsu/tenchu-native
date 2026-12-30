//! Camera-independent samples from the two floor-aligned SSP tasks.
//! The host may keep a sample after its original task retires.
use super::{Blend, Layer, Primitive, Projection, Texture, World, in_layer};
use crate::particles::{Particle, Task};
use glam::Vec3;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Stain {
    pub pool: bool,
    #[serde(default)]
    pub player_pool: bool,
    pub position: Vec3,
    pub angle: f32,
    normal: Vec3,
    size: [f32; 2],
    color: [u8; 4],
    uv: [u16; 2],
}

/// The lead blood billboards carry free droplets. Tasks 7 and 8
/// instead track a bone and clamp each position to one unit from it.
/// Pair the displayed pose with the subsequent tnEffectMove result so a
/// culled or delayed particle never repeats its last displacement.
pub fn spray_segments(world: &World) -> impl Iterator<Item = [Vec3; 2]> + '_ {
    world
        .mission
        .particles
        .tasks
        .iter()
        .filter_map(|task| match task {
            Task::Animation(a) if a.kind == 2 && a.delay == 0 => Some(a),
            _ => None,
        })
        .flat_map(|a| {
            a.frame
                .samples
                .iter()
                .zip(&a.particles)
                .filter(|(p, q)| {
                    p.delay == 0 && p.life > 0 && p.color[3] > 0 && p.position != q.position
                })
                .map(|(p, q)| [p.position, q.position])
        })
}

pub fn stains(world: &World) -> impl Iterator<Item = Stain> + '_ {
    world
        .mission
        .particles
        .tasks
        .iter()
        .filter_map(|task| match task {
            Task::Animation(a) if matches!(a.kind, 126 | 281) && a.delay == 0 => Some(a),
            _ => None,
        })
        .flat_map(|a| {
            a.frame
                .samples
                .iter()
                .filter(|p| p.delay == 0 && p.life > 0)
                .map(|p| Stain {
                    pool: a.kind == 281,
                    player_pool: a.player_pool(world),
                    position: p.position,
                    normal: p.axis,
                    size: [p.size.x, p.size.y],
                    color: p.color,
                    uv: p.uv,
                    angle: p.angle,
                })
        })
}

impl Stain {
    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    /// tnEffectSetAnimEnd's three 16×16 cells for type 126.
    pub fn tile(index: i32) -> [u16; 2] {
        match index {
            0 => [0x90, 0x20],
            1 => [0x80, 0x30],
            _ => [0x90, 0x30],
        }
    }

    pub fn opacity(&self) -> u8 {
        self.color[3]
    }

    fn sample(&self, pool_scale: f32) -> Particle {
        let mut sample = Particle::default();
        sample.position = self.position;
        sample.angle = self.angle;
        sample.size =
            Vec3::new(self.size[0], self.size[1], 0.) * if self.pool { pool_scale } else { 1. };
        sample.axis = self.normal;
        sample
    }

    pub fn radius(&self, pool_scale: f32) -> f32 {
        self.size[0].max(self.size[1]) * if self.pool { pool_scale } else { 1. }
    }

    /// World corners in the same texture order as the projected SSP quad.
    pub fn corners(&self, pool_scale: f32) -> [Vec3; 4] {
        self.sample(pool_scale).normal_quad(self.normal)
    }

    pub fn draw(
        &self,
        world: &World,
        view: Projection,
        pool_scale: f32,
        alpha: f32,
        mut emit: impl FnMut(Layer, Texture, Blend, Primitive),
    ) {
        if !view.particle_range(self.position) {
            return;
        }
        let (kind, layer) = if self.pool {
            (281, Layer::BloodPool)
        } else {
            (126, Layer::BloodMark)
        };
        let mut sample = self.sample(pool_scale);
        sample.life = 1;
        sample.color = self.color;
        sample.color[3] = (f32::from(self.opacity()) * alpha).round() as u8;
        sample.uv = self.uv;
        in_layer(view, layer, &mut emit, |draw| {
            draw.samples(world, kind, Vec3::ZERO, &[sample])
        });
    }
}
