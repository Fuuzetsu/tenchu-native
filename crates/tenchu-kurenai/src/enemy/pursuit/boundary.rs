use super::{Definition, Enemy, FRAC_PI_2, FRAC_PI_3, Mission, Roster, Stage, horizontal, wrap};
use std::f32::consts::FRAC_PI_4;

impl Enemy {
    fn anchor_heading(&self) -> (f32, f32) {
        let c = &self.unit.actor;
        let a = self.state.anchor - c.stage_position;
        let d = self.state.goal - c.stage_position;
        let heading = wrap(crate::math::atan2(a.x, a.z) - c.rotation.y);
        let angle = wrap(crate::math::atan2(d.x, d.z) - c.rotation.y);
        (heading, wrap(heading - angle).abs())
    }

    pub(super) fn past_anchor(&mut self, wall: bool) -> bool {
        let s = &self.state;
        match (s.placement_flags >> 2) & 3 {
            0 => self.state.behavior_time = 120,
            2 | 3
                if horizontal(self.unit.actor.position - s.anchor) > s.patrol_range_squared
                    && horizontal(s.goal - s.anchor) > s.patrol_range_squared
                    && (wall || self.anchor_heading().1 >= FRAC_PI_3) =>
            {
                self.state.behavior_time = 110
            }
            _ => return false,
        }
        true
    }

    pub(super) fn return_to_anchor(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let s = &mut self.state;
        if s.behavior_time == 110 {
            s.start_probe(0, 0);
            s.behavior_time = 111;
        }
        if horizontal(s.goal - s.anchor) <= s.patrol_range_squared {
            s.behavior_time = 50;
            return;
        }
        if horizontal(self.unit.actor.position - s.anchor) < 40000. {
            s.behavior_time = 120;
            return;
        }
        s.patrol.probe = s.patrol.probe.wrapping_sub(1);
        if s.patrol.probe < 0 {
            let (heading, angle) = self.anchor_heading();
            let s = &mut self.state;
            if angle < FRAC_PI_3 {
                s.behavior_time = 50;
                return;
            }
            if m.random.integer(10, timer()) == 0 {
                s.start_probe(0, m.random.integer(60, timer()) + 60);
            } else {
                let buttons = if heading.abs() < FRAC_PI_4 {
                    0x4002
                } else if (FRAC_PI_4..2.3561945).contains(&heading) {
                    0x8002
                } else if (-FRAC_PI_4 >= heading) && heading > -2.3561945 {
                    0x2002
                } else {
                    0x1002
                };
                s.hang_retreat = 120;
                s.start_probe(buttons, 60);
            }
        }
        self.state.buttons = self.state.movement_buttons;
    }

    pub(super) fn hold_area(
        &mut self,
        def: &Definition,
        restricted: bool,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.unit.actor;
        let s = &mut self.state;
        if s.behavior_time == 120 {
            s.start_probe(0, 0);
            s.behavior_time = 121;
        }
        if restricted
            && s.placement_flags & 8 != 0
            && horizontal(c.position - s.anchor) > s.patrol_range_squared
        {
            s.behavior_time = 110;
            return;
        }
        let visible = c.flags & 0x80000000 != 0;
        if !visible {
            self.face_goal(def.turn);
        }
        let c = &self.unit.actor;
        if self.state.patrol.probe > 0 {
            self.state.buttons = self.state.movement_buttons;
            self.state.patrol.probe -= 1;
        } else if c.life < 0.3 * c.maximum_life && self.choose_item(true) {
            self.state.start_probe(0x10, 1);
            self.state.buttons = 0x10;
        } else {
            match m.random.integer(3, timer()) {
                0 => self
                    .state
                    .start_probe(0, m.random.integer(60, timer()) + 120),
                1 if visible => {
                    if let Some(buttons) = Self::taunt(def, m, timer) {
                        self.state.start_probe(buttons, 1);
                    }
                }
                2 if visible && self.can_aim(m) && self.choose_item(false) => {
                    self.state.start_probe(0x10, 1)
                }
                _ => (),
            }
        }
    }

    pub(super) fn back_away(&mut self, stage: &Stage, m: &Mission) {
        let c = &self.unit.actor;
        let s = &mut self.state;
        if s.behavior_time == 80 {
            s.patrol.probe = 300;
            s.patrol.blocked = 0;
            s.patrol.wall_attempts = 0;
            s.behavior_time = 81;
        }
        if s.retreat_delay > 0 {
            s.behavior_time = 82;
            s.patrol.probe = 0;
            return;
        }
        if !s.take_probe() || self.danger(stage, m, c.rotation.y, -60.) {
            self.state.behavior_time = 0;
            return;
        }
        let s = &mut self.state;
        s.buttons = 0x4002;
        if c.flags & 0x10 != 0 && s.blocked_for(30) {
            s.behavior_time = 0;
        }
        if c.flags & 0x80000000 != 0 {
            if s.goal.y - c.stage_position.y < -220. {
                s.behavior_time = 82;
                s.patrol.probe = 0;
            } else {
                s.behavior_time = 50;
            }
        }
    }

    pub(super) fn below_target(
        &mut self,
        roster: &Roster,
        def: &Definition,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.unit.actor;
        let s = &mut self.state;
        if c.flags & 0x80000000 == 0 || s.goal.y - c.stage_position.y >= -220. {
            s.behavior_time = 50;
            return;
        }
        if matches!(c.definition, 16 | 20 | 37) {
            s.behavior_time = 50;
        }
        if s.patrol.probe > 0 {
            s.buttons = s.movement_buttons;
            s.patrol.probe -= 1;
            return;
        }
        match m.random.integer(5, timer()) {
            0 => s.start_probe(0, m.random.integer(60, timer()) + 120),
            1 => {
                if let Some(buttons) = Self::taunt(def, m, timer) {
                    s.start_probe(buttons, 1);
                } else {
                    self.circle(roster, stage, m, timer);
                }
            }
            2 => self.circle(roster, stage, m, timer),
            3 => {
                if self.can_aim(m) {
                    if self.choose_item(false) {
                        self.state.start_probe(0x10, 1);
                    }
                } else {
                    let buttons = if self.state.retreat_delay <= 0 {
                        0x4002
                    } else if m.random.draw(timer()) & 1 != 0 {
                        0x8002
                    } else {
                        0x2002
                    };
                    self.state
                        .start_probe(buttons, m.random.integer(60, timer()) + 120);
                }
            }
            _ => {
                if c.life < 0.3 * c.maximum_life && self.choose_item(true) {
                    self.state.start_probe(0x10, 1);
                }
            }
        }
    }

    pub(super) fn flank(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.unit.actor;
        let s = &mut self.state;
        if s.behavior_time == 90 {
            (s.movement_buttons, s.alert_range) = if m.random.draw(timer()) & 1 != 0 {
                (0x8002, -120.)
            } else {
                (0x2002, 120.)
            };
            s.behavior_time = 91;
        }
        if s.behavior_time == 91 {
            s.patrol.probe = 60;
            s.patrol.blocked = 0;
            s.patrol.wall_attempts = 0;
            s.behavior_time = 92;
        }
        if !s.take_probe() {
            s.behavior_time = 50;
            return;
        }
        s.buttons = s.movement_buttons;
        let side = s.alert_range;
        let danger = self.danger(stage, m, wrap(FRAC_PI_2 + c.rotation.y), side);
        let s = &mut self.state;
        let reverse = s.behavior_time == 92;
        if danger || c.action_flags2 & 0x400 != 0 && s.blocked_for(if reverse { 20 } else { 60 }) {
            if reverse {
                s.movement_buttons = if s.movement_buttons == 0x8002 {
                    0x2002
                } else {
                    0x8002
                };
                s.alert_range *= -1.;
                s.patrol.blocked = 0;
                s.behavior_time = 93;
            } else {
                s.behavior_time = 50;
            }
        }
    }
}
