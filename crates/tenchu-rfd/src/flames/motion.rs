//! Independent particles share the game's random sequence in layer and site order.
use crate::{math::wrap, random::Random};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layer {
    CandleFire,
    CandleSmoke,
    TorchFire,
    TorchCore,
    TorchSmoke,
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Particle {
    pub position: Vec3,
    velocity: Vec3,
    pub angle: f32,
    spin: f32,
    pub frame: i16,
    pub size: f32,
    pub alpha: u8,
    pub life: i16,
    pub active: bool,
}

impl Particle {
    pub fn tick_campfire(&mut self, origin: Vec3, wind: Option<Vec3>, rng: &mut Random) {
        if !self.active {
            let offset =
                (Vec3::new(rng.unit(), rng.unit(), rng.unit()) - Vec3::new(0.5, 0.6, 0.5)) * 40.;
            self.position = origin + offset;
            self.velocity = offset * 0.15;
            self.angle = (rng.unit() - 0.5) * PI;
            self.spin = (rng.unit() - 0.5) * 0.5;
            self.life = rng.below(30) as i16;
            self.size = 30.;
            self.alpha = (self.life * 8) as u8;
            self.frame = rng.below(4) as i16;
            self.active = true;
            return;
        }
        self.velocity *= 0.95;
        self.velocity.y -= 0.2;
        if let Some(wind) = wind {
            self.position += wind;
        }
        self.position += self.velocity;
        self.angle = wrap(self.angle + self.spin);
        if self.life != 0 {
            self.life -= 1;
        } else {
            self.active = false;
        }
        self.size -= 0.4;
        if self.alpha >= 8 {
            self.alpha -= 8;
        }
        if self.life % 6 == 0 {
            self.frame = (self.frame + 1) & 3;
        }
    }

    pub fn tick(&mut self, layer: Layer, origin: Vec3, wind: Option<Vec3>, rng: &mut Random) {
        use Layer::*;
        let candle = matches!(layer, CandleFire | CandleSmoke);
        let smoke = matches!(layer, CandleSmoke | TorchSmoke);
        let fire = matches!(layer, CandleFire | TorchFire);
        if !self.active {
            let offset = Vec3::new(rng.unit(), rng.unit(), rng.unit());
            let offset = if candle {
                offset - Vec3::new(0.5, 1., 0.5)
            } else if layer == TorchCore {
                (offset - Vec3::new(0.5, 0.7, 0.5)) * Vec3::new(8., 3., 8.)
            } else {
                (offset - Vec3::new(0.5, 0.8, 0.5)) * Vec3::new(5., 3., 5.)
            };
            self.position = origin + offset;
            if smoke {
                self.position.y -= if candle { 3. } else { 10. };
            }
            self.velocity = offset * 0.5;
            if fire {
                self.angle = (rng.unit() - 0.5) * PI;
                self.spin = (rng.unit() - 0.5) * 0.2;
            }
            if layer != TorchCore {
                self.frame = rng.below(4) as i16;
            }
            self.size = match layer {
                CandleFire => 6.,
                CandleSmoke => 2.,
                TorchFire | TorchSmoke => 20.,
                TorchCore => 40.,
            };
            self.alpha = 0;
            self.life = rng.below(match layer {
                CandleSmoke => 50,
                TorchSmoke => 60,
                _ => 30,
            }) as i16;
            self.active = true;
            return;
        }
        self.velocity *= 0.95;
        self.velocity.y -= match layer {
            CandleFire | CandleSmoke => 0.04,
            TorchCore => 0.5,
            _ => 0.25,
        };
        self.position += self.velocity;
        if let Some(wind) = wind {
            self.position += wind * if candle { 0.2 } else { 1. };
        }
        if fire {
            self.angle = wrap(self.angle + self.spin);
            if self.life % 6 == 0 {
                self.frame = (self.frame + 1) & 3;
            }
        }
        if smoke {
            self.size += if candle { 0.1 } else { 1. };
            self.alpha = (self.life << u32::from(candle)) as u8;
        } else {
            self.size -= if candle { 0.15 } else { 0.4 };
            self.alpha = (self.life << 3) as u8;
        }
        if self.life != 0 {
            self.life -= 1;
        } else {
            self.active = false;
        }
    }
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct CandleCore {
    pub position: Vec3,
    pub size: f32,
    pub active: bool,
    frame: i16,
    delay: i16,
}

impl CandleCore {
    pub fn tick(&mut self, origin: Vec3, rng: &mut Random) {
        if !self.active {
            self.size = rng.unit() * 2. + 2.;
            self.frame = rng.below(4) as i16;
            self.delay = rng.below(4) as i16;
            self.active = true;
        }
        self.position = origin;
        if self.delay == 0 {
            self.frame = (self.frame + 1) & 3;
            self.delay = rng.below(3) as i16 + 1;
        } else {
            self.delay -= 1;
        }
    }
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Glow {
    pub alpha: u8,
    level: u8,
    pub active: bool,
}

impl Glow {
    pub fn tick(&mut self, base: u8, rng: &mut Random) {
        if !self.active {
            self.level = rng.below(10) as u8;
            self.active = true;
        }
        self.alpha = base + self.level;
        if rng.below(2) != 0 {
            self.level = (self.level + 1).min(9);
        } else {
            self.level = self.level.saturating_sub(1);
        }
    }
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Mote {
    pub particle: Particle,
    radius: f32,
    height: f32,
}

impl Mote {
    pub fn tick(&mut self, origin: Vec3, rng: &mut Random) {
        let p = &mut self.particle;
        if !p.active {
            self.radius = rng.unit() * 20. + 20.;
            self.height = (rng.unit() - 0.5) * 70.;
            p.angle = wrap((rng.unit() - 0.5) * TAU);
            p.spin = wrap((rng.unit() - 0.5) * 0.05);
        } else {
            p.angle = wrap(p.angle + p.spin);
        }
        p.position = origin
            + Vec3::new(
                p.angle.sin() * self.radius,
                self.height,
                p.angle.cos() * self.radius,
            );
        if !p.active {
            p.frame = rng.below(4) as i16;
            p.size = rng.unit() * 20. + 30.;
            p.alpha = 0;
            p.life = rng.below(40) as i16;
            p.active = true;
        } else {
            p.alpha = (p.alpha + 1).min(p.life as u8);
            if p.life != 0 {
                p.life -= 1;
            } else {
                p.active = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glow_brightness_precedes_the_first_random_step() {
        let mut rng = Random(1);
        let mut glow = Glow::default();
        glow.tick(20, &mut rng);
        assert_eq!((glow.alpha, glow.level), (20, 1));
        glow.tick(20, &mut rng);
        assert_eq!(glow.alpha, 21);
    }

    #[test]
    fn campfire_cycles_the_tile_on_both_zero_life_ticks_before_respawn() {
        let mut fire = Particle {
            active: true,
            life: 1,
            frame: 3,
            alpha: 8,
            ..Default::default()
        };
        let mut rng = Random(7);
        fire.tick_campfire(Vec3::ZERO, None, &mut rng);
        assert_eq!(
            (fire.active, fire.life, fire.alpha, fire.frame),
            (true, 0, 0, 0)
        );
        fire.tick_campfire(Vec3::ZERO, None, &mut rng);
        assert_eq!(
            (fire.active, fire.life, fire.alpha, fire.frame),
            (false, 0, 0, 1)
        );
        assert_eq!(rng.0, 7);
    }

    #[test]
    fn last_tick_moves_and_changes_frame_before_the_particle_is_retired() {
        let mut fire = Particle {
            active: true,
            life: 1,
            frame: 3,
            ..Default::default()
        };
        let mut rng = Random(7);
        fire.tick(Layer::TorchFire, Vec3::ZERO, Some(Vec3::X), &mut rng);
        assert_eq!(fire.position, Vec3::new(1., -0.25, 0.));
        assert_eq!((fire.active, fire.alpha, fire.frame), (true, 8, 3));
        fire.tick(Layer::TorchFire, Vec3::ZERO, None, &mut rng);
        assert_eq!((fire.active, fire.alpha, fire.frame), (false, 0, 0));
        assert_eq!(rng.0, 7);
    }
}
