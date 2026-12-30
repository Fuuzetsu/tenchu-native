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

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Regional {
    horizontal: f32,
    acceleration: Vec3,
    speed: Vec3,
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
    partner: Option<Regional>,
}

fn limit(strong: bool) -> f32 {
    (1. / 60.) * if strong { 200. } else { 40. }
}

fn advance(speed: &mut Vec3, acceleration: Vec3, horizontal: f32, vertical: f32) {
    *speed += acceleration;
    // Two independent sign tests matter for the extra selector.
    for v in [&mut speed.x, &mut speed.z] {
        if *v > 0. && *v > horizontal {
            *v = horizontal;
        }
        if *v < 0. && *v < -horizontal {
            *v = -horizontal;
        }
    }
    speed.y = speed.y.clamp(0., vertical);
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
            partner: None,
        }
    }

    fn strong(&self, position: Vec3) -> Option<bool> {
        match self.episode {
            7 | 8 | 25 => Some(
                (7300. ..=10300.).contains(&position.x)
                    && (-12000. ..=-6000.).contains(&position.z),
            ),
            15..=17 | 29..=31 | 38 | 39 => Some(position.x < 19000.),
            _ => None,
        }
    }

    /// MapManDispTask changes the limits without restarting the countdown
    /// or changing the acceleration selected on an earlier frame.
    pub fn region(&mut self, position: Vec3) {
        if let Some(strong) = self.strong(position)
            && self.region != Some(strong)
        {
            self.region = Some(strong);
            self.horizontal = limit(strong);
            self.vertical = (1. / 60.) * 20.;
        }
    }

    /// The second camera shares the gust and blast slots. Only the
    /// regional limit, accumulated speed and acceleration can differ.
    pub(crate) fn partner_region(&mut self, position: Option<Vec3>) {
        if let Some(strong) = position.and_then(|p| self.strong(p)) {
            self.partner
                .get_or_insert(Regional {
                    horizontal: self.horizontal,
                    speed: self.speed,
                    acceleration: self.acceleration,
                })
                .horizontal = limit(strong);
        } else {
            self.partner = None;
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
            advance(
                &mut self.speed,
                self.acceleration,
                self.horizontal,
                self.vertical,
            );
            if let Some(p) = &mut self.partner {
                advance(&mut p.speed, p.acceleration, p.horizontal, self.vertical);
            }
            self.frames = frames.checked_sub(1);
        } else {
            let heading = PI * (2. * random.fraction(timer()));
            let strength = random.fraction(timer());
            let (sin, cos) = crate::math::trig::sin_cos(heading);
            let set_heading = |horizontal: f32, a: &mut Vec3| {
                let speed = 0.1 * (horizontal * strength);
                a.x = speed * -sin;
                a.z = speed * -cos;
            };
            set_heading(self.horizontal, &mut self.acceleration);
            let (interval, range) = if self.episode == 39 && self.region.is_none() {
                (0, 0)
            } else {
                (180, 300)
            };
            self.frames = Some((interval + random.integer(range, timer())) as u16);
            self.acceleration.y = 0.1 * (self.vertical * (random.fraction(timer()) - 0.5));
            if let Some(p) = &mut self.partner {
                set_heading(p.horizontal, &mut p.acceleration);
                p.acceleration.y = self.acceleration.y;
            }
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
        self.at_camera(position, false)
    }

    pub(crate) fn at_camera(&self, position: Vec3, partner: bool) -> Vec3 {
        let mut wind = self
            .partner
            .filter(|_| partner)
            .map_or(self.speed, |p| p.speed);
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
    fn paired_weather_shares_gust_rolls_and_uses_each_regions_cap() {
        let mut pair = Wind::new(7);
        let mut other = Wind::new(7);
        let mut leader = Wind::new(7);
        let mut seeds = [Random::default(); 3];
        for step in 0..600 {
            let a = Vec3::new(7300., 0., -6000.);
            let b = a + Vec3::Z;
            let (inside, outside) = if step < 250 { (a, b) } else { (b, a) };
            leader.region(inside);
            other.region(outside);
            pair.region(inside);
            pair.partner_region(Some(outside));
            for (state, random) in [&mut pair, &mut leader, &mut other]
                .into_iter()
                .zip(&mut seeds)
            {
                state.tick(random, &mut || 27143);
            }
            assert_eq!(seeds, [seeds[0]; 3]);
            assert_eq!(pair.at(Vec3::ZERO), leader.at(Vec3::ZERO));
            assert_eq!(pair.at_camera(Vec3::ZERO, true), other.at(Vec3::ZERO));
            if step == 100 {
                assert_ne!(leader.speed, other.speed);
            }
        }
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
