use super::Step;
use crate::{
    math::{normalized, sin_cos, wrap},
    motion::transform,
    random::Random,
};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::effects::{Range, Recipe};

#[derive(Default, Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Particle {
    pub position: Vec3,
    pub(super) previous: Vec3,
    pub(super) axis: Vec3,
    pub(super) goal: glam::Vec4,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub size: Vec3,
    start: Vec3,
    target: Vec3,
    pub color: [u8; 4],
    pub uv: [u16; 2],
    // Only the render sample of primitive 3 uses this value. No retail
    // SSP enables its 0x04 flag on stage bundles 12..14.
    #[serde(skip)]
    pub(super) warp_divisor: u8,
    picture: i32,
    picture_frame: i32,
    pub angle: f32,
    spin: f32,
    frame: i32,
    duration: i32,
    material_frame: i32,
    material_duration: i32,
    fading: bool,
    pub life: i32,
    pub(super) delay: u16,
}

fn sample(range: &Range, axis: usize, r: f32) -> f32 {
    let low = range.minimum[axis];
    low + (range.maximum[axis] - low) * r
}

pub(super) fn random_phase(kind: u16) -> bool {
    matches!(
        kind,
        59 | 84
            | 85
            | 189
            | 190
            | 193
            | 205
            | 216
            | 350
            | 351
            | 248
            | 249
            | 352
            | 353
            | 251
            | 247
            | 337
            | 218
            | 6
            | 7
            | 8
            | 20
            | 23
            | 105
            | 106
            | 107
            | 293
            | 294
            | 82
            | 95
            | 100
            | 101
            | 174
            | 176
            | 177
            | 187
            | 188
            | 236
            | 284
            | 287
            | 295
            | 296
            | 340
            | 343
            | 344
    )
}

impl Particle {
    pub(super) fn orbit(&mut self, center: Vec3, angle: f32) {
        let (s, c) = sin_cos(angle);
        let d = self.position - center;
        let radial = normalized(Vec3::new(c * d.x + s * d.z, 0., -s * d.x + c * d.z)) * self.size.z;
        self.position = center + radial.with_y(d.y);
    }

    pub(super) fn wander(&mut self, random: &mut Random, timer: &mut dyn FnMut() -> u16) {
        self.goal.w -= 1.;
        if self.goal.w < 0. {
            self.goal.x += random.fraction(timer()) * 2. - 1.;
            self.goal.y += random.fraction(timer()) - 0.5;
            self.goal.z += random.fraction(timer()) * 2. - 1.;
            self.goal =
                normalized(self.goal.truncate()).extend((random.integer(1, timer()) + 2) as f32);
        }
        self.axis = normalized(self.axis + (self.goal.truncate() - self.axis) * 0.3);
        self.angle = 0.;
    }

    pub(super) fn fall(
        &mut self,
        r: &Recipe,
        eye: Vec3,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        self.wander(random, timer);
        self.velocity.y = sample(&r.velocity, 1, random.fraction(timer()));
        let distance = (self.position - eye).with_y(0.).length();
        if distance > 200. {
            let alpha = 1. - ((distance - 200.) / 200.).clamp(0., 1.);
            // A zero multiplier deliberately leaves the source alpha intact.
            if alpha > 0. {
                self.color[3] = (f32::from(self.color[3]) * alpha) as u8;
            }
        }
    }

    pub(super) fn normal_quad(&self, normal: Vec3) -> [Vec3; 4] {
        let up = if normal.x == 0. && normal.z == 0. {
            Vec3::Z
        } else {
            Vec3::Y
        };
        let side = crate::math::normalized(up.cross(normal));
        let up = crate::math::normalized(normal.cross(side));
        let (s, c) = crate::math::sin_cos(self.angle);
        let a = side * (c * self.size.x) + up * (s * self.size.y);
        let b = side * (s * self.size.x) - up * (c * self.size.y);
        [
            self.position - a,
            self.position + b,
            self.position - b,
            self.position + a,
        ]
    }

    pub(super) fn setup(
        &mut self,
        ctx: &mut Step,
        kind: u16,
        origin: Vec3,
        rotation: Mat4,
        restart: bool,
    ) {
        let r = &ctx.recipes[usize::from(kind)];
        self.sample(kind, r, restart, ctx.random, ctx.timer);
        let (position, velocity, acceleration) = (self.position, self.velocity, self.acceleration);
        if super::status::attached(kind) || kind == 245 {
            self.position = transform(rotation, position.extend(1.)).truncate();
            self.previous = self.position;
            return;
        }
        self.position = transform(rotation, position.extend(1.)).truncate() + origin;
        self.velocity = if matches!(kind, 350 | 351) {
            velocity
        } else {
            transform(rotation, velocity.extend(1.)).truncate()
        };
        self.acceleration = if matches!(
            kind, 86 | 93 | 94 | 96..=99 | 165 | 227 | 229..=231 | 236 | 237 | 246 | 252 |
            290 | 291 | 294 | 321..=324 | 329 | 330 | 332..=336 | 341..=346 | 350..=353
        ) {
            acceleration
        } else {
            transform(rotation, acceleration.extend(1.)).truncate()
        };
        if !restart && matches!(kind, 90..=94 | 99 | 239 | 240 | 249 | 290) {
            self.position.y = ctx.ground.height(self.position).y - 1.5;
        }
        if !restart && kind == 83 {
            self.position.y = ctx.ground.height(self.position).y - 10.;
        }
        self.previous = self.position;
        if !restart && matches!(kind, 126 | 281) {
            self.stain(ctx, kind);
        }
        if kind == 179 {
            self.axis = Vec3::NEG_Y;
        }
    }

    pub(crate) fn sample(
        &mut self,
        kind: u16,
        r: &Recipe,
        restart: bool,
        rng: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        let duration = r.duration[0] + rng.integer(r.duration[1] - r.duration[0], timer());
        let mut position = Vec3::ZERO;
        let mut velocity = Vec3::ZERO;
        let mut acceleration = Vec3::ZERO;
        for i in 0..3 {
            position[i] = sample(&r.position, i, rng.fraction(timer()));
            velocity[i] = sample(&r.velocity, i, rng.fraction(timer()));
            acceleration[i] = sample(&r.acceleration, i, rng.fraction(timer()));
        }
        self.position = position;
        self.velocity = velocity;
        self.acceleration = acceleration;
        if kind == 58 {
            self.axis = crate::math::normalized(Vec3::from_array(std::array::from_fn(|_| {
                -1. + 2. * rng.fraction(timer())
            })));
        } else if r.rotating && kind != 179 {
            // Literal double constants in tnEffectSetAnimPos.
            #[allow(clippy::approx_constant)]
            let angle = -3.14 + 6.28 * f64::from(rng.fraction(timer()));
            self.angle = angle as f32;
            self.spin = r.spin[0] + (r.spin[1] - r.spin[0]) * rng.fraction(timer());
        }
        for i in 0..3 {
            self.start[i] = sample(&r.start_size, i, rng.fraction(timer()));
            self.target[i] = sample(&r.target_size, i, rng.fraction(timer()));
        }
        self.size = self.start;
        if matches!(kind, 146 | 147) {
            self.start.y = self.start.x;
            self.target.y = self.target.x;
        }
        self.frame = 0;
        self.duration = if r.size_duration == r.duration[1] {
            duration
        } else {
            r.size_duration
        };
        self.color = r.colors[0];
        self.material_frame = 0;
        if kind == 300 {
            self.fading = false;
        }
        self.material_duration = if r.material_duration == r.duration[1] {
            duration
        } else {
            r.material_duration
        };
        if !restart {
            self.life = duration;
            self.fading = false;
            self.uv = r.texture.uv;
            self.picture_frame = 0;
            if matches!(kind, 4 | 207 | 225) {
                self.goal = glam::Vec4::W;
            }
            self.picture = if matches!(kind, 16 | 38..=40 | 145 | 268 | 279 | 280) {
                0
            } else {
                rng.integer(r.texture.pictures, timer())
            };
            if random_phase(kind) {
                self.material_frame = rng.integer(self.material_duration, timer());
            }
        }
    }

    pub(super) fn material_ended(&self) -> bool {
        self.material_frame >= self.material_duration
    }

    pub(super) fn play_tinted(&mut self, kind: u16, r: &Recipe, wind: Vec3, rgb: [u8; 3]) {
        let mut colors = r.colors;
        for c in &mut colors {
            c[..3].copy_from_slice(&rgb);
        }
        self.animate(kind, r, wind, colors);
    }

    pub(super) fn firefly(&mut self, anchor: Vec3, ctx: &mut Step) {
        if self.frame == 1 {
            if self.position.y - ctx.ground.height(self.position).y > -80. {
                self.velocity = Vec3::ZERO;
            }
            self.start.y = self.start.x;
            self.target.y = self.target.x;
        }
        if self.velocity != Vec3::ZERO {
            let attraction = (anchor - self.position).with_y(0.);
            self.velocity += crate::math::normalized(attraction) * 0.02;
        }
    }

    pub(super) fn enlarge(&mut self) {
        self.start = self.size;
        self.target = self.size * Vec3::new(1.5, 1.5, 1.);
        self.frame = 0;
        self.duration = 1;
    }

    pub(super) fn play(&mut self, kind: u16, r: &Recipe, wind: Vec3) {
        let mut fading = self.fading;
        self.tick_color(kind, r, wind, &mut fading);
        self.fading = fading;
    }

    pub(crate) fn monzen(&mut self, kind: u16, r: &Recipe, dim: &mut bool) {
        self.tick_color(kind, r, Vec3::ZERO, dim);
    }

    fn tick_color(&mut self, kind: u16, r: &Recipe, wind: Vec3, dim: &mut bool) {
        let colors = if *dim {
            let [red, green, blue, _] = r.colors[1];
            [r.colors[1], [red, green, blue, 0]]
        } else {
            r.colors
        };
        self.animate(kind, r, wind, colors);
        if kind == 300 && self.material_frame == self.material_duration >> 1 {
            *dim = true;
        }
        if matches!(
            kind,
            4 | 24 | 25 | 30 | 43 | 53 | 90 | 113 | 123 | 131..=137 | 141 | 146 | 147 |
            193 | 202..=204 | 214 | 219..=221 | 226 | 245 | 315 | 316 | 318 | 320 | 354
        ) && self.material_ended()
        {
            self.material_frame = 0;
            self.material_duration = self.life;
            *dim = true;
        }
        if matches!(kind, 146 | 147) && self.frame == self.duration {
            self.start = self.size;
            self.target = Vec3::ZERO;
            self.frame = 0;
            self.duration = self.life;
        }
    }

    fn animate(&mut self, kind: u16, r: &Recipe, wind: Vec3, colors: [[u8; 4]; 2]) {
        if r.rotating {
            self.angle = if matches!(kind, 58 | 179) {
                wrap(self.frame as f32 * r.spin[1])
            } else if matches!(kind, 31 | 42 | 119 | 147 | 192) {
                self.spin
            } else {
                wrap(self.angle + self.spin)
            };
        }
        self.previous = self.position;
        self.position += self.velocity;
        self.velocity += self.acceleration;
        if matches!(kind, 174 | 176 | 177 | 183 | 184) {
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
            for (i, channel) in self.color.iter_mut().enumerate() {
                *channel = (f32::from(colors[0][i]) * (1. - weight)
                    + f32::from(colors[1][i]) * weight) as u8;
            }
        }
        if matches!(kind, 126 | 127 | 281) {
            return;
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
