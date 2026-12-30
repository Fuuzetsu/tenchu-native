//! Camera-independent samples from the two floor-aligned SSP tasks.
//! The host may keep a sample after its original task retires.
use super::{Blend, Layer, Primitive, Projection, Texture, World, in_layer};
use crate::particles::{Particle, Task};
use glam::Vec3;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Stain {
    pub pool: bool,
    pub position: Vec3,
    pub angle: f32,
    normal: Vec3,
    size: [f32; 2],
    color: [u8; 4],
    uv: [u16; 2],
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
    pub fn opacity(&self) -> u8 {
        self.color[3]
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
        let (kind, layer, scale) = if self.pool {
            (281, Layer::BloodPool, pool_scale)
        } else {
            (126, Layer::BloodMark, 1.)
        };
        let mut sample = Particle::default();
        sample.life = 1;
        sample.position = self.position;
        sample.axis = self.normal;
        sample.angle = self.angle;
        sample.size = Vec3::new(self.size[0], self.size[1], 0.) * scale;
        sample.color = self.color;
        sample.color[3] = (f32::from(self.opacity()) * alpha).round() as u8;
        sample.uv = self.uv;
        in_layer(view, layer, &mut emit, |draw| {
            draw.samples(world, kind, Vec3::ZERO, &[sample])
        });
    }
}
