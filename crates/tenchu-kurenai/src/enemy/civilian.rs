use super::{Enemy, Roster};
use crate::{
    Stage,
    math::wrap,
    mission::{HitEvent, Mission},
    player::{Actor, Resources},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};
use tenchu_assets::Result;

fn side(draw: i32) -> u32 {
    if draw & 1 != 0 { 0x8000 } else { 0x2000 }
}

impl Enemy {
    pub(super) fn civilian(&self) -> bool {
        matches!(self.unit.actor.guard.mode, 40..=43)
    }

    pub(super) fn civilian_walk(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.unit.actor;
        let s = &mut self.state;
        match c.behavior_step {
            0 => {
                if m.random.integer(100, timer()) > 75 {
                    s.buttons = 0x100000;
                    return;
                }
                if m.random.integer(100, timer()) > 80 {
                    c.item_evasion_cooldown = m.random.integer(23, timer()) + 45;
                    s.buttons = side(m.random.draw(timer())) | 0x1000;
                    c.behavior_step = 10;
                } else {
                    c.behavior_step = 1;
                    c.item_evasion_cooldown = m.random.integer(240, timer()) + 60;
                    s.buttons = 0x1000;
                }
                s.movement_buttons = s.buttons;
            }
            1 => {
                s.buttons = 0x1000;
                s.movement_buttons = s.buttons;
                c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_sub(1);
                if c.item_evasion_cooldown < 0 {
                    c.behavior_step = 0;
                    return;
                }
                if c.flags & 0x2000000 != 0 {
                    // The pause overwrites the initial turn duration, but both rolls occur.
                    m.random.integer(45, timer());
                    s.movement_buttons = side(m.random.draw(timer()));
                    c.item_evasion_cooldown = m.random.integer(60, timer()) + 120;
                    self.unit.model.shapes[1].animate(0, true);
                    m.hit_events.push(HitEvent::Shape(c.id));
                    c.behavior_step = 20;
                    return;
                }
                let yaw = c.rotation.y;
                let wall = (c.flags & 0x10 != 0 || c.action_flags2 & 0x400 != 0) && !c.faces_wall();
                if !self.danger(stage, m, yaw, 20.) {
                    if !wall {
                        return;
                    }
                    if self.can_jump(stage, m, yaw) {
                        self.state.buttons |= 0x1040;
                        return;
                    }
                }
                let c = &mut self.unit.actor;
                c.item_evasion_cooldown = m.random.integer(23, timer()) + 40;
                self.state.movement_buttons = side(m.random.draw(timer())) | 0x1000;
                c.behavior_step = 10;
            }
            2 | 10 | 20 => {
                let old = c.item_evasion_cooldown;
                c.item_evasion_cooldown = old.wrapping_sub(1);
                match c.behavior_step {
                    2 if old < 0 => c.behavior_step = 0,
                    10 => {
                        s.buttons = s.movement_buttons;
                        if c.item_evasion_cooldown < 0 {
                            c.behavior_step = 0;
                        }
                    }
                    20 if old <= 0 => {
                        c.item_evasion_cooldown = m.random.integer(20, timer()) + 45;
                        c.behavior_step = 10;
                    }
                    _ => (),
                }
            }
            _ => (),
        }
    }

    pub(super) fn civilian_alarm(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        if c.flags & 0x8000 == 0 {
            if c.flags & 0x20000 == 0 {
                self.state.buttons = 0x200;
            }
            return Ok(());
        }
        if c.flags & 0x80000000 == 0 {
            m.alert(data, c, 14, 5)?;
            self.unit.voice(data, m, 9, timer);
            self.reset_behavior(13);
            self.state.behavior_time = 50;
            return Ok(());
        }
        m.alert(data, c, 17, 5)?;
        self.state.goal = roster
            .actor(c.target, player)
            .ok_or("Missing Kurenai civilian threat")?
            .actor
            .position;
        if c.behavior_step == 0 {
            self.state.behavior_time = 0;
            c.behavior_step = 1;
        }
        if c.behavior_step == 1 {
            self.civilian_escape(roster, data, stage, player, m, timer)?;
        }
        Ok(())
    }

    fn flee_turn(&mut self, angle: f32, left: bool) {
        let yaw = self.unit.actor.rotation.y;
        self.state.escape_heading = wrap(if left { yaw - angle } else { angle + yaw });
        self.state.behavior_time = 60;
    }

    fn flee(&mut self, stage: &Stage, turn: f32, m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        let s = &mut self.state;
        let d = s.goal - self.unit.actor.position;
        let heading = wrap(crate::math::atan2(d.x, d.z));
        if matches!(s.behavior_time, 45 | 46) {
            self.unit.set_yaw(heading);
            s.behavior_time = 47;
        }
        if s.behavior_time == 47 && self.unit.actor.target_distance < 300. {
            s.behavior_time = 10;
            return;
        }
        s.buttons = if s.behavior_time == 40 {
            0x1004
        } else {
            0x1000
        };
        s.movement_buttons = s.buttons;
        s.patrol.counter = s.behavior_time;
        self.unit
            .turn(wrap(heading - self.unit.actor.rotation.y).clamp(-turn, turn));
        let c = &self.unit.actor;
        let yaw = c.rotation.y;
        if self.danger(stage, m, yaw, 60.) {
            self.flee_turn(PI, m.random.draw(timer()) & 1 != 0);
        } else if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
            if c.faces_wall() {
                return;
            }
            if self.can_jump(stage, m, yaw) {
                self.state.buttons |= 0x1040;
                return;
            }
            let n = c.wall_normal;
            let left = if n.x == 0. && n.z == 0. {
                m.random.draw(timer()) & 1 != 0
            } else {
                wrap(wrap(crate::math::atan2(-n.x, -n.z)) - yaw) < 0.
            };
            self.flee_turn(FRAC_PI_2, left);
        } else {
            self.state.patrol.blocked = 0;
        }
    }

    pub(super) fn civilian_escape(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        if c.flags & 0x10000 != 0 {
            return Ok(());
        }
        let turn = data.character(c).turn;
        let s = &mut self.state;
        match s.behavior_time {
            0 | 1 => {
                if c.flags & 0x80000000 != 0 && c.target_distance < 300. {
                    s.behavior_time = 10;
                    return Ok(());
                }
                match m.random.integer(100, timer()) {
                    81.. => {
                        c.item_evasion_cooldown = m.random.integer(120, timer()) + 60;
                        s.behavior_time = 20;
                    }
                    61.. => {
                        c.item_evasion_cooldown = m.random.integer(180, timer()) + 120;
                        s.movement_buttons = 0x4002;
                        s.behavior_time = 30;
                        self.look_target(roster, player, 0.1);
                    }
                    _ => {
                        self.unit.voice(data, m, 16, timer);
                        self.unit.actor.item_evasion_cooldown =
                            m.random.integer(180, timer()) + 900;
                        s.behavior_time = 45;
                    }
                }
            }
            10 => {
                let choice = m.random.integer(100, timer());
                if choice > 90 {
                    c.item_evasion_cooldown = m.random.integer(120, timer()) + 60;
                    s.behavior_time = 20;
                } else if choice > 80 {
                    c.item_evasion_cooldown = m.random.integer(180, timer()) + 120;
                    s.movement_buttons = 0x4000;
                    s.behavior_time = 30;
                } else if choice > 70 {
                    c.item_evasion_cooldown = m.random.integer(180, timer()) + 180;
                    s.behavior_time = 40;
                } else if (c.life < c.maximum_life) == (choice > 60) {
                    c.item_evasion_cooldown = m.random.integer(180, timer()) + 600;
                    s.behavior_time = 50;
                } else {
                    let target = roster
                        .actor(c.target, player)
                        .ok_or("Missing Kurenai civilian target")?;
                    let d = c.stage_position - target.actor.stage_position;
                    self.unit.set_yaw(wrap(crate::math::atan2(d.x, d.z)));
                    s.buttons = 0x400000;
                }
            }
            20 | 30 => {
                let frames = c.item_evasion_cooldown;
                c.item_evasion_cooldown = frames.wrapping_sub(1);
                if frames <= 0 {
                    s.behavior_time = 10;
                    return Ok(());
                }
                let (range, limit) = if s.behavior_time == 20 {
                    if c.target_distance < 200. {
                        s.behavior_time = 10;
                    }
                    (FRAC_PI_3, turn)
                } else {
                    s.buttons = s.movement_buttons;
                    (PI, turn * 0.66)
                };
                // enemyLookTargetPositionRange limits the heading itself after the range check.
                let d = c.stage_position - s.goal;
                let heading = wrap(crate::math::atan2(d.x, d.z));
                if (heading - c.rotation.y).abs() < range {
                    self.unit.turn(heading.clamp(-limit, limit));
                }
            }
            40 | 45..=47 | 50 => self.flee(stage, turn, m, timer),
            60 => {
                s.buttons = s.movement_buttons;
                if (s.escape_heading - c.rotation.y).abs() <= 0.034906585 {
                    s.patrol.blocked = 0;
                    s.behavior_time = s.patrol.counter;
                } else {
                    let heading = s.escape_heading;
                    self.turn_toward(heading, turn);
                }
            }
            100 | 101 => {
                if s.behavior_time == 100 {
                    c.item_evasion_cooldown = 0;
                    s.behavior_time = 101;
                }
                c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_sub(1);
                if c.item_evasion_cooldown < 0 {
                    s.movement_buttons = match m.random.integer(5, timer()) {
                        3 => 0x2000,
                        4 => 0x8000,
                        _ => 0,
                    };
                    c.item_evasion_cooldown = m.random.integer(90, timer()) + 60;
                }
                s.buttons = s.movement_buttons;
            }
            _ => (),
        }
        Ok(())
    }
}
