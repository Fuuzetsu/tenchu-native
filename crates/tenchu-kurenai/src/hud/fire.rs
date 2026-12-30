use super::{Blend, Quad};
use crate::{math::wrap, random::Random};
use std::f32::consts::PI;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Particle {
    started: bool,
    active: bool,
    velocity: [f32; 2],
    offset: [f32; 2],
    angle: f32,
    angular_velocity: f32,
    life: i16,
    radius: f32,
    alpha: u8,
    frame: i16,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Fire {
    #[serde(with = "serde_big_array::BigArray")]
    particles: [Particle; 40],
    fading: bool,
    remaining: u8,
    pub(super) status: i16,
}

impl Fire {
    pub(super) fn new() -> Self {
        Self {
            particles: [Particle::default(); 40],
            fading: false,
            remaining: 30,
            status: 0,
        }
    }

    pub(super) fn tick(
        &mut self,
        status: i16,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        if self.remaining == 0 {
            return false;
        }
        self.status = status;
        for p in &mut self.particles {
            if !p.active {
                p.velocity[0] = (random.fraction(timer()) - 0.5) * 4.;
                p.velocity[1] = (random.fraction(timer()) - 0.7) * 5.;
                if status & 4 != 0 {
                    p.velocity = p.velocity.map(|v| v * 0.55);
                }
                if !p.started {
                    p.velocity = p.velocity.map(|v| v * 1.5);
                }
                p.offset = [p.velocity[0] * 6., p.velocity[1] * 7. + 5.];
                p.angle = (random.fraction(timer()) - 0.5) * PI;
                p.angular_velocity = (random.fraction(timer()) - 0.5) * 0.3;
                p.life = random.integer(30, timer()) as i16;
                p.radius = 36.;
                p.alpha = (p.life << 3) as u8;
                p.frame = random.integer(4, timer()) as i16;
                p.started = true;
                p.active = true;
            } else {
                p.velocity[0] *= 0.95;
                p.velocity[1] *= 0.95;
                p.velocity[1] -= 0.1;
                p.offset[0] += p.velocity[0];
                p.offset[1] += p.velocity[1];
                p.angle = wrap(p.angle + p.angular_velocity);
                if p.life != 0 {
                    p.life -= 1;
                } else if status & 0x14 != 0 {
                    p.active = false;
                }
                p.radius -= 1.;
                if p.alpha >= 8 {
                    p.alpha -= 8;
                }
                if p.life % 6 == 0 {
                    p.frame = (p.frame + 1) % 4;
                }
            }
        }
        if status & 0x14 == 0 {
            self.fading = true;
        }
        if self.fading {
            self.remaining -= 1;
        }
        true
    }

    pub(super) fn draw(&self, output: &mut Vec<Quad>) {
        let fixed = |v: f32| (v * 16.) as i32;
        for p in self.particles.iter().filter(|p| p.active) {
            let x = 42 * 16 + fixed(p.offset[0]);
            let y = fixed(157. * 0.625 * 2.) + (fixed(p.offset[1]) >> 1);
            let (sin, cos) = crate::math::trig::sin_cos(p.angle);
            let c = fixed(p.radius * 0.8 * cos);
            let s = fixed(p.radius * sin);
            let u = f32::from(p.frame) * 32. + 0.5;
            let color = if self.status & 16 != 0 {
                [228, 88, 10, p.alpha]
            } else {
                [40, 50, 118, p.alpha]
            };
            let mut quad = Quad::rect(5, [0.; 4], [u, 160.5, u + 31., 191.5], color, Blend::Add);
            quad.xy = [
                [x - c, y - (s >> 1)],
                [x + s, y - (c >> 1)],
                [x - s, y + (c >> 1)],
                [x + c, y + (s >> 1)],
            ]
            .map(|point| point.map(|v| v as f32 / 16.));
            output.push(quad);
        }
    }
}
