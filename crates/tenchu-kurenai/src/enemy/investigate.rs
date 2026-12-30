use super::{
    Enemy, Roster,
    chase::{Chase, horizontal},
};
use crate::{
    Stage,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use tenchu_assets::Result;

impl Enemy {
    fn start_investigation(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        self.state.patrol.counter = 0;
        self.unit.actor.item_evasion_cooldown = m.random.integer(300, timer()) + 300;
        self.state.patrol.blocked = 0;
        self.unit.actor.behavior_step = 1;
    }

    pub(super) fn lured(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &self.unit.actor;
        let rice = c.behavior_state == 2;
        if c.flags & 0x8000 != 0 {
            if !rice || c.flags & 0x20000 == 0 {
                self.state.buttons = 0x200;
            }
            return Ok(());
        }
        let turn = data.character(c).turn;
        if rice {
            if c.behavior_step == 0 {
                self.start_investigation(m, timer);
                self.state.behavior_time = 0;
            }
            let mut missing = false;
            if self.scheduled(m, 15) {
                if let Some(pos) = m.items.visible_rice(
                    stage,
                    &self.unit.actor,
                    &self.unit.model,
                    self.state.ignore_rice,
                ) {
                    self.state.goal = pos;
                } else {
                    missing = true;
                }
            }
            let result = if missing {
                Chase::Arrived
            } else {
                self.chase_goal(stage, m, turn, 1600., false)
            };
            if result != Chase::Moving {
                if result == Chase::Abandoned {
                    self.state.ignore_rice = true;
                }
                self.state.patrol.blocked = 0;
                self.state.patrol.wait = 30;
                self.reset_behavior(1);
                return Ok(());
            }
        } else if self.incense(turn, m, timer) {
            return Ok(());
        }
        self.change_status(roster, data, stage, player, m)?;
        Ok(())
    }

    fn incense(&mut self, turn: f32, m: &mut Mission, timer: &mut impl FnMut() -> u16) -> bool {
        let c = &mut self.unit.actor;
        match c.behavior_step {
            0 => self.start_investigation(m, timer),
            1 => {
                if c.flags & 0x100 == 0 || horizontal(self.state.goal - c.position) < 10000. {
                    c.behavior_step = 2;
                } else {
                    self.state.buttons = 0x1000;
                    self.face_goal(turn);
                }
            }
            2 => {
                c.flags &= !0x100;
                if m.items.nearest_incense(c.position).is_some() {
                    c.behavior_step = 3;
                } else {
                    c.behavior_state = 1;
                    c.behavior_step = 0;
                }
            }
            3 => {
                if !(148..=152).contains(&c.motion) {
                    self.state.buttons = if c.animal() { 0x1000000 } else { 0x800000 };
                    return true;
                }
                self.state.patrol.counter = 1200;
                c.behavior_step = 4;
            }
            4 => {
                let wait = &mut self.state.patrol.counter;
                *wait = wait.wrapping_sub(1);
                if *wait <= 0 {
                    if matches!(c.motion, 148 | 150..=152) {
                        self.state.buttons = 0x1800000;
                        return true;
                    }
                    c.behavior_step = 5;
                }
            }
            5 if c.flags & 0x30000 == 0 => {
                c.behavior_state = 1;
                self.state.placement_flags |= 0x400;
                c.behavior_step = 0;
                self.state.buttons = 0x100000;
            }
            _ => (),
        }
        false
    }

    pub(super) fn investigate(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let noise = self.unit.actor.behavior_state == 5;
        let turn = data.character(&self.unit.actor).turn;
        let skip = if noise {
            self.noise_action(turn, stage, m, timer)
        } else {
            self.sign_action(data, stage, m, timer)
        };
        if !skip
            && !self.change_status(roster, data, stage, player, m)?
            && !self.distraction(stage, m)
            && noise
            && self.state.investigation_frames > 0
        {
            self.state.investigation_frames -= 1;
        }
        Ok(())
    }

    fn finish_investigation(&mut self) -> bool {
        let c = &mut self.unit.actor;
        if c.flags & 0x30000 != 0 {
            return false;
        }
        self.state.buttons = 0x100000;
        c.behavior_state = 1;
        c.behavior_step = 0;
        true
    }

    fn noise_action(
        &mut self,
        turn: f32,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let c = &self.unit.actor;
        if c.behavior_step == 0 {
            if (148..=152).contains(&c.motion) {
                self.state.buttons = 0x1800000;
                return true;
            }
            self.state.investigation_frames = 10;
            if c.flags & 0x100 != 0 {
                self.look_position(self.state.goal, 0.1);
            }
            if self.unit.actor.flags & 0x8000 != 0 {
                self.state.buttons = 0x200;
                return true;
            }
            self.start_investigation(m, timer);
        }
        if self.unit.actor.behavior_step == 1 {
            if self.unit.actor.flags & 0x100 != 0 && !self.look_position(self.state.goal, 0.1) {
                return false;
            }
            self.state.behavior_time = 0;
            self.unit.actor.behavior_step = 2;
        }
        let step = self.unit.actor.behavior_step;
        match step {
            2 if self.chase_goal(stage, m, turn, 10000., true) != Chase::Moving => {
                self.unit.actor.behavior_step = 3
            }
            3 => {
                self.finish_investigation();
                return true;
            }
            _ => (),
        }
        false
    }

    fn sign_action(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let c = &mut self.unit.actor;
        if c.flags & 0x8000 != 0 {
            self.state.buttons = 0x200;
            return true;
        }
        match c.behavior_step {
            0 => {
                self.state.patrol.counter = 0;
                self.state.patrol.wall_attempts = 0;
                c.item_evasion_cooldown = m.random.integer(300, timer()) + 300;
                if matches!((self.state.placement_flags >> 4) & 7, 0 | 3) {
                    c.behavior_step = 3;
                } else {
                    self.state.alert_range = if c.flags & 0x100 != 0 {
                        let range =
                            (horizontal(self.state.goal - c.position).sqrt() * 0.3).max(150.);
                        range * range
                    } else {
                        2000.
                    };
                    c.behavior_step = 1;
                }
            }
            1 => {
                let turn = data.character(c).turn;
                if self.chase_goal(stage, m, turn, self.state.alert_range, true) != Chase::Moving {
                    self.unit.actor.behavior_step = 2;
                }
            }
            2 => {
                if self.finish_investigation() {
                    self.unit.voice(data, m, 2, timer);
                }
                return true;
            }
            3 => {
                c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_sub(1);
                if c.item_evasion_cooldown < 0 {
                    c.behavior_step = 2;
                }
            }
            _ => (),
        }
        false
    }

    pub(super) fn sighting(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.unit.actor.flags & 0x8000 != 0 {
            self.state.buttons = 0x200;
            return Ok(());
        }
        let tail = self.unit.actor.guard.mode == 45;
        if self.unit.actor.behavior_step == 0 {
            self.unit.voice(data, m, 1, timer);
            let timing = m.timing(data)?;
            self.unit.actor.item_evasion_cooldown = i32::from(timing.wait);
            if !tail {
                self.state.patrol.counter = 0;
                self.state.patrol.wall_attempts = 0;
            }
            self.state.investigation_frames = timing.confirm;
            self.state.patrol.probe = 0;
            self.unit.actor.behavior_step = 1;
        }
        let c = &mut self.unit.actor;
        let def = data.character(c);
        let t = roster
            .actor(c.target, player)
            .ok_or("Missing Kurenai sighting target")?
            .actor
            .position;
        if c.behavior_step == 1 {
            if c.target_distance < def.sight_range * 0.66
                || c.item_evasion_cooldown < i32::from(!tail)
            {
                c.flags |= 0x80000000;
                c.behavior_step = 2;
            }
        } else if matches!(c.behavior_step, 2 | 3) {
            c.flags |= 0x80000000;
            if self.state.investigation_frames <= 0 || c.behavior_step == 3 {
                if tail {
                    self.unit.actor.behavior_step = 3;
                }
                self.look_position(t, 0.1);
                if tail && self.unit.actor.flags & 0x30000 != 0 {
                    return Ok(());
                }
                self.unit.voice(data, m, 8, timer);
                let c = &mut self.unit.actor;
                c.behavior_state = 17;
                m.alert(data, c, 17, 5)?;
                self.state.goal = t;
                c.flags |= 0x100;
                c.behavior_step = 0;
                self.state.buttons = 0x4000000;
                return Ok(());
            }
        }
        if self.state.investigation_frames > 0 {
            self.state.investigation_frames -= 1;
        }
        if c.item_evasion_cooldown > 0 && m.difficulty > 0 {
            c.item_evasion_cooldown -= 1;
        }
        if !tail && c.flags & 0x80000000 != 0 {
            let d = c.position - t;
            self.turn_toward(wrap(crate::math::atan2(d.x, d.z)), def.turn);
            self.sighting_move(stage, m);
        }
        if tail || !self.change_status(roster, data, stage, player, m)? {
            if self.unit.actor.flags & 0x80000000 != 0 {
                self.look_position(t, 0.1);
            } else {
                let c = &mut self.unit.actor;
                c.flags &= !0x80;
                c.behavior_step = 0;
                m.alert(data, c, 6, 5)?;
                c.behavior_state = 6;
                self.state.placement_flags |= 0x400;
                self.state.buttons = 0;
                self.state.goal = t;
                self.state.patrol.wait = 360;
                c.flags |= 0x100;
            }
        }
        Ok(())
    }

    fn sighting_move(&mut self, stage: &Stage, m: &Mission) {
        let kind = (self.state.placement_flags >> 4) & 7;
        let c = &self.unit.actor;
        let yaw = c.rotation.y;
        if kind == 0 || self.danger(stage, m, yaw, 30.) {
            return;
        }
        self.state.buttons = if kind == 2 && m.difficulty > 1 {
            0x1004
        } else {
            0x1000
        };
        if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            if c.faces_wall() && self.can_jump(stage, m, yaw) {
                self.state.buttons |= 0x40;
            }
        } else {
            self.state.patrol.probe = 0;
            let height = if self.state.placement_flags & 2 == 0 {
                100.
            } else {
                340.
            };
            if c.drop_ahead(stage, yaw, 20., height) {
                self.state.buttons = 0;
            }
        }
    }
}
