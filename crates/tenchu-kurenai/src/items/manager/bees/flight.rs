use super::{Bee, Random, Vec3};
use crate::math::{sin_cos, wrap};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TURN: f32 = 0.10471976;
const LOOP: f32 = 0.13962634;
const EIGHT: f32 = PI / 16.;

impl Bee {
    fn pursue(&mut self, target: Vec3, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        if self.flight_step == 0 {
            self.phase = 0.;
            self.vertical_phase = 0.;
            self.height = 8. + 30. * random.fraction(timer());
            self.flight_step = 1;
        }
        if self.flight_step == 1 {
            self.frames = TAU / TURN;
            self.width = 10. + 50. * random.fraction(timer());
            self.vertical_step = 0.12217305;
            if random.integer(100, timer()) < 50 {
                self.vertical_step = -self.vertical_step;
            }
            self.flight_step = 2;
        }
        let delta = target - self.center;
        let angle =
            wrap(wrap(crate::math::atan2(delta.x, delta.z)) - self.yaw - PI).clamp(-TURN, TURN);
        self.yaw = wrap(self.yaw + angle);
        let (s, c) = sin_cos(self.yaw);
        self.center.x -= 7. * s;
        self.center.z -= 7. * c;
        self.center.y += delta.y.clamp(-3.5, 3.5);
        let (s, c) = sin_cos(wrap(FRAC_PI_2 + self.yaw));
        let offset = self.width * sin_cos(self.phase).0;
        self.phase = wrap(if self.index < 3 {
            self.phase + TURN
        } else {
            self.phase - TURN
        });
        let wave = Vec3::new(
            offset * s,
            self.height * sin_cos(self.vertical_phase).0,
            offset * c,
        );
        self.vertical_phase = wrap(self.vertical_phase + self.vertical_step);
        self.position = self.center + wave;
    }

    fn circle(&mut self, origin: Vec3, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        if self.flight_step == 0 {
            self.turn = if random.integer(100, timer()) < 50 {
                LOOP
            } else {
                -LOOP
            };
            self.speed = 7. + 4. * random.fraction(timer());
            self.climb = 2. * random.fraction(timer());
            if self.position.y > origin.y {
                self.climb = -self.climb;
            }
            self.frames = (TAU / LOOP) * (2. * random.fraction(timer()));
            self.flight_step = 2;
        }
        self.yaw = wrap(self.yaw + self.turn);
        let (s, c) = sin_cos(self.yaw);
        self.position.x -= self.speed * s;
        self.position.z -= self.speed * c;
        self.position.y += self.climb;
        self.center = self.position;
    }

    fn figure_eight(&mut self, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        if self.flight_step == 0 {
            self.phase = if random.integer(100, timer()) < 50 {
                -EIGHT
            } else {
                EIGHT
            };
            self.side = 0.5 * EIGHT;
            self.frames = 2. * TAU / self.side;
            self.width = 30. + 30. * random.fraction(timer());
            self.height = 30. + 50. * random.fraction(timer());
            self.flight_step = 2;
        }
        let offset = self.width * sin_cos(self.phase).0;
        self.phase = wrap(self.phase + EIGHT);
        let (s, c) = sin_cos(self.yaw);
        let mut wave = Vec3::new(offset * s, 0.5 * offset, offset * c);
        let offset = self.height * sin_cos(self.side).0;
        self.side = wrap(self.side + 0.5 * EIGHT);
        let (s, c) = sin_cos(wrap(FRAC_PI_2 + self.yaw));
        wave.x += offset * s;
        wave.z += offset * c;
        let next = self.center + wave;
        let delta = self.position - next;
        self.yaw = wrap(crate::math::atan2(delta.x, delta.z));
        self.position = next;
    }

    pub(super) fn fly(
        &mut self,
        target: Vec3,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        if self.sleeping {
            if !self.visible {
                self.visible = true;
                return;
            }
            if self.flight_step == 0 {
                self.pattern = random.integer(4, timer());
            }
        }
        match self.pattern {
            1 => self.circle(target, random, timer),
            2 => self.figure_eight(random, timer),
            _ => self.pursue(target, random, timer),
        }
        self.frames -= 1.;
        if self.frames < 0. {
            self.flight_step = u8::from(!self.sleeping);
        }
    }
}
