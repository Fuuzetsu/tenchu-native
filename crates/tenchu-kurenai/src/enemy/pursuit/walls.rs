use super::{Definition, Enemy, FRAC_PI_2, Mission, Stage, wrap};
use crate::{collision::enemy_eyes, enemy::navigation::forward, math::normalized};
use glam::Vec3;
use std::f32::consts::PI;

impl Enemy {
    fn meet_wall(&mut self, reset: bool) {
        let s = &mut self.state;
        if let Some((heading, escape)) = self.unit.actor.wall_angles(s.goal) {
            s.alert_range = heading;
            s.escape_heading = escape;
            s.behavior_time = 70;
            if reset {
                s.patrol.wall_attempts = 0;
            }
        } else {
            s.behavior_time = 90;
        }
    }

    fn blocked_path(&mut self, stage: &Stage, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let c = &self.unit.actor;
        let y = self.state.goal.y - c.stage_position.y;
        if !c.faces_wall() {
            if y < -220. {
                self.state.behavior_time = 80;
            } else {
                self.meet_wall(false);
            }
        } else if self.can_jump(stage, m, c.rotation.y) {
            if y < -220. {
                if m.random.integer(100, timer()) < 30 {
                    self.state.behavior_time = 80;
                } else {
                    self.state.buttons = 0x1040;
                }
            } else if y > 220. || m.random.integer(100, timer()) >= 10 {
                self.state.buttons = 0x1040;
            } else if m.random.integer(100, timer()) < 30 {
                self.state.behavior_time = 90;
            } else {
                self.meet_wall(true);
            }
        } else if y < -220. {
            self.state.behavior_time = if m.random.integer(100, timer()) < 30 {
                90
            } else {
                80
            };
        } else if m.random.integer(100, timer()) < 20 {
            self.state.behavior_time = 90;
        } else {
            self.meet_wall(true);
        }
    }

    pub(super) fn approach_target(
        &mut self,
        def: &Definition,
        stage: &Stage,
        m: &mut Mission,
        range: f32,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.unit.actor;
        let yaw = c.rotation.y;
        if self.danger(stage, m, yaw, 120.) {
            if c.flags & 0x80000000 == 0 {
                self.state.behavior_time = 90;
            } else {
                match m.random.integer(10, timer()) {
                    1 => {
                        if self.can_aim(m) && self.choose_item(false) {
                            self.state.buttons = 0x10;
                        }
                    }
                    2 | 4 => {
                        if c.target_distance > 300.
                            && c.life < 0.3 * c.maximum_life
                            && self.choose_item(true)
                        {
                            self.state.buttons = 0x10;
                        }
                    }
                    3 => self.state.buttons = Self::taunt(def, m, timer).unwrap_or(0),
                    _ => self.state.behavior_time = 90,
                }
            }
            return;
        }
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            self.blocked_path(stage, m, timer);
            return;
        }
        let s = &mut self.state;
        s.patrol.probe = 0;
        let y = s.goal.y - c.stage_position.y;
        let deep = s.placement_flags & 2 != 0;
        if (!deep || y <= 220.) && c.drop_ahead(stage, yaw, 20., if deep { 340. } else { 100. }) {
            if m.random.draw(timer()) & 3 != 0 {
                s.chase_wait = 60;
                s.behavior_time = 150;
                s.patrol.counter = 51;
            } else if deep {
                s.behavior_time = 90;
            } else {
                self.meet_wall(false);
            }
        } else if super::horizontal(s.goal - c.position) > range {
            s.buttons = 0x1000;
        } else {
            s.behavior_time = if y < -220. { 80 } else { 0 };
        }
    }

    fn reverse_course(&mut self, angle: f32, left: bool) {
        let yaw = self.unit.actor.rotation.y;
        self.state.escape_heading = wrap(if left { yaw - angle } else { angle + yaw });
        self.state.behavior_time = 75;
    }

    fn wall_corner(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let c = &self.unit.actor;
        let n = c.wall_normal;
        let s = &self.state;
        if n.x == 0. && n.z == 0. {
            return false;
        }
        if s.patrol.wall_attempts >= 4 && m.random.draw(timer()) & 1 != 0 {
            let wall = wrap(crate::math::atan2(-n.x, -n.z));
            self.reverse_course(FRAC_PI_2, wrap(wall - c.rotation.y) < 0.);
            return true;
        }
        if n.dot(forward(s.escape_heading)) >= -0.5 {
            return false;
        }
        if c.faces_wall() && self.can_jump(stage, m, c.rotation.y) {
            match m.random.integer(100, timer()) {
                ..50 => self.state.buttons = 0x1040,
                50..80 => self.state.behavior_time = 90,
                _ => self.state.behavior_time = 50,
            }
        } else {
            let s = &mut self.state;
            let origin = c.stage_position - Vec3::Y * 60. + 150. * forward(s.alert_range);
            if s.patrol.wall_attempts >= 3
                || enemy_eyes(stage, origin, 200. * forward(s.escape_heading), 0x840000, 0)
            {
                s.escape_heading = -s.alert_range;
                s.alert_range = c.rotation.y;
            } else {
                s.escape_heading = wrap(PI + s.escape_heading);
            }
            s.behavior_time = 72;
            s.patrol.blocked = 30;
            s.patrol.wall_attempts = s.patrol.wall_attempts.wrapping_add(1);
        }
        true
    }

    pub(super) fn pursue_wall(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        turn: f32,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.unit.actor;
        if self.danger(stage, m, c.rotation.y, 60.) {
            self.reverse_course(PI, m.random.draw(timer()) & 1 != 0);
            return;
        }
        if c.flags & 0x2000000 != 0 {
            self.reverse_course(FRAC_PI_2, m.random.draw(timer()) & 1 != 0);
            return;
        }
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            if self.wall_corner(stage, m, timer) {
                return;
            }
            let p = &mut self.state.patrol;
            p.blocked = p.blocked.wrapping_add(1);
            if p.blocked > 120 {
                self.reverse_course(PI, m.random.draw(timer()) & 1 != 0);
                return;
            }
        } else {
            self.state.patrol.blocked = 0;
        }
        let c = &self.unit.actor;
        let s = &mut self.state;
        if s.take_probe() {
            let heading = s.escape_heading;
            self.turn_toward(heading, turn);
        } else {
            let origin = c.stage_position - Vec3::Y * 80.;
            let probe = -forward(s.alert_range);
            let angle = probe.dot(normalized(s.goal - c.stage_position));
            if angle <= 0. {
                s.behavior_time = 75;
            } else {
                let visible = c.flags & 0x80000000 != 0 || c.definition == 5;
                if if visible {
                    angle > 0.7
                } else {
                    s.patrol.wall_attempts > 2 && angle > 0.94
                } {
                    if visible && m.random.integer(100, timer()) < 30 {
                        s.behavior_time = 90;
                    } else {
                        s.patrol.probe = 20;
                        s.alert_range = wrap(PI + s.alert_range);
                        s.behavior_time = 77;
                    }
                    return;
                }
                if enemy_eyes(stage, origin, probe * 100., 0x840000, 0) {
                    let heading = s.alert_range;
                    s.behavior_time = 75;
                    self.turn_toward(heading, turn);
                } else {
                    s.patrol.probe = 6;
                }
            }
        }
        self.state.buttons = 0x1000;
    }

    pub(super) fn turn_clear(&mut self, turn: f32) {
        let c = &self.unit.actor;
        let s = &mut self.state;
        if s.behavior_time == 77 {
            s.patrol.probe = s.patrol.probe.wrapping_sub(1);
            if s.patrol.probe < 0 {
                s.behavior_time = 50;
            }
            if c.flags & 0x80000000 == 0 {
                let heading = s.alert_range;
                self.turn_toward(heading, turn);
            }
        } else {
            if s.behavior_time == 75 {
                s.patrol.blocked = 40;
                s.behavior_time = 76;
            }
            let heading = s.escape_heading;
            let aligned = (heading - c.rotation.y).abs() <= 0.034906585;
            if !aligned {
                s.patrol.blocked = s.patrol.blocked.wrapping_sub(1);
            }
            s.buttons = 0x1000;
            if aligned || s.patrol.blocked < 0 || c.flags & 0x80000000 != 0 {
                s.patrol.blocked = 0;
                s.behavior_time = 50;
            } else {
                self.turn_toward(heading, turn);
            }
        }
    }
}
