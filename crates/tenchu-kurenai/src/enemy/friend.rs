use super::{Enemy, chase::horizontal, navigation::forward};
use crate::{
    Stage, character::Character, collision::enemy_eyes, math::wrap, mission::Mission,
    player::Resources,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

impl Enemy {
    fn friend_turn(&mut self, angle: f32, left: bool) {
        let c = &mut self.unit.actor;
        self.state.escape_heading = wrap(if left {
            c.rotation.y - angle
        } else {
            angle + c.rotation.y
        });
        c.behavior_step = 50;
    }

    fn friend_approach(
        &mut self,
        stage: &Stage,
        player: &Character,
        turn: f32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let s = &mut self.state;
        let c = &mut self.unit.actor;
        if c.action_flags2 & 0x400 != 0 {
            c.item_evasion_cooldown = 60;
            if !c.faces_wall() {
                s.patrol.counter = s.patrol.counter.wrapping_add(1);
                if s.patrol.counter > 20 {
                    if let Some((wall, escape)) = c.wall_angles(player.stage_position) {
                        s.alert_range = wall;
                        s.escape_heading = escape;
                        c.behavior_step = 40;
                        s.patrol.wall_attempts = 0;
                    } else {
                        self.friend_turn(PI, m.random.draw(timer()) & 1 != 0);
                    }
                    return;
                }
            }
        } else {
            s.patrol.counter = 0;
        }
        s.goal = if c.item_evasion_cooldown < 0 {
            let offset = -100. * forward(wrap(FRAC_PI_2 + player.rotation.y));
            let left = player.stage_position + offset;
            let right = player.stage_position + offset * (-1.);
            if horizontal(left - c.position) < horizontal(right - c.position) {
                left
            } else {
                right
            }
        } else {
            c.item_evasion_cooldown -= 1;
            player.stage_position
        };
        if s.player_distance < 120. || c.flags & 0x1000000 != 0 {
            if player.action_flags & 1 == 0 {
                c.behavior_step = 10;
            } else {
                s.buttons = 0x1001;
            }
        } else {
            s.buttons = if s.player_distance < 300. {
                0x1001
            } else {
                0x1000
            };
            self.face_goal(turn);
            if self.danger(stage, m, self.unit.actor.rotation.y, 60.) {
                self.friend_turn(PI, m.random.draw(timer()) & 1 != 0);
            }
        }
    }

    fn friend_close(&mut self, stage: &Stage, player: &Character, turn: f32, m: &Mission) {
        let c = &self.unit.actor;
        let blocked = c.action_flags2 & 0x400 != 0 || self.danger(stage, m, c.rotation.y, 60.);
        let c = &mut self.unit.actor;
        if blocked {
            c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_add(1);
            if c.item_evasion_cooldown > 30 {
                c.behavior_step = 0;
                return;
            }
        } else {
            c.item_evasion_cooldown = 0;
        }
        let s = &mut self.state;
        if s.player_distance > 300. {
            c.behavior_step = 0;
        } else if s.player_distance < 120. || c.flags & 0x1000000 != 0 {
            if player.action_flags & 1 == 0 {
                c.behavior_step = 10;
            } else {
                s.buttons = 0x1004;
            }
        } else {
            s.goal = player.stage_position;
            self.face_goal(turn);
            self.state.buttons = 0x1004;
        }
    }

    fn friend_wall(
        &mut self,
        stage: &Stage,
        player: &Character,
        turn: f32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.unit.actor;
        if self.danger(stage, m, c.rotation.y, 60.) {
            self.friend_turn(PI, m.random.draw(timer()) & 1 != 0);
            return;
        }
        let c = &mut self.unit.actor;
        let s = &mut self.state;
        let p = &mut s.patrol;
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            let n = c.wall_normal;
            if n.x != 0. || n.z != 0. {
                if p.wall_attempts >= 2 && m.random.draw(timer()) & 1 != 0 {
                    let angle = wrap(wrap(crate::math::atan2(-n.x, -n.z)) - c.rotation.y);
                    self.friend_turn(FRAC_PI_2, angle < 0.);
                    return;
                }
                if n.dot(forward(s.escape_heading)) < -0.5 {
                    s.escape_heading = wrap(PI + s.escape_heading);
                    c.behavior_step = 42;
                    p.blocked = 60;
                    p.wall_attempts = p.wall_attempts.wrapping_add(1);
                    return;
                }
            }
            p.blocked = p.blocked.wrapping_add(1);
            if p.blocked > 120 {
                self.friend_turn(PI, m.random.draw(timer()) & 1 != 0);
                return;
            }
        } else {
            p.blocked = 0;
        }
        s.buttons = 0x1000;
        if s.take_probe() {
            let heading = s.escape_heading;
            self.turn_toward(heading, turn);
        } else {
            let origin = c.stage_position - Vec3::Y * 80.;
            let direction = -100. * forward(s.alert_range);
            if direction.dot(player.stage_position - c.stage_position) <= 0. {
                c.behavior_step = 0;
            } else if !enemy_eyes(stage, origin, direction, 0x840000, 0) {
                s.patrol.probe = 6;
                c.behavior_step = 41;
            } else {
                let heading = s.alert_range;
                self.turn_toward(heading, turn);
                self.unit.actor.behavior_step = 0;
            }
        }
    }

    pub(super) fn follow(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &Character,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.unit.actor;
        if c.flags & 0x8000 == 0 {
            self.state.buttons = 0x200;
            return;
        }
        let turn = data.character(c).turn;
        let s = &mut self.state;
        if c.behavior_state == 16 {
            if c.behavior_step == 0 {
                c.item_evasion_cooldown = 60;
                c.behavior_step = 1;
            }
            if c.behavior_step == 1 {
                c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_sub(1);
                if c.item_evasion_cooldown < 0 {
                    self.reset_behavior(15);
                }
            }
        } else {
            if matches!(c.behavior_step, 0 | 5 | 10) {
                if c.behavior_step == 0 {
                    s.patrol.counter = 0;
                }
                c.item_evasion_cooldown = 0;
                c.behavior_step += 1;
            }
            match c.behavior_step {
                1 => self.friend_approach(stage, player, turn, m, timer),
                6 => self.friend_close(stage, player, turn, m),
                11 => {
                    if s.player_distance > 180. {
                        c.behavior_step = 5;
                    } else {
                        if c.flags & 0x1000000 != 0 || m.master.precaution > 7 {
                            c.item_evasion_cooldown = 0;
                        }
                        c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_add(1);
                        if c.item_evasion_cooldown > 600 {
                            s.buttons = 0x2088;
                            c.behavior_step = 20;
                            return;
                        }
                    }
                }
                20 => {
                    if c.action != 0x41 {
                        c.behavior_step = 10;
                    } else if s.player_distance > 200.
                        || c.flags & 0x81000000 != 0
                        || m.master.precaution > 7
                    {
                        s.buttons = 0x1000000;
                    }
                    return;
                }
                40 => {
                    s.patrol.probe = 6;
                    s.patrol.blocked = 0;
                    c.behavior_step = 41;
                }
                41 => self.friend_wall(stage, player, turn, m, timer),
                42 => {
                    s.patrol.blocked = s.patrol.blocked.wrapping_sub(1);
                    if s.patrol.blocked < 0 {
                        c.behavior_step = 40;
                    }
                    let heading = s.escape_heading;
                    self.turn_toward(heading, 0.66 * turn);
                }
                50 => {
                    s.buttons = 0x1000;
                    if (s.escape_heading - c.rotation.y).abs() <= 0.034906585 {
                        s.patrol.blocked = 0;
                        c.behavior_step = 0;
                    } else {
                        let heading = s.escape_heading;
                        self.turn_toward(heading, turn);
                    }
                }
                _ => (),
            }
        }
        if self.unit.actor.flags & 0x80000000 != 0 {
            self.reset_behavior(17);
            self.state.behavior_time = 50;
        }
    }
}
