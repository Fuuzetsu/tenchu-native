//! Search and pursuit shared by alerted guards and combat decisions.
use super::{Enemy, Roster, State, chase::horizontal};
use crate::{Stage, math::wrap, mission::Mission, player::Resources};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3};
use tenchu_assets::kurenai::character::Definition;

mod boundary;
mod walls;

#[derive(Clone, Copy)]
pub(super) struct Pursuit {
    pub range: f32,
    pub restricted: bool,
}

impl Pursuit {
    pub const TARGET: Self = Self {
        range: 2500.,
        restricted: true,
    };
}

impl State {
    fn start_probe(&mut self, buttons: u32, frames: i32) {
        self.movement_buttons = buttons;
        self.patrol.probe = frames;
    }

    pub(super) fn take_probe(&mut self) -> bool {
        let frames = self.patrol.probe;
        self.patrol.probe = frames.wrapping_sub(1);
        frames > 0
    }

    fn blocked_for(&mut self, limit: i16) -> bool {
        let frames = self.patrol.blocked;
        self.patrol.blocked = frames.wrapping_add(1);
        frames > limit
    }

    fn search_turn(&mut self, buttons: u32, frames: i32) {
        self.movement_buttons = buttons;
        self.chase_wait = frames;
        self.behavior_time = 151;
        self.patrol.counter = 1;
        if frames == 60 {
            self.patrol.blocked = 0;
        }
    }
}

impl Enemy {
    pub(super) fn pursue(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        limits: Pursuit,
        timer: &mut impl FnMut() -> u16,
    ) {
        if self.unit.actor.flags & 0x10000 != 0 {
            return;
        }
        let def = data.character(&self.unit.actor);
        let s = &mut self.state;
        let phase = s.behavior_time;
        match phase {
            0 => {
                let duration = &mut self.unit.actor.item_evasion_cooldown;
                if *duration <= 0 {
                    *duration = m.random.integer(120, timer()) + 480;
                }
                s.patrol.wall_attempts = 0;
                s.chase_wait = 0;
                s.patrol.probe = 0;
                s.patrol.blocked = 0;
                s.behavior_time = 1;
            }
            1 => self.search_steps(stage, m, timer),
            2 => s.behavior_time = 1,
            40 | 41 => {
                if phase == 40 {
                    s.start_probe(0, 0);
                    s.behavior_time = 41;
                }
                if self.unit.actor.target_distance > 100. + def.ranges[2] {
                    s.behavior_time = 50;
                } else if s.patrol.probe > 0 {
                    s.buttons = s.movement_buttons;
                    s.patrol.probe -= 1;
                } else {
                    match m.random.integer(3, timer()) {
                        1 if def.motions[2].is_some() => s.start_probe(0x8000000, 1),
                        1 | 2 => self.circle(roster, stage, m, timer),
                        _ => s.start_probe(0, m.random.integer(60, timer()) + 120),
                    }
                }
            }
            50 | 51 => {
                if phase == 50 {
                    s.patrol.wall_attempts = 0;
                    s.patrol.probe = 0;
                    s.behavior_time = 51;
                }
                self.face_goal(def.turn);
                if !limits.restricted || !self.past_anchor(false) {
                    self.approach_target(def, stage, m, limits.range, timer);
                }
            }
            70 => {
                s.patrol.probe = 6;
                s.patrol.blocked = 0;
                s.behavior_time = 71;
            }
            71 => {
                if !limits.restricted || !self.past_anchor(true) {
                    self.pursue_wall(stage, m, def.turn, timer);
                }
            }
            75..=77 => self.turn_clear(def.turn),
            80 | 81 => self.back_away(stage, m),
            82 => self.below_target(roster, def, stage, m, timer),
            90..=93 => self.flank(stage, m, timer),
            110 | 111 => self.return_to_anchor(m, timer),
            120 | 121 => self.hold_area(def, limits.restricted, m, timer),
            72 | 100 | 150..=152 | 200 => {
                self.chase_goal(stage, m, def.turn, limits.range, limits.restricted);
            }
            _ => (),
        }
    }

    fn circle(
        &mut self,
        roster: &Roster,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let buttons = match self.turn_move(roster, stage, 120., m, timer) {
            1 => 0x8002,
            2 => 0x2002,
            _ => 0,
        };
        self.state
            .start_probe(buttons, m.random.integer(60, timer()) + 120);
    }

    fn search_steps(&mut self, stage: &Stage, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let c = &self.unit.actor;
        let yaw = c.rotation.y;
        let s = &mut self.state;
        if !s.take_probe() {
            let near = c.target_distance < 1500.;
            let roll = m.random.integer(if near { 6 } else { 4 }, timer());
            match (near, roll) {
                (_, 0) => s.movement_buttons = 0,
                (true, 5) | (false, 3) => {
                    s.movement_buttons = 0x100000;
                    s.behavior_time = 152;
                    s.buttons = s.movement_buttons;
                    return;
                }
                (false, _) => {
                    s.search_turn(if roll == 1 { 0x2000 } else { 0x8000 }, 60);
                    s.buttons = s.movement_buttons;
                    return;
                }
                (true, _) => {
                    let heading = if roll >= 3 {
                        wrap(FRAC_PI_2 + yaw)
                    } else {
                        yaw
                    };
                    let distance = if roll & 1 != 0 { 120. } else { -120. };
                    if self.danger(stage, m, heading, distance) {
                        self.state.movement_buttons = 0;
                    } else if roll != 2 || self.state.retreat_delay < 1 {
                        self.state.movement_buttons =
                            [0, 0x1002, 0x4002, 0x3002, 0x9002][roll as usize];
                        if self.state.placement_flags & 2 == 0
                            && c.stage_position.y - c.ground_ahead(stage, heading, distance) < -100.
                        {
                            self.state.search_turn(0x2000, 30);
                            self.state.buttons = 0x2000;
                            return;
                        }
                    }
                }
            }
            self.state.patrol.probe = m.random.integer(90, timer()) + 60;
        }
        if self.state.movement_buttons == 0 {
            return;
        }
        if c.action_flags2 & 0x400 == 0 {
            self.state.patrol.blocked = 0;
        } else if c.faces_wall() && self.state.blocked_for(60) {
            if self.can_jump(stage, m, yaw) {
                self.state.buttons = 0x40;
            } else {
                self.state.search_turn(0x2000, 60);
            }
            return;
        }
        self.state.buttons = self.state.movement_buttons;
    }

    fn can_aim(&self, m: &Mission) -> bool {
        let c = &self.unit.actor;
        c.target
            .and_then(|id| m.combat.poses.get(&id))
            .is_some_and(|pose| {
                let d = c.stage_position - pose.bones[20].w_axis.truncate();
                wrap(crate::math::atan2(-d.y, horizontal(d).sqrt())).abs() < FRAC_PI_3
            })
    }

    fn taunt(def: &Definition, m: &mut Mission, timer: &mut impl FnMut() -> u16) -> Option<u32> {
        if def.motions[0x107].is_some() && m.random.integer(100, timer()) < 80 {
            Some(0x40000000)
        } else {
            def.motions[2].map(|_| 0x8000000)
        }
    }
}
