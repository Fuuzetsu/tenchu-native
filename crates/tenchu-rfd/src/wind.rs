//! Ambient wind and the eight overlapping pressure waves sampled by cloth.
mod bridge;
use crate::random::Random;
use glam::Vec3;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Air {
    pub velocity: Vec3,
    change: Vec3,
    horizontal: f32,
    vertical: f32,
    period: i16,
    remaining: i16,
    moving: bool,
    gusts: [Gust; 8],
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Gust {
    center: Vec3,
    radius: f32,
    step: f32,
    strength: f32,
    active: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Parameters {
    pub horizontal: f32,
    pub vertical: f32,
    pub period: i16,
}

impl Parameters {
    pub fn stage(stage: u32) -> Self {
        let (horizontal, vertical, period) = match stage {
            0 => (1., 0.1, 3000),
            1 => (0.5, 0., 300),
            3 => (1., 0.4, 3000),
            5 | 7 | 11 => (0.3, 0., 300),
            6 => (0.4, 1., 300),
            8 => (1., 0., 60),
            _ => (0.5, 0.4, 60),
        };
        Self {
            horizontal,
            vertical,
            period,
        }
    }
}

impl Air {
    pub fn start(&mut self, parameters: Parameters, rng: &mut Random) {
        self.velocity = Vec3::ZERO;
        self.horizontal = parameters.horizontal;
        self.vertical = parameters.vertical;
        self.period = parameters.period;
        self.roll(rng);
        // Startup consumes a change, then enters phase zero to reroll it.
        self.moving = false;
    }

    fn roll(&mut self, rng: &mut Random) {
        self.change = Vec3::new(
            (rng.unit() - 0.5) * 0.1 * self.horizontal,
            (rng.unit() - 0.5) * 0.1 * self.vertical,
            (rng.unit() - 0.5) * 0.1 * self.horizontal,
        );
        self.remaining = rng.below(i32::from(self.period)) as i16;
    }

    pub fn tick(&mut self, rng: &mut Random) {
        if !self.moving {
            self.roll(rng);
            self.moving = true;
            return;
        }
        self.velocity.x += self.change.x;
        self.velocity.z += self.change.z;
        for v in [&mut self.velocity.x, &mut self.velocity.z] {
            if *v > 0. && *v > self.horizontal {
                *v = self.horizontal;
            }
            if *v < 0. && *v < -self.horizontal {
                *v = -self.horizontal;
            }
        }
        self.velocity.y += self.change.y;
        if self.velocity.y > 0. && self.velocity.y > self.vertical {
            self.velocity.y = self.vertical;
        }
        if self.velocity.y < 0. {
            self.velocity.y = 0.;
        }
        if self.remaining != 0 {
            self.remaining = self.remaining.wrapping_sub(1);
        } else {
            self.moving = false;
        }
    }

    pub fn clear(&mut self) {
        self.gusts.fill(Gust::default());
    }

    pub fn emit(&mut self, center: Vec3, strength: f32, radius: f32, step: f32) {
        if let Some(slot) = self.gusts.iter_mut().find(|g| !g.active) {
            *slot = Gust {
                center,
                strength,
                radius,
                step,
                active: true,
            };
        }
    }

    pub fn decay(&mut self) {
        for gust in &mut self.gusts {
            if gust.active {
                gust.radius += gust.step;
                gust.strength *= 0.9;
                if gust.strength <= 0.1 {
                    gust.active = false;
                }
            }
        }
    }

    pub fn cloth(&self, position: Vec3, ambient: bool, weapon: bool) -> Vec3 {
        let mut force = Vec3::ZERO;
        if weapon {
            for gust in &self.gusts {
                if !gust.active {
                    continue;
                }
                let delta = position - gust.center;
                let length = delta.length();
                if length < gust.radius {
                    let outward = if length != 0. {
                        delta * (1. / length)
                    } else {
                        Vec3::ZERO
                    };
                    force += outward * (gust.strength * 50.);
                }
            }
        }
        if ambient {
            force += self.velocity;
        }
        Vec3::new(-force.x, force.y, -force.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_duration_still_applies_one_change_between_rerolls() {
        let mut air = Air::default();
        let mut rng = Random(1);
        air.start(
            Parameters {
                horizontal: 1.,
                vertical: 1.,
                period: 0,
            },
            &mut rng,
        );
        assert_eq!(rng.0, 0xe7847115);
        air.tick(&mut rng);
        assert_eq!(rng.0, 0x72ae7869);
        assert_eq!(air.velocity, Vec3::ZERO);
        assert!(air.change.y < 0.);
        let step = Vec3::new(air.change.x, 0., air.change.z);
        air.tick(&mut rng);
        assert_eq!(air.velocity, step);
        assert_eq!(rng.0, 0x72ae7869);
        air.tick(&mut rng);
        assert_eq!(air.velocity, step);
        assert_ne!(rng.0, 0x72ae7869);
    }

    #[test]
    fn cloth_excludes_the_boundary_and_gust_centres_do_not_create_nan() {
        let mut air = Air::default();
        air.emit(Vec3::ZERO, 0.5, 1., 0.5);
        assert_eq!(air.cloth(Vec3::X, false, true), Vec3::ZERO);
        assert_eq!(air.cloth(Vec3::ZERO, false, true), Vec3::ZERO);
        air.decay();
        assert_eq!(air.cloth(Vec3::X, false, true), -Vec3::X * 22.5);
        assert_eq!(air.cloth(Vec3::Y, false, true), Vec3::Y * 22.5);
    }
}
