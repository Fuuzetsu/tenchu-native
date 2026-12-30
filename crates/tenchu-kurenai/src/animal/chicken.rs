use super::{Animal, Frame};
use glam::Vec3;
use std::f32::consts::PI;

const IDLE: i16 = 10;
const WALK: i16 = 20;
const REST: i16 = 30;
const WAKE: i16 = 32;
const FLEE: i16 = 50;

impl Animal {
    fn escape(&mut self, f: &Frame<'_>) {
        let mut farthest = 0.;
        for point in f.placement.escape.map(Vec3::from) {
            let distance = f.player.position.distance_squared(point);
            if distance > farthest {
                farthest = distance;
                self.target = point;
            }
        }
    }

    fn cluck(&mut self, f: &mut Frame<'_>, scale: i16) {
        self.sound_timer -= 1;
        if self.sound_timer <= 0 {
            f.sound(0xd70);
            self.sound_timer = (f.random(5) + 3) * scale;
        }
    }

    pub(super) fn chicken(&mut self, f: &mut Frame<'_>, angles: &mut Vec3) {
        if self.step == 0 {
            self.last_motion = 0;
            self.finished = false;
            self.step = IDLE;
            self.escape(f);
        }
        match self.step {
            IDLE | 11 => {
                if self.step == IDLE {
                    self.set_motion(if f.random(100) & 1 != 0 { 0 } else { 3 }, false);
                    self.timer = f.random(180) + 45;
                    self.step = 11;
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.step = (f.random(2) + 1) * 10;
                }
            }
            WALK | 21 => {
                if self.step == WALK {
                    self.set_motion(1, false);
                    self.timer = f.random(240) + 60;
                    self.sound_timer = (f.random(5) + 3) * 48;
                    self.step = 21;
                }
                self.cluck(f, 48);
                self.timer -= 1;
                if self.timer <= 0 {
                    self.step = (f.random(3) + 1) * 10;
                }
                if !self.near(150.) {
                    self.step += 1;
                }
                // The source re-rolls on every tick except multiples of 16.
                if self.timer & 15 != 0 {
                    self.turn_step =
                        PI / 180. * (5. * f.mission.random.fraction((f.timer)()) - 2.5);
                }
                angles.y += self.turn_step;
                self.forward(1.5);
            }
            22 => {
                self.cluck(f, 20);
                if self.near(20.) {
                    self.step = IDLE;
                }
                self.look(self.target, 0.05, 5.);
                self.forward(1.);
                angles.y = self.model.angles.y;
            }
            REST => {
                self.set_motion(4, true);
                self.step = 31;
            }
            31 if self.finished => {
                self.motion = 5;
                self.model.flags &= 1;
                self.timer = f.random(240) + 60;
                self.step = WAKE;
            }
            WAKE => {
                self.timer -= 1;
                if self.timer <= 0 {
                    self.set_motion(6, true);
                    self.step = 33;
                }
            }
            33 if self.finished => {
                self.motion = 5;
                self.model.flags &= 1;
                self.step = (f.random(2) + 1) * 10;
            }
            FLEE | 51 => {
                if self.step == FLEE {
                    self.set_motion(2, false);
                    self.escape(f);
                    self.timer = f.random(190) + 300;
                    self.sound_timer = 0;
                    self.step = 51;
                }
                if self.model.index == 1 {
                    f.sound(0xd72);
                    self.sound_timer += 1;
                    if self.sound_timer & 3 == 0 {
                        f.sound(0xd71);
                    }
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.step = (f.random(2) + 1) * 10;
                } else {
                    if self.timer & 7 == 0 {
                        self.escape(f);
                    }
                    if self.look(self.target, 0.05, 5.) && self.timer < 30 {
                        self.step = (f.random(2) + 1) * 10;
                    }
                    self.forward(4.5);
                }
                angles.y = self.model.angles.y;
            }
            _ => {}
        }

        let distance = self.position.distance_squared(f.player.position);
        if (IDLE..29).contains(&self.step) && distance < 62500. {
            self.step = FLEE;
        } else if (REST..WAKE).contains(&self.step) && distance < 10000. {
            self.timer = 0;
            self.step = WAKE;
        }
    }
}
