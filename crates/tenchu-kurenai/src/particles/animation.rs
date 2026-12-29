use super::Step;
use crate::{math::wrap, motion::transform};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::effects::{Range, Recipe};

#[derive(Default, Debug)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub size: Vec3,
    start: Vec3,
    target: Vec3,
    pub color: [u8; 4],
    pub uv: [u16; 2],
    picture: i32,
    picture_frame: i32,
    pub angle: f32,
    spin: f32,
    frame: i32,
    duration: i32,
    material_frame: i32,
    material_duration: i32,
    pub life: i32,
    pub(super) delay: u16,
}

fn sample(range: &Range, axis: usize, r: f32) -> f32 {
    let low = range.minimum[axis];
    low + (range.maximum[axis] - low) * r
}

impl Particle {
    pub(super) fn setup(
        &mut self,
        ctx: &mut Step,
        kind: u16,
        origin: Vec3,
        rotation: Mat4,
        restart: bool,
    ) {
        let r = &ctx.recipes[usize::from(kind)];
        let duration = r.duration[0] + ctx.integer(r.duration[1] - r.duration[0]);
        let mut position = Vec3::ZERO;
        let mut velocity = Vec3::ZERO;
        let mut acceleration = Vec3::ZERO;
        for i in 0..3 {
            position[i] = sample(&r.position, i, ctx.fraction());
            velocity[i] = sample(&r.velocity, i, ctx.fraction());
            acceleration[i] = sample(&r.acceleration, i, ctx.fraction());
        }
        self.position = transform(rotation, position.extend(1.)).truncate() + origin;
        self.velocity = transform(rotation, velocity.extend(1.)).truncate();
        self.acceleration = if matches!(kind, 93 | 94 | 96..=99 | 227 | 236 | 290) {
            acceleration
        } else {
            transform(rotation, acceleration.extend(1.)).truncate()
        };
        if r.rotating && kind != 179 {
            // Literal double constants in tnEffectSetAnimPos.
            #[allow(clippy::approx_constant)]
            let angle = -3.14 + 6.28 * f64::from(ctx.fraction());
            self.angle = angle as f32;
            self.spin = r.spin[0] + (r.spin[1] - r.spin[0]) * ctx.fraction();
        }
        for i in 0..3 {
            self.start[i] = sample(&r.start_size, i, ctx.fraction());
            self.target[i] = sample(&r.target_size, i, ctx.fraction());
        }
        self.size = self.start;
        self.frame = 0;
        self.duration = if r.size_duration == r.duration[1] {
            duration
        } else {
            r.size_duration
        };
        self.color = r.colors[0];
        self.material_frame = 0;
        self.material_duration = if r.material_duration == r.duration[1] {
            duration
        } else {
            r.material_duration
        };
        if !restart {
            self.life = duration;
            self.uv = r.texture.uv;
            self.picture = ctx.integer(r.texture.pictures);
            if matches!(kind, 93 | 94 | 99 | 239 | 240 | 290) {
                self.position.y = ctx.ground.height(self.position).y - 1.5;
            }
            if matches!(kind, 174 | 176 | 177 | 236 | 284 | 287) {
                self.material_frame = ctx.integer(self.material_duration);
            }
        }
    }

    pub(super) fn material_ended(&self) -> bool {
        self.material_frame >= self.material_duration
    }

    pub(super) fn play(&mut self, kind: u16, r: &Recipe, wind: Vec3) {
        if r.rotating {
            self.angle = if kind == 179 {
                wrap(self.frame as f32 * r.spin[1])
            } else {
                wrap(self.angle + self.spin)
            };
        }
        self.position += self.velocity;
        self.velocity += self.acceleration;
        if matches!(kind, 174 | 176 | 177) {
            self.position += wind * 0.2;
        }
        if self.frame < self.duration {
            self.frame += 1;
            let weight = self.frame as f32 / self.duration as f32;
            self.size = self.start * (1. - weight) + self.target * weight;
        }
        if self.material_frame < self.material_duration {
            self.material_frame += 1;
            let weight = self.material_frame as f32 / self.material_duration as f32;
            for i in 0..4 {
                self.color[i] = (f32::from(r.colors[0][i]) * (1. - weight)
                    + f32::from(r.colors[1][i]) * weight) as u8;
            }
        }
        let t = &r.texture;
        let pic = self.picture as u32;
        let indices = [pic & t.mask, pic.wrapping_shr(t.shift)];
        self.uv = std::array::from_fn(|i| {
            t.uv[i].wrapping_add(t.extent[i].wrapping_mul(indices[i] as u16))
        });
        self.picture_frame += 1;
        if self.picture_frame >= t.frame_duration {
            self.picture_frame = 0;
            self.picture += 1;
            if self.picture >= t.pictures {
                self.picture = 0;
            }
        }
    }
}
