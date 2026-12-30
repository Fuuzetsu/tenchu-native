//! A single priority 12000 quake task is overwritten by each in-range request.
use crate::{mission::HitEvent, random::Random};
use glam::{Vec2, Vec3};
use std::f32::consts::PI;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Quake {
    pub eye: Option<Vec3>,
    pub center: Vec2,
    pub roll: f32,
    task: Task,
}

impl Default for Quake {
    fn default() -> Self {
        Self {
            eye: None,
            center: Vec2::splat(2048.),
            roll: 0.,
            task: Task::Off,
        }
    }
}

// Off and Active preserve the two former Option<Oscillation> records.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
enum Task {
    Off,
    Active(Oscillation),
    Observer {
        active: Option<Oscillation>,
        view: Option<Oscillation>,
        center: Vec2,
        roll: f32,
    },
}

impl Task {
    fn active(&self) -> Option<Oscillation> {
        match *self {
            Self::Off => None,
            Self::Active(task) => Some(task),
            Self::Observer { active, .. } => active,
        }
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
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
        amount: [f32; 3],
        horizontal_chance: i16,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        if let Some(task) =
            Oscillation::start(self.eye, source, amount, horizontal_chance, random, timer)
        {
            self.task = Task::Active(task);
        }
    }

    /// Forward an item request once to the other camera. Its visual motion
    /// never samples Timer 0 or displaces a gameplay task's random draws.
    pub(crate) fn observe(&mut self, events: &[HitEvent], mut random: Random) {
        for event in events {
            let (position, amount, chance) = match *event {
                HitEvent::Blast {
                    quake_origin,
                    quake,
                    horizontal_chance,
                    ..
                } => (quake_origin, quake, horizontal_chance),
                HitEvent::Quake {
                    position,
                    quake,
                    horizontal_chance,
                } => (position, quake, horizontal_chance),
                _ => continue,
            };
            if let Some(view) =
                Oscillation::start(self.eye, position, amount, chance, &mut random, &mut || 0)
            {
                self.task = Task::Observer {
                    active: self.task.active(),
                    view: Some(view),
                    center: self.center,
                    roll: self.roll,
                };
            }
        }
    }

    pub(crate) fn display(&self) -> (Vec2, f32) {
        match self.task {
            Task::Observer { center, roll, .. } => (center, roll),
            _ => (self.center, self.roll),
        }
    }

    pub fn tick(&mut self, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        // A later observed blast can visually replace a local one. The
        // original task still runs on the game's stream in source order.
        let mut active = self.task.active();
        if let Some(task) = &mut active {
            if let Some(frame) = task.tick(random, timer) {
                (self.center, self.roll) = frame;
            } else {
                self.center = Vec2::splat(2048.);
                self.roll = 0.;
                active = None;
            }
        }
        if let Task::Observer {
            active: stored,
            view,
            center,
            roll,
        } = &mut self.task
        {
            *stored = active;
            let mut preview = *random;
            if let Some(frame) = view.as_mut().and_then(|q| q.tick(&mut preview, &mut || 0)) {
                (*center, *roll) = frame;
            } else if active.is_some() {
                // A shorter replacement never resumes the older shake.
                *view = None;
                *center = Vec2::splat(2048.);
                *roll = 0.;
            } else {
                self.task = Task::Off;
            }
        } else {
            self.task = active.map_or(Task::Off, Task::Active);
        }
    }
}

impl Oscillation {
    fn start(
        eye: Option<Vec3>,
        source: Vec3,
        [mut amplitude, decay, roll_degrees]: [f32; 3],
        horizontal_chance: i16,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) -> Option<Self> {
        let mut distance = eye?.distance(source);
        if distance > amplitude * 250. {
            return None;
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
        Some(Self {
            amplitude,
            divisor: 1.,
            decay,
            horizontal_chance: i32::from(horizontal_chance),
            axis: usize::from(horizontal_chance <= 50),
            phase: 0,
            roll_amplitude,
            roll,
            roll_frames: random.integer(4, timer()) as i8 + 4,
        })
    }

    fn tick(
        &mut self,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) -> Option<(Vec2, f32)> {
        let mut center = Vec2::splat(2048.);
        let shift = if self.phase & 2 != 0 {
            -self.amplitude
        } else {
            self.amplitude
        };
        center[self.axis] += shift / self.divisor;
        self.phase = (self.phase + 1) & 3;
        if self.phase == 0 {
            self.divisor += self.decay;
            if self.divisor > self.amplitude {
                return None;
            }
            self.axis = usize::from(random.integer(100, timer()) >= self.horizontal_chance);
        }
        if self.roll_frames < 0 {
            let roll = if random.integer(1, timer()) != 0 {
                -self.roll_amplitude
            } else {
                self.roll_amplitude
            };
            self.roll = roll / self.divisor;
            self.roll_frames = random.integer(4, timer()) as i8 + 4;
        }
        let roll = if self.roll_frames & !1 == 0 {
            self.roll
        } else {
            0.
        };
        self.roll_frames -= 1;
        Some((center, roll))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scroll(distance: f32) -> HitEvent {
        HitEvent::Quake {
            position: Vec3::Z * distance,
            quake: [6., 0.35, 1.],
            horizontal_chance: 50,
        }
    }

    #[test]
    fn observer_respects_signed_attenuation_and_cutoff() {
        for (distance, expected) in [
            (600., [2054., 2054., 2042.]),
            (1500., [2018., 2018., 2078.]),
            (1500.1, [2048.; 3]),
        ] {
            let mut quake = Quake {
                eye: Some(Vec3::ZERO),
                ..Default::default()
            };
            let mut random = Random::default();
            quake.observe(&[scroll(distance)], random);
            for tick in 0..68 {
                quake.tick(&mut random, &mut || panic!("unexpected timer sample"));
                if let Some(y) = expected.get(tick) {
                    assert_eq!(quake.display().0, Vec2::new(2048., *y));
                }
                assert_eq!(quake.center, Vec2::splat(2048.));
                assert_eq!(quake.roll, 0.);
            }
            assert_eq!(random, Random::default());
            assert!(matches!(quake.task, Task::Off));
        }
    }

    #[test]
    fn display_only_quake_preserves_active_camera_rng() {
        let mut source = Quake {
            eye: Some(Vec3::ZERO),
            ..Default::default()
        };
        let mut both = Quake {
            eye: Some(Vec3::ZERO),
            ..Default::default()
        };
        let mut a = Random::default();
        let mut b = a;
        source.start(Vec3::ZERO, [3., 0.2, 2.], 72, &mut a, &mut || 77);
        both.start(Vec3::ZERO, [3., 0.2, 2.], 72, &mut b, &mut || 77);
        both.observe(&[scroll(0.)], b);
        let (mut draws, mut other) = (0, 0);
        for t in 0..68 {
            source.tick(&mut a, &mut || {
                draws += 1;
                draws
            });
            both.tick(&mut b, &mut || {
                other += 1;
                other
            });
            assert_eq!(
                (a, draws, source.center, source.roll),
                (b, other, both.center, both.roll)
            );
            if t == 0 {
                assert_eq!(source.center, Vec2::new(2051., 2048.));
                assert_eq!(both.display().0, Vec2::new(2048., 2054.));
                both.observe(&[scroll(1500.)], b);
            } else if t >= 4 {
                assert_eq!(both.display(), (Vec2::splat(2048.), 0.));
            }
        }
        assert!(draws > 0);
        assert_eq!(source.display(), both.display());
    }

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
        assert!(matches!(quake.task, Task::Off));
        quake.start(Vec3::Z * 1500., [6., 0.35, 1.], 50, &mut rng, &mut timer);
        for y in [2018., 2018., 2078., 2048.] {
            quake.tick(&mut rng, &mut timer);
            assert_eq!(quake.center, Vec2::new(2048., y));
        }
        assert_eq!(count, 2);
        assert!(matches!(quake.task, Task::Off));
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
