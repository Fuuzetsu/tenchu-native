use super::{Animal, Frame, HitEvent};
use crate::math::normalized;
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::kurenai::animal::Command;

const WALK: i16 = 10;
const JUMP: i16 = 20;
const DIRECT: i16 = 30;
const DELAY: i16 = 50;
const WAIT_PLAYER: i16 = 100;
const ADVANCE: i16 = 200;

pub(super) fn alerts_cat(distance_squared: f32, action_flags: u64) -> bool {
    distance_squared
        < if action_flags & 0x40002 != 0 {
            6400.
        } else {
            40000.
        }
}

impl Animal {
    fn jump(&mut self, f: &mut Frame<'_>) -> bool {
        match self.jump_step {
            0 | 1 => {
                if self.jump_step == 0 {
                    self.set_motion(0, true);
                    self.jump_step = 1;
                }
                if self.look(self.target, 0.02, PI / 60.) {
                    self.set_motion(1, true);
                    self.forward(2.);
                    self.velocity.y = -3.;
                    self.jump_step = 2;
                }
            }
            2 => {
                self.position += self.velocity;
                self.velocity.y += 0.25;
                if self.velocity.y > 0. {
                    let floor = self.height(f.stage, 0.);
                    if self.position.y > floor - 4. {
                        self.position.y = floor - 4.;
                        self.set_motion(2, true);
                        self.wait_frames = f.random(4) + 4;
                        self.jump_step = 3;
                        return self.near(40.);
                    }
                }
            }
            3 => {
                if self.wait_frames <= 0 {
                    self.jump_step = 0;
                }
                self.wait_frames -= 1;
            }
            _ => {}
        }
        false
    }

    fn next(&mut self, f: &mut Frame<'_>) {
        let command = f.placement.sequence[self.command];
        self.command += 1;
        match command {
            // The command changes the actor, not the movement scratch vector
            // that animalAnimate later writes back into the actor.
            Command::Position(position) => {
                f.object_position = position.into();
                self.sequence_step = ADVANCE;
                self.set_motion(0, false);
            }
            Command::Angles(degrees) => {
                self.model.angles = Vec3::from(degrees) * (PI / 180.);
                self.sequence_step = ADVANCE;
                self.set_motion(0, false);
            }
            Command::Wait(frames) => {
                self.sequence_step = DELAY;
                self.wait_frames = frames;
                self.set_motion(0, false);
            }
            Command::Move(x, z) => {
                self.target.x = x;
                self.target.z = z;
                if f.placement.group == 6 {
                    self.sequence_step = JUMP;
                } else {
                    self.sequence_step = WALK;
                    self.set_motion(2, false);
                }
            }
            Command::Direct(target) => {
                self.set_motion(2, false);
                self.target = target.into();
                self.sequence_step = DIRECT;
            }
            Command::WaitPlayer => {
                self.set_motion(0, false);
                self.sequence_step = WAIT_PLAYER;
            }
            Command::Loop(index) => {
                self.command = index;
                self.sequence_step = ADVANCE;
            }
        }
    }

    fn play(&mut self, f: &mut Frame<'_>, speed: f32) {
        let advance = match self.sequence_step {
            WALK => {
                self.look(self.target, 0.3, PI / 90.);
                if self.near(30.) {
                    true
                } else {
                    self.forward(speed);
                    false
                }
            }
            JUMP => self.jump(f),
            DIRECT => {
                if self.near(speed) {
                    self.position = self.target;
                    true
                } else {
                    self.velocity = normalized(self.target - self.position) * speed;
                    self.position += self.velocity;
                    false
                }
            }
            DELAY => {
                self.wait_frames -= 1;
                self.wait_frames <= 0
            }
            WAIT_PLAYER => self.position.distance(f.player.position) <= 200.,
            ADVANCE => true,
            _ => false,
        };
        if advance {
            self.next(f);
        }
    }

    pub(super) fn cat(&mut self, f: &mut Frame<'_>) {
        let distance = self.position.distance_squared(f.player.position);
        if self.step == 0 {
            self.last_motion = 3;
            self.finished = false;
            self.next(f);
            self.step = 10;
        }
        match self.step {
            10 | 11 => {
                if self.step == 10 {
                    self.set_motion(0, false);
                    self.step = 11;
                }
                if alerts_cat(distance, f.player.action_flags) {
                    self.step = 20;
                    f.sound(0xc03);
                    f.mission.hit_events.push(HitEvent::Noise {
                        position: self.position,
                        range_squared: 1_000_000.,
                        kind: 1,
                        difficulty: 7,
                    });
                    self.timer = 60;
                }
            }
            20 | 21 => {
                if self.step == 20 {
                    self.set_motion(3, false);
                    self.step = 21;
                }
                if self.timer > 0 {
                    self.look(f.player.position, 0.07, 4.);
                } else {
                    self.step = 30;
                }
                self.timer -= 1;
            }
            30 => {
                self.motion = 2;
                self.timer = f.random(120) + 1200;
                f.sound(0xc04);
                self.step = 31;
            }
            31 => {
                self.play(f, 7.);
                if self.timer > 0 {
                    self.timer -= 1;
                } else if distance >= 40000. {
                    self.step = 10;
                }
            }
            _ => {}
        }
    }

    pub(super) fn mouse(&mut self, f: &mut Frame<'_>) {
        if self.step == 0 {
            self.next(f);
            self.step = 1;
        }
        if self.step == 1 {
            self.timer = f.random(180) + 90;
            self.step = 2;
        }
        if self.step == 2 {
            self.timer -= 1;
            if self.timer < 0 {
                self.step = 3;
                self.set_motion(0, true);
                return;
            }
            self.play(f, 3.);
        }
        if self.model.flags & 4 != 0 {
            self.step = 1;
            self.set_motion(1, false);
        }
    }
}
