use super::{Actions, Animal, Kind, Players, Random, Vec3, wrap};
use crate::terrain::normalize;
use std::f32::consts::{PI, TAU};
use tenchu_assets::darkness::animals::Command;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Motion {
    Next,
    Ground,
    Line,
    Hop,
    Rest,
    Await,
}

impl Animal {
    pub(super) fn read_step(&mut self, actions: &mut Actions) {
        let step = self.spawn.route[self.next];
        self.next += 1;
        self.motion = match step {
            Command::Place(p) => {
                self.location = Vec3::from_array(p.map(|v| v as f32));
                self.play(actions, 0, false);
                Motion::Next
            }
            Command::Rotate(p) => {
                self.rotation = Vec3::from_array(p.map(|v| v as f32 * 0.017453292));
                self.play(actions, 0, false);
                Motion::Next
            }
            Command::Walk(x, z) => {
                self.target.x = x as f32;
                self.target.z = z as f32;
                if self.spawn.kind == Kind::Frog {
                    Motion::Hop
                } else {
                    self.play(actions, 1, false);
                    Motion::Ground
                }
            }
            Command::Move(p) => {
                self.play(actions, 1, false);
                self.target = Vec3::from_array(p.map(|v| v as f32));
                Motion::Line
            }
            Command::Pause(t) => {
                self.wait = t;
                self.play(actions, 0, false);
                Motion::Rest
            }
            Command::AwaitPlayer => {
                self.play(actions, 0, false);
                Motion::Await
            }
            Command::Repeat(index) => {
                self.next = index;
                Motion::Next
            }
        };
    }

    pub(super) fn turn(&mut self, target: Vec3, rate: f32) -> f32 {
        let d = self.location - target;
        let mut angle = wrap(d.x.atan2(d.z)) - self.rotation.y;
        if angle > PI {
            angle -= TAU;
        } else if angle < -PI {
            angle += TAU;
        }
        self.rotation.y += angle * rate;
        angle.abs()
    }

    fn in_range(&self, radius: f32) -> bool {
        let delta = self.target - self.location;
        delta.x * delta.x + delta.z * delta.z < radius * radius
    }

    fn forward(&mut self, speed: f32) {
        self.velocity = Vec3::new(
            -self.rotation.y.sin() * speed,
            0.,
            -self.rotation.y.cos() * speed,
        );
        self.location += self.velocity;
    }

    fn hop(
        &mut self,
        actions: &mut Actions,
        rng: &mut Random,
        floor: &mut impl FnMut(Vec3, f32) -> f32,
    ) -> bool {
        if self.hop == 0 {
            self.play(actions, 0, true);
            self.hop = 1;
        }
        match self.hop {
            1 => {
                if self.turn(self.target, 0.02) < 0.05235988 {
                    self.play(actions, 1, true);
                    self.forward(2.);
                    self.velocity.y = -3.;
                    self.hop = 2;
                }
            }
            2 => {
                self.location += self.velocity;
                self.velocity.y += 0.25;
                if self.velocity.y > 0. {
                    let y = floor(self.location, 0.) - 4.;
                    if self.location.y > y {
                        self.location.y = y;
                        self.play(actions, 2, true);
                        let arrived = self.in_range(40.);
                        self.wait = rng.below(4) as i16 + 4;
                        self.hop = 3;
                        return arrived;
                    }
                }
            }
            _ => {
                self.wait -= 1;
                if self.wait < 0 {
                    self.hop = 0;
                }
            }
        }
        false
    }

    pub(super) fn follow(
        &mut self,
        actions: &mut Actions,
        players: &Players,
        rng: &mut Random,
        floor: &mut impl FnMut(Vec3, f32) -> f32,
    ) {
        let speed = match self.spawn.kind {
            Kind::Cat => 7.,
            Kind::Rodent => 6.,
            Kind::Frog => 1.,
            Kind::Beetle => 0.025,
        };
        match self.motion {
            Motion::Ground => {
                self.turn(self.target, 0.09);
                if !self.in_range(30.) {
                    self.forward(speed);
                    return;
                }
            }
            Motion::Line => {
                if !self.in_range(speed) {
                    self.velocity = normalize(self.target - self.location) * speed;
                    self.location += self.velocity;
                    return;
                }
                self.location = self.target;
            }
            Motion::Rest => {
                self.wait -= 1;
                if self.wait > 0 {
                    return;
                }
            }
            Motion::Await => {
                // Split screen tests the first player twice, with a strict bound.
                let distance = self.location.distance(players.p[0]);
                if distance > 200. || players.split && distance == 200. {
                    return;
                }
            }
            Motion::Hop => {
                if !self.hop(actions, rng, floor) {
                    return;
                }
            }
            Motion::Next => (),
        }
        self.read_step(actions);
    }
}
