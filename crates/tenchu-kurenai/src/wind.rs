//! The priority-zero wind task, regional overrides and eight blast slots.
//! All three wind tables on SLPS-25384 select the random mode.
use crate::{math::normalized, mission::HitEvent, random::Random};
use glam::Vec3;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Blast {
    position: Vec3,
    strength: f32,
    radius: f32,
    expansion: f32,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wind {
    episode: u8,
    region: Option<bool>,
    horizontal: f32,
    vertical: f32,
    frames: Option<u16>,
    acceleration: Vec3,
    pub speed: Vec3,
    blasts: [Option<Blast>; 8],
}

impl Wind {
    pub fn new(episode: u8) -> Self {
        // Selector 39 reads the padding and the start of the following
        // object after the seven extra rows. Stage 7 later sets a region.
        let (horizontal, vertical) = if episode == 39 {
            (-145., 0.)
        } else {
            (200., 20.)
        };
        Self {
            episode,
            region: None,
            horizontal: (1. / 60.) * horizontal,
            vertical: (1. / 60.) * vertical,
            frames: None,
            acceleration: Vec3::ZERO,
            speed: Vec3::ZERO,
            blasts: [None; 8],
        }
    }

    /// MapManDispTask changes the limits without restarting the countdown
    /// or changing the acceleration selected on an earlier frame.
    pub fn region(&mut self, position: Vec3) {
        let strong = match self.episode {
            7 | 8 | 25 => {
                (7300. ..=10300.).contains(&position.x) && (-12000. ..=-6000.).contains(&position.z)
            }
            15..=17 | 29..=31 | 38 | 39 => position.x < 19000.,
            _ => return,
        };
        if self.region != Some(strong) {
            self.region = Some(strong);
            self.horizontal = (1. / 60.) * if strong { 200. } else { 40. };
            self.vertical = (1. / 60.) * 20.;
        }
    }

    /// Consume this tick's item blasts once, before sampling wind for skin.
    pub fn events(&mut self, events: &[HitEvent]) {
        for event in events {
            if let HitEvent::Blast {
                position,
                wind: [strength, radius, expansion],
                ..
            } = *event
                && let Some(slot) = self.blasts.iter_mut().find(|b| b.is_none())
            {
                *slot = Some(Blast {
                    position,
                    strength,
                    radius,
                    expansion,
                });
            }
        }
    }

    pub fn tick(&mut self, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        if let Some(frames) = self.frames {
            self.speed += self.acceleration;
            // Two independent sign tests matter for the extra selector.
            for v in [&mut self.speed.x, &mut self.speed.z] {
                if *v > 0. && *v > self.horizontal {
                    *v = self.horizontal;
                }
                if *v < 0. && *v < -self.horizontal {
                    *v = -self.horizontal;
                }
            }
            self.speed.y = self.speed.y.clamp(0., self.vertical);
            self.frames = frames.checked_sub(1);
        } else {
            let heading = PI * (2. * random.fraction(timer()));
            let speed = 0.1 * (self.horizontal * random.fraction(timer()));
            self.acceleration.x = speed * -heading.sin();
            self.acceleration.z = speed * -heading.cos();
            let (interval, range) = if self.episode == 39 && self.region.is_none() {
                (0, 0)
            } else {
                (180, 300)
            };
            self.frames = Some((interval + random.integer(range, timer())) as u16);
            self.acceleration.y = 0.1 * (self.vertical * (random.fraction(timer()) - 0.5));
        }
        for slot in &mut self.blasts {
            if let Some(blast) = slot {
                blast.radius += blast.expansion;
                blast.strength *= 0.9;
                if blast.strength <= 0.1 {
                    *slot = None;
                }
            }
        }
    }

    pub fn at(&self, position: Vec3) -> Vec3 {
        let mut wind = self.speed;
        for blast in self.blasts.iter().flatten() {
            let direction = position - blast.position;
            if direction.length() < blast.radius {
                wind += normalized(direction) * (50. * blast.strength);
            }
        }
        wind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_limits_existing_gust_without_new_random_draws() {
        let mut wind = Wind::new(7);
        let mut random = Random::default();
        let mut samples = [0, 32768, 32768, 49152].into_iter();
        wind.tick(&mut random, &mut || samples.next().unwrap());
        assert_eq!(wind.speed, Vec3::ZERO);
        // Lower 16 bits are 0, 32768, 0 and 49152. Interval is exactly 180.
        for _ in 0..10 {
            wind.tick(&mut random, &mut || panic!());
        }
        assert!((wind.speed.z + 1.666666).abs() < 0.00001);
        assert!(wind.speed.y > 0.);
        wind.region(Vec3::new(7300., 0., -6000.));
        wind.tick(&mut random, &mut || panic!());
        assert!(wind.speed.z < -1.8);
        wind.region(Vec3::new(7300., 0., -5999.));
        for _ in 11..181 {
            wind.tick(&mut random, &mut || panic!());
        }
        assert_eq!(wind.speed.z, -(1. / 60.) * 40.);
        let mut reads = 0;
        wind.tick(&mut random, &mut || {
            reads += 1;
            0
        });
        assert_eq!(reads, 4);
    }

    #[test]
    fn blasts_expand_use_strict_radius_and_reuse_expired_slots() {
        let mut wind = Wind::new(0);
        let mut random = Random::default();
        let event = HitEvent::Blast {
            position: Vec3::ZERO,
            quake_origin: Vec3::ZERO,
            wind: [15., 100., 13.],
            quake: [0.; 3],
            horizontal_chance: 0,
        };
        wind.events(&[event; 9]);
        assert_eq!(wind.at(Vec3::ZERO), Vec3::ZERO);
        assert_eq!(wind.at(Vec3::X * 100.), Vec3::ZERO);
        assert_eq!(wind.at(Vec3::X), Vec3::X * 6000.);
        wind.tick(&mut random, &mut || 0);
        assert_eq!(wind.at(Vec3::X * 100.), Vec3::X * 5400.);
        for _ in 1..48 {
            wind.tick(&mut random, &mut || 0);
        }
        assert_eq!(wind.at(Vec3::X), Vec3::ZERO);
        wind.events(&[event]);
        assert_eq!(wind.at(Vec3::X), Vec3::X * 750.);
    }
}
