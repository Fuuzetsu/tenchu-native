use super::{Effects, Step, Task, Vec3};
use crate::math::wrap;
use std::f32::consts::TAU;

#[derive(Debug, PartialEq, Eq, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Layer {
    Fire,
    Fire2,
    Smoke,
    Spark,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ArrowExplosion {
    pub layer: Layer,
    pub origin: Vec3,
    pub remaining: i16,
    pub particles: Vec<Flare>,
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Flare {
    pub position: Vec3,
    pub previous: Vec3,
    pub velocity: Vec3,
    pub angle: f32,
    pub size: f32,
    pub picture: u8,
    pub alpha: u8,
    pub lifetime: u8,
    spin: f32,
    active: bool,
}

impl Effects {
    pub(crate) fn arrow_explosion(&mut self, origin: Vec3) {
        for (layer, remaining, count) in [
            (Layer::Fire, 60, 20),
            (Layer::Fire2, 80, 20),
            (Layer::Smoke, 160, 30),
            (Layer::Spark, 240, 30),
        ] {
            self.tasks.push(Task::Arrow(ArrowExplosion {
                layer,
                origin,
                remaining,
                particles: vec![Flare::default(); count],
            }));
        }
    }
}

impl ArrowExplosion {
    pub(super) fn tick(&mut self, ctx: &mut Step) {
        let remaining = self.remaining;
        self.remaining -= 1;
        if remaining == 0
            || self.layer == Layer::Fire2 && remaining > 70
            || self.layer == Layer::Smoke && remaining > 150
        {
            return;
        }
        for p in &mut self.particles {
            if self.layer == Layer::Spark {
                p.spark(self.origin, ctx);
            } else if !p.active {
                p.start(self.layer, self.origin, remaining, ctx);
            } else {
                p.advance(self.layer, remaining);
            }
        }
    }
}

fn velocity(ctx: &mut Step, y: f32) -> Vec3 {
    Vec3::new(
        -0.5 + ctx.fraction(),
        y + ctx.fraction(),
        -0.5 + ctx.fraction(),
    ) * 5.
}

impl Flare {
    fn spark(&mut self, origin: Vec3, ctx: &mut Step) {
        if self.active {
            self.previous = self.position;
            self.velocity.y += 0.05;
            if self.alpha > 2 {
                self.alpha -= 2;
            }
        } else {
            self.velocity = velocity(ctx, -0.8);
            self.previous = origin;
            self.alpha = 224;
            self.active = true;
        }
        self.position = self.previous + self.velocity;
    }

    fn start(&mut self, layer: Layer, origin: Vec3, remaining: i16, ctx: &mut Step) {
        self.position = origin;
        if layer == Layer::Smoke {
            self.position += Vec3::new(
                -0.5 + ctx.fraction(),
                -0.5 + ctx.fraction(),
                -0.5 + ctx.fraction(),
            ) * 100.;
        }
        self.velocity = velocity(ctx, -0.7);
        if layer == Layer::Smoke {
            self.velocity.y *= 0.5;
        }
        if layer != Layer::Fire {
            self.position += self.velocity;
        }
        if layer != Layer::Smoke {
            self.angle = (-0.5 + ctx.fraction()) * TAU;
            self.spin = (-0.5 + ctx.fraction()) * if layer == Layer::Fire { 0.05 } else { 0.07 };
        }
        self.lifetime = ctx.integer(if layer == Layer::Fire { 20 } else { 60 }) as u8;
        let size = 5. * ctx.fraction();
        self.size = match layer {
            Layer::Fire => 60. + size,
            Layer::Fire2 => f32::from(remaining) + (20. + size),
            Layer::Smoke => 40. + size,
            Layer::Spark => unreachable!(),
        };
        self.picture = if layer == Layer::Fire2 {
            0
        } else {
            ctx.integer(4) as u8
        };
        self.alpha = if layer == Layer::Fire {
            40 + self.lifetime
        } else {
            self.lifetime
        };
        self.active = true;
    }

    fn advance(&mut self, layer: Layer, remaining: i16) {
        let (gravity, interval, restart) = match layer {
            Layer::Fire => (0.05, 5, 25),
            Layer::Fire2 => (0.07, 10, 40),
            Layer::Smoke => (0.07, 10, 110),
            Layer::Spark => unreachable!(),
        };
        self.velocity.y -= gravity;
        self.position += self.velocity;
        self.angle = wrap(self.angle + self.spin);
        self.lifetime = self.lifetime.saturating_sub(1);
        self.size += 4.;
        if self.lifetime.is_multiple_of(interval) {
            self.picture = (self.picture + 1) & 3;
        }
        self.alpha = match layer {
            Layer::Smoke => self.alpha.wrapping_sub(1),
            Layer::Fire if remaining < 25 => self.alpha.saturating_sub(2),
            _ => self.alpha.saturating_sub(1),
        };
        self.active = self.lifetime != 0 || remaining <= restart;
    }
}
