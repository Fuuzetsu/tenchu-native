//! Ambient actors run one path instruction at a time. Beginning a clip
//! advances it immediately, even if another clip starts on the same tick.
mod bridge;
mod route;

use crate::{math::wrap, random::Random};
use glam::Vec3;
use route::Motion;
use std::collections::HashMap;
use tenchu_assets::darkness::animals::{Kind, Spawn};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Animals {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, Animal>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Animal {
    spawn: Spawn,
    loading: bool,
    location: Vec3,
    rotation: Vec3,
    target: Vec3,
    velocity: Vec3,
    next: usize,
    motion: Motion,
    phase: u8,
    hop: u8,
    timer: i16,
    wait: i16,
    player: usize,
}

#[derive(Default, Clone, Copy)]
struct Clip {
    index: i32,
    hold: bool,
    rotation: Vec3,
}

#[derive(Default)]
struct Actions {
    clips: [Clip; 2],
    count: usize,
    noise: Option<Vec3>,
}

struct Players {
    p: [Vec3; 2],
    state: [u32; 2],
    split: bool,
    story: Option<Focus>,
}

struct Focus {
    nearest: usize,
    tracked: Vec3,
}

impl Animal {
    fn new(spawn: Spawn) -> Self {
        Self {
            spawn,
            loading: false,
            location: Vec3::ZERO,
            rotation: Vec3::ZERO,
            target: Vec3::ZERO,
            velocity: Vec3::ZERO,
            next: 0,
            motion: Motion::Next,
            phase: 0,
            hop: 0,
            timer: 0,
            wait: 0,
            player: 0,
        }
    }

    fn play(&self, actions: &mut Actions, clip: usize, hold: bool) {
        actions.clips[actions.count] = Clip {
            index: self.spawn.clips[clip],
            hold,
            rotation: self.rotation,
        };
        actions.count += 1;
    }

    fn tick(
        &mut self,
        players: &Players,
        frame: u32,
        ended: bool,
        rng: &mut Random,
        mut floor: impl FnMut(Vec3, f32) -> f32,
    ) -> Option<Actions> {
        let mut actions = Actions::default();
        let kind = self.spawn.kind;
        if kind == Kind::Beetle {
            self.follow(&mut actions, players, rng, &mut floor);
            return Some(actions);
        }
        let a = self.location.distance(players.p[0]);
        let b = if players.split {
            self.location.distance(players.p[1])
        } else {
            a
        };
        let distance = a.min(b);
        let range = if kind == Kind::Cat { 1500. } else { 1000. };
        if distance > range {
            return None;
        }
        let clock = frame.wrapping_add(kind as u32);
        match kind {
            Kind::Cat => {
                if self.phase == 0 {
                    self.play(&mut actions, 0, false);
                    self.phase = 1;
                }
                if self.phase == 1 {
                    // Equal distances select player two's stance, but player one
                    // is the turn target if the cat is startled.
                    let nearest = usize::from(players.split && a >= b);
                    let threshold = if players.state[nearest] & 0x20000002 != 0 {
                        80.
                    } else {
                        200.
                    };
                    if distance < threshold {
                        self.play(&mut actions, 2, false);
                        actions.noise = Some(self.location);
                        self.timer = 120;
                        self.phase = 2;
                        self.player = players
                            .story
                            .as_ref()
                            .map_or(usize::from(a > b), |f| f.nearest);
                    }
                } else {
                    if self.phase == 2 {
                        if self.timer > 0 {
                            self.timer -= 1;
                            let target = players
                                .story
                                .as_ref()
                                .map_or_else(|| players.p[self.player], |f| f.tracked);
                            self.turn(target, 0.07);
                        } else {
                            self.timer = rng.below(120) as i16 + 1800;
                            self.play(&mut actions, 1, false);
                            self.phase = 3;
                        }
                    }
                    if self.phase == 3 {
                        self.follow(&mut actions, players, rng, &mut floor);
                        if self.timer > 0 {
                            self.timer -= 1;
                        } else if self.location.distance(players.p[0]) >= 200. {
                            self.phase = 0;
                        }
                    }
                }
                if clock & 15 == 0 || self.phase == 3 {
                    self.location.y = floor(self.location, 80.);
                }
            }
            Kind::Rodent => {
                if self.phase == 0 {
                    self.timer = rng.below(120) as i16 + 120;
                    self.phase = 1;
                }
                if self.phase == 1 {
                    self.timer -= 1;
                    if self.timer >= 0 {
                        self.follow(&mut actions, players, rng, &mut floor);
                    } else {
                        self.phase = 2;
                        self.play(&mut actions, 0, true);
                    }
                }
                if ended && actions.count == 0 {
                    self.phase = 0;
                    self.play(&mut actions, 1, false);
                }
                if clock & 31 == 0 {
                    let y = floor(self.location, 5.);
                    if (self.location.y - y).abs() < 70. {
                        self.location.y = y;
                    }
                }
            }
            Kind::Frog => self.follow(&mut actions, players, rng, &mut floor),
            Kind::Beetle => unreachable!(),
        }
        Some(actions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::darkness::animals::Command;

    fn cat() -> Animal {
        Animal::new(Spawn {
            model: 0,
            kind: Kind::Cat,
            clips: vec![3, 4, 5],
            route: vec![Command::Repeat(0)],
        })
    }

    #[test]
    fn tied_players_use_second_stance_and_first_turn_target() {
        let mut animal = cat();
        let mut rng = Random(123);
        let mut players = Players {
            p: [Vec3::X * 80., Vec3::NEG_X * 80.],
            state: [0, 2],
            split: true,
            story: None,
        };
        let tick = |animal: &mut Animal, players: &Players, rng: &mut Random| {
            animal
                .tick(players, 1, false, rng, |_, _| unreachable!())
                .unwrap()
        };
        assert!(tick(&mut animal, &players, &mut rng).noise.is_none());
        players.p = [Vec3::X * 79., Vec3::NEG_X * 79.];
        let response = tick(&mut animal, &players, &mut rng);
        assert_eq!(response.noise, Some(Vec3::ZERO));
        assert_eq!(response.clips[0].index, 5);
        tick(&mut animal, &players, &mut rng);
        assert!(animal.rotation.y < 0.);
    }

    #[test]
    fn split_approach_ignores_second_player_and_excludes_the_boundary() {
        let mut animal = cat();
        animal.motion = Motion::Await;
        let mut players = Players {
            p: [Vec3::Z * 200., Vec3::ZERO],
            state: [0; 2],
            split: true,
            story: None,
        };
        let mut rng = Random(0);
        let mut actions = Actions::default();
        animal.follow(&mut actions, &players, &mut rng, &mut |_, _| unreachable!());
        assert!(matches!(animal.motion, Motion::Await));
        players.split = false;
        animal.follow(&mut actions, &players, &mut rng, &mut |_, _| unreachable!());
        assert!(matches!(animal.motion, Motion::Next));
    }
}
