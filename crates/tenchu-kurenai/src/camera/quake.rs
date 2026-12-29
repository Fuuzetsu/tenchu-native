//! A single priority 12000 quake task is overwritten by each in-range request.
use crate::random::Random;
use glam::{Vec2, Vec3};
use std::f32::consts::PI;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Quake {
    pub eye: Option<Vec3>,
    pub center: Vec2,
    pub roll: f32,
    task: Option<Oscillation>,
}

impl Default for Quake {
    fn default() -> Self {
        Self {
            eye: None,
            center: Vec2::splat(2048.),
            roll: 0.,
            task: None,
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Oscillation {
    amplitude: f32,
    divisor: f32,
    decay: f32,
    horizontal_chance: i32,
    axis: usize,
    phase: u8,
    roll_amplitude: f32,
    roll: f32,
    roll_frames: i8,
}

impl Quake {
    pub fn start(
        &mut self,
        source: Vec3,
        [mut amplitude, decay, roll_degrees]: [f32; 3],
        horizontal_chance: i16,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        let Some(eye) = self.eye else {
            return;
        };
        let mut distance = eye.distance(source);
        if distance > amplitude * 250. {
            return;
        }
        distance -= amplitude * 100.;
        if distance > 0. {
            amplitude *= (150. - distance) / 150.;
        }
        let roll_amplitude = roll_degrees / 180. * PI;
        let roll = if random.integer(1, timer()) != 0 {
            -roll_amplitude
        } else {
            roll_amplitude
        };
        self.task = Some(Oscillation {
            amplitude,
            divisor: 1.,
            decay,
            horizontal_chance: i32::from(horizontal_chance),
            axis: usize::from(horizontal_chance <= 50),
            phase: 0,
            roll_amplitude,
            roll,
            roll_frames: random.integer(4, timer()) as i8 + 4,
        });
    }

    pub fn tick(&mut self, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        let Some(task) = self.task.as_mut() else {
            return;
        };
        self.center = Vec2::splat(2048.);
        let shift = if task.phase & 2 != 0 {
            -task.amplitude
        } else {
            task.amplitude
        };
        self.center[task.axis] += shift / task.divisor;
        task.phase = (task.phase + 1) & 3;
        if task.phase == 0 {
            task.divisor += task.decay;
            if task.divisor > task.amplitude {
                self.center = Vec2::splat(2048.);
                self.roll = 0.;
                self.task = None;
                return;
            }
            task.axis = usize::from(random.integer(100, timer()) >= task.horizontal_chance);
        }
        if task.roll_frames < 0 {
            let roll = if random.integer(1, timer()) != 0 {
                -task.roll_amplitude
            } else {
                task.roll_amplitude
            };
            task.roll = roll / task.divisor;
            task.roll_frames = random.integer(4, timer()) as i8 + 4;
        }
        self.roll = if task.roll_frames & !1 == 0 {
            task.roll
        } else {
            0.
        };
        task.roll_frames -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_inverts_displacement_and_resets_on_fourth_tick() {
        let mut quake = Quake {
            eye: Some(Vec3::ZERO),
            ..Default::default()
        };
        let mut rng = Random::default();
        let mut count = 0;
        let mut timer = || {
            count += 1;
            0
        };
        quake.start(Vec3::Z * 1501., [6., 0.35, 1.], 50, &mut rng, &mut timer);
        assert!(quake.task.is_none());
        quake.start(Vec3::Z * 1500., [6., 0.35, 1.], 50, &mut rng, &mut timer);
        for y in [2018., 2018., 2078., 2048.] {
            quake.tick(&mut rng, &mut timer);
            assert_eq!(quake.center, Vec2::new(2048., y));
        }
        assert_eq!(count, 2);
        assert!(quake.task.is_none());
        assert_eq!(quake.roll, 0.);
    }

    #[test]
    fn roll_and_phase_change_the_projection() {
        use crate::{player::View, projection::Projection};
        let mut quake = Quake {
            eye: Some(Vec3::ZERO),
            ..Default::default()
        };
        let mut rng = Random::default();
        let mut count = 0;
        let mut timer = || {
            count += 1;
            0
        };
        quake.start(Vec3::Z * 600., [6., 0.35, 90.], 50, &mut rng, &mut timer);
        for _ in 0..3 {
            quake.tick(&mut rng, &mut timer);
        }
        assert_eq!(quake.roll, 0.);
        quake.tick(&mut rng, &mut timer);
        let view = View {
            target: Vec3::Z,
            ..Default::default()
        };
        let projection = Projection::camera(view, 450., quake.center, quake.roll);
        let point = projection.project(Vec3::new(10., 0., 450.)).unwrap();
        assert_eq!((point.x, point.y), (2048., 2035.75));
        quake.tick(&mut rng, &mut timer);
        assert!((quake.center.x - 2052.4443).abs() < 0.001);
        quake.tick(&mut rng, &mut timer);
        assert_eq!(quake.roll, 0.);
        assert_eq!(count, 5);
    }
}
