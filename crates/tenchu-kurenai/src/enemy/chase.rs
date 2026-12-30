use super::{Enemy, navigation::forward};
use crate::{Stage, collision::enemy_eyes, math::wrap, mission::Mission};
use glam::Vec3;
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Chase {
    Moving,
    Arrived,
    Abandoned,
}

pub(super) fn horizontal(d: Vec3) -> f32 {
    d.x * d.x + d.z * d.z
}

impl Enemy {
    pub(super) fn face_goal(&mut self, turn: f32) {
        let d = self.unit.actor.position - self.state.goal;
        self.turn_toward(wrap(crate::math::atan2(d.x, d.z)), turn);
    }

    pub(super) fn chase_goal(
        &mut self,
        stage: &Stage,
        m: &Mission,
        turn: f32,
        range: f32,
        restricted: bool,
    ) -> Chase {
        if self.unit.actor.flags & 0x10000 != 0 {
            return Chase::Moving;
        }
        let s = &mut self.state;
        let p = &mut s.patrol;
        match s.behavior_time {
            0..=2 => {
                if s.behavior_time == 0 {
                    p.wall_attempts = 0;
                }
                if s.behavior_time < 2 {
                    p.probe = 0;
                }
                s.behavior_time = 2;
                self.face_goal(turn);
                return self.approach(stage, m, range, restricted);
            }
            70 => {
                p.probe = 12;
                p.blocked = 0;
                p.wall_attempts = p.wall_attempts.wrapping_add(1);
                s.behavior_time = 71;
            }
            71 => return self.chase_wall(stage, m, turn, range),
            72 => {
                p.blocked = p.blocked.wrapping_sub(1);
                if p.blocked < 0 {
                    s.behavior_time = 70;
                }
                let heading = s.escape_heading;
                self.turn_toward(heading, 0.66 * turn);
            }
            100 => s.behavior_time = 50,
            150 | 151 => {
                let wait = s.chase_wait;
                s.chase_wait = wait.wrapping_sub(1);
                if s.behavior_time == 150 {
                    if wait < 0 {
                        s.behavior_time = p.counter;
                    }
                } else if wait >= 0 {
                    s.buttons = s.movement_buttons;
                } else {
                    s.chase_wait = 60;
                    s.behavior_time = 150;
                }
            }
            152 if self.unit.actor.action_flags2 & 4 != 0 => s.behavior_time = 1,
            200 => s.behavior_time = 1,
            _ => (),
        }
        Chase::Moving
    }

    fn approach(&mut self, stage: &Stage, m: &Mission, range: f32, restricted: bool) -> Chase {
        let c = &self.unit.actor;
        let flags = self.state.placement_flags;
        let kind = (flags >> 4) & 7;
        if restricted
            && (kind == 0
                || (flags & 8 != 0
                    && horizontal(c.position - self.state.anchor)
                        > self.state.patrol_range_squared))
        {
            return Chase::Abandoned;
        }
        let distance = horizontal(self.state.goal - c.position);
        if distance <= range {
            return Chase::Arrived;
        }
        if restricted && kind == 2 && m.difficulty > 1 {
            self.state.buttons = 4;
        }
        let yaw = c.rotation.y;
        if self.danger(stage, m, yaw, 30.) {
            return Chase::Abandoned;
        }
        let height = self.state.goal.y - c.stage_position.y;
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            if c.faces_wall() {
                if self.can_jump(stage, m, yaw) {
                    self.state.buttons |= 0x1040;
                    return Chase::Moving;
                }
                if height.abs() > 220. && distance <= 40000. {
                    self.state.buttons = 0;
                    return Chase::Abandoned;
                }
                if let Some((wall, side)) = c.wall_angles_from(c.position, self.state.goal) {
                    self.state.alert_range = wall;
                    self.state.escape_heading = side;
                    self.state.behavior_time = 70;
                    self.state.buttons |= 0x1000;
                }
                return Chase::Moving;
            }
            let p = &mut self.state.patrol;
            p.probe = p.probe.wrapping_add(1);
            if p.probe > 80
                && let Some((wall, side)) = c.wall_angles_from(c.position, self.state.goal)
            {
                self.state.alert_range = wall;
                self.state.escape_heading = side;
                self.state.behavior_time = 70;
            }
        } else {
            self.state.patrol.probe = 0;
            if flags & 2 == 0 {
                if c.drop_ahead(stage, yaw, 20., 100.) {
                    return Chase::Abandoned;
                }
            } else if height <= 220. && c.drop_ahead(stage, yaw, 20., 340.) {
                self.state.buttons |= 0x40;
            }
        }
        self.state.buttons |= 0x1000;
        Chase::Moving
    }

    fn chase_wall(&mut self, stage: &Stage, m: &Mission, turn: f32, range: f32) -> Chase {
        let c = &self.unit.actor;
        if horizontal(self.state.goal - c.position) <= range {
            return Chase::Arrived;
        }
        if self.state.patrol.wall_attempts > 5 || self.danger(stage, m, c.rotation.y, 30.) {
            return Chase::Abandoned;
        }
        let s = &mut self.state;
        let p = &mut s.patrol;
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            if c.wall_normal.dot(forward(s.escape_heading)) < -0.5 {
                s.escape_heading = wrap(PI + s.escape_heading);
                s.behavior_time = 72;
                p.blocked = 60;
                return Chase::Moving;
            }
            p.blocked = p.blocked.wrapping_add(1);
            if p.blocked > 120 {
                p.blocked = 0;
                s.behavior_time = 1;
                return Chase::Moving;
            }
        } else {
            p.blocked = 0;
        }
        let probe = p.probe;
        p.probe = probe.wrapping_sub(1);
        if probe > 0 {
            let side = s.escape_heading;
            self.turn_toward(side, turn);
        } else {
            let origin = c.stage_position - Vec3::Y * 80.;
            let wall = s.alert_range;
            if !enemy_eyes(stage, origin, -100. * forward(wall), 0x840000, 0) {
                p.probe = 6;
            } else {
                s.behavior_time = 1;
                self.turn_toward(wall, turn);
            }
        }
        self.state.buttons |= 0x1000;
        Chase::Moving
    }
}
