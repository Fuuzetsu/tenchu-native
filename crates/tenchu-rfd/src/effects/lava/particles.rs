use super::{Material, Vector, View};
use crate::{
    effects::{Vertex, scatter},
    math::wrap,
    random::Random,
};
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};

fn offset(rng: &mut Random, center: Vector, width: f32) -> Vector {
    let drift = Vec4::new(
        (rng.unit() - 0.5) * width,
        0.,
        (rng.unit() - 0.5) * width,
        0.,
    );
    (Vec4::from_array(center) + drift).to_array()
}

fn puff(view: &mut View, point: Vector, tile: i16, size: f32, color: u32) {
    let u = (f32::from(tile) * 32. + 0.5) / 256.;
    let quad = Vertex::square(size, [u, 0.5 / 256., u + 31. / 256., 31.5 / 256.]);
    view.billboard(Vec3::from_slice(&point), quad, color, Material::Add(6));
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Steam {
    center: Vector,
    direction: Vector,
    position: [Vector; 40],
    velocity: [Vector; 40],
    tile: [i16; 40],
    size: [f32; 40],
    color: u32,
    alpha: [u8; 40],
    timer: [i16; 40],
    phase: [i16; 40],
    pub life: i16,
    pad: i16,
}

impl Steam {
    pub(super) fn new(center: Vector, dy: f32, life: i16) -> Self {
        Self {
            center,
            direction: [0., dy, 0., 0.],
            life,
            color: 0x131515,
            ..Self::zeroed()
        }
    }

    pub(super) fn advance(&mut self, rng: &mut Random, wind: Option<Vector>, wide: bool) {
        let (spread, base, variance, growth) = if wide {
            (50., 30., 20., 1.)
        } else {
            (10., 10., 10., 2.)
        };
        for i in 0..40 {
            if self.phase[i] == 0 {
                self.position[i] = offset(rng, self.center, spread);
                self.velocity[i] = (Vec4::from_array(self.direction)
                    + Vec4::from_array(scatter(rng, 1.)))
                .to_array();
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = rng.unit() * variance + base;
                self.alpha[i] = 0;
                self.timer[i] = rng.below(60) as i16;
                self.phase[i] = 1;
            } else {
                let mut p = Vec4::from_array(self.position[i]);
                for v in &mut self.velocity[i][..3] {
                    *v *= 0.97;
                }
                if let Some(wind) = wind {
                    p += Vec4::from_array(wind);
                }
                self.position[i] = (p + Vec4::from_array(self.velocity[i])).to_array();
                self.size[i] += growth;
                self.alpha[i] = self.timer[i] as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if self.life > 60 {
                    self.phase[i] = 0;
                }
            }
        }
        self.life -= 1;
    }

    pub(super) fn draw(&self, view: &mut View) {
        for i in 0..40 {
            if self.phase[i] != 0 && self.timer[i] != 0 {
                let color = (u32::from(self.alpha[i]) << 24) | (self.color & 0xffffff);
                puff(view, self.position[i], self.tile[i], self.size[i], color);
            }
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Spray {
    center: Vector,
    position: [Vector; 16],
    velocity: [Vector; 16],
    angle: [f32; 16],
    spin: [f32; 16],
    tile: [i16; 16],
    size: [f32; 16],
    alpha: [u8; 16],
    timer: [i16; 16],
    phase: [i16; 16],
    pub life: i16,
    pad: i16,
}

impl Spray {
    pub(super) fn new(center: Vector, life: i16) -> Self {
        Self {
            center,
            life,
            ..Self::zeroed()
        }
    }

    pub(super) fn advance(&mut self, rng: &mut Random) {
        for i in 0..16 {
            if self.phase[i] == 0 {
                self.position[i] = offset(rng, self.center, 50.);
                self.velocity[i] = [
                    (rng.unit() - 0.5) * 3.,
                    (rng.unit() - 2.) * 1.5,
                    (rng.unit() - 0.5) * 3.,
                    0.,
                ];
                self.angle[i] = (rng.unit() - 0.5) * std::f32::consts::TAU;
                self.spin[i] = (rng.unit() - 0.5) * 0.02;
                self.tile[i] = rng.below(3) as i16;
                self.size[i] = rng.unit() * 5. + 5.;
                self.alpha[i] = 0;
                self.timer[i] = rng.below(60) as i16;
                self.phase[i] = 1;
            } else {
                for v in &mut self.velocity[i][..3] {
                    *v *= 0.95;
                }
                self.velocity[i][1] += 0.05;
                self.position[i] = (Vec4::from_array(self.position[i])
                    + Vec4::from_array(self.velocity[i]))
                .to_array();
                self.angle[i] = wrap(self.angle[i] + self.spin[i]);
                if self.tile[i] < 3 && self.timer[i] % 15 == 0 {
                    self.tile[i] += 1;
                }
                self.size[i] += 0.6;
                self.alpha[i] = (self.timer[i] * 4) as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if self.life > 60 {
                    self.phase[i] = 0;
                }
            }
        }
        self.life -= 1;
    }

    pub(super) fn draw(&self, view: &mut View) {
        for i in 0..16 {
            if self.phase[i] == 0 || self.timer[i] == 0 {
                continue;
            }
            let alpha = u32::from(self.alpha[i]);
            let color = (alpha << 24) | ((alpha >> 1) * 0x10101);
            let material = if i < 8 {
                Material::Alpha(4)
            } else {
                Material::Add(4)
            };
            let quad = Vertex::spinning(self.angle[i], self.size[i], self.tile[i] as u8, 0.5, true);
            view.billboard(Vec3::from_slice(&self.position[i]), quad, color, material);
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Smoke {
    center: Vector,
    position: [Vector; 50],
    velocity: [Vector; 50],
    tile: [i16; 50],
    size: [f32; 50],
    alpha: [u8; 50],
    timer: [i16; 50],
    phase: [i16; 50],
    pad: i16,
}

impl Smoke {
    pub(super) fn new() -> Self {
        Self {
            timer: std::array::from_fn(|i| i as i16 * 4),
            ..Self::zeroed()
        }
    }

    pub(super) fn advance(&mut self, rng: &mut Random, z: f32) {
        self.center = if z < -2700. {
            [1500., -50., -4200., 1.]
        } else {
            [2150., -630., -2300., 1.]
        };
        for i in 0..50 {
            if self.phase[i] == 0 {
                self.position[i] = offset(rng, self.center, 60.);
                self.velocity[i] = [
                    rng.unit() - 0.5,
                    (rng.unit() - 1.5) * 2.,
                    (rng.unit() - 0.5) * 2.,
                    0.,
                ];
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = rng.unit() * 30. + 60.;
                self.alpha[i] = 0;
                self.phase[i] = 1;
            } else {
                self.position[i] = (Vec4::from_array(self.position[i])
                    + Vec4::from_array(self.velocity[i]))
                .to_array();
                self.size[i] += 0.8;
                self.alpha[i] = (self.timer[i] / 4) as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else {
                    self.timer[i] = 200;
                    self.phase[i] = 0;
                }
            }
        }
    }

    pub(super) fn draw(&self, view: &mut View, z: f32) {
        for i in 0..50 {
            if self.phase[i] == 0 || self.timer[i] == 0 || z > -2700. && i % 4 < 2 {
                continue;
            }
            let color =
                (u32::from(self.alpha[i]) << 24) | if i % 2 != 0 { 0x7b7869 } else { 0x943000 };
            puff(view, self.position[i], self.tile[i], self.size[i], color);
        }
    }
}
