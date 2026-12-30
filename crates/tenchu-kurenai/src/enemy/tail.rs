use super::{Enemy, Roster, navigation::forward};
use crate::{
    Stage,
    ground::Ground,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::Result;

mod route;

impl Enemy {
    pub(super) fn tail_status(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<bool> {
        if self.unit.actor.flags & 0x81000000 != 0 {
            self.spotted(roster, data, player, m, true)?;
        } else if m.master.precaution > 7 {
            self.notify(data, m, 9, 1)?;
        } else {
            return self.evidence(roster, data, stage, m);
        }
        Ok(true)
    }

    pub(super) fn tail_normal(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.judgment != 1 {
            return Ok(());
        }
        if self.unit.actor.flags & 0x8000 != 0 {
            self.state.buttons = 0x200;
            return Ok(());
        }
        if self.unit.actor.flags & 0x10000 == 0 {
            self.tail_walk(data, stage, m, timer);
        }
        self.change_status(roster, data, stage, player, m)?;
        Ok(())
    }

    fn tail_turn(&mut self, m: &mut Mission, timer: &mut impl FnMut() -> u16, base: i32) {
        self.unit.actor.item_evasion_cooldown = m.random.integer(23, timer()) + base;
        self.state.movement_buttons = if m.random.draw(timer()) & 1 != 0 {
            0x8000
        } else {
            0x2000
        };
        self.unit.actor.behavior_step = 10;
    }

    fn tail_walk(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.unit.actor;
        let s = &mut self.state;
        let yaw = c.rotation.y;
        let duration = c.item_evasion_cooldown;
        if matches!(c.behavior_step, 1 | 2 | 10 | 20 | 30) {
            c.item_evasion_cooldown = duration.wrapping_sub(1);
        }
        match c.behavior_step {
            0 => {
                c.flags &= !0x20000000;
                let origin = c.stage_position + Vec3::Y * (0.9 * c.height);
                if !Ground::new(stage)
                    .player_eyes(origin, forward(self.unit.model.rotation.y), 200.)
                    .0
                {
                    s.behavior_time = 0;
                    let choice = m.random.integer(100, timer());
                    if choice > 75 && !matches!(choice & 7, 0 | 3) {
                        s.buttons = if choice & 7 == 1 && data.character(c).motions[143].is_some() {
                            0x80000
                        } else {
                            0x100000
                        };
                        return;
                    }
                }
                if m.random.integer(100, timer()) > 80
                    || c.position.y - c.ground_ahead(stage, yaw, 120.) < -100.
                {
                    self.tail_turn(m, timer, 45);
                } else {
                    c.behavior_step = if m.random.draw(timer()) & 1 != 0 {
                        1
                    } else {
                        2
                    };
                    c.item_evasion_cooldown = m.random.integer(120, timer())
                        + if c.behavior_step == 1 { 300 } else { 120 };
                }
            }
            1 if duration > 0 => {
                if self.danger(stage, m, yaw, 30.) {
                    let c = &mut self.unit.actor;
                    c.item_evasion_cooldown = m.random.integer(25, timer()) + 25;
                    self.state.movement_buttons = 0x4000;
                    c.behavior_step = 30;
                } else if self.unit.actor.action_flags2 & 0x400 != 0 {
                    if self.state.placement_flags & 1 != 0 && self.can_jump(stage, m, yaw) {
                        self.state.buttons = 0x40;
                    } else {
                        self.tail_turn(m, timer, 25);
                    }
                } else {
                    self.state.buttons = 0x1000;
                    let c = &self.unit.actor;
                    if self.state.placement_flags & 2 == 0
                        && c.item_evasion_cooldown & 3 == 0
                        && c.stage_position.y - c.ground_ahead(stage, yaw, 120.) < -100.
                    {
                        self.tail_turn(m, timer, 25);
                    }
                }
            }
            2 if duration >= 0 => (),
            10 | 30 if duration > 0 => {
                s.buttons = s.movement_buttons;
                if c.behavior_step == 10 && c.action_flags2 & 0x400 != 0 {
                    c.item_evasion_cooldown = duration;
                }
            }
            20 => {
                if duration <= 0 {
                    c.item_evasion_cooldown = m.random.integer(20, timer()) + 45;
                    c.behavior_step = 10;
                }
            }
            1 | 2 | 10 | 30 => c.behavior_step = 0,
            _ => (),
        }
    }

    fn resume_mission(&mut self) {
        self.state.placement_flags |= 0x400;
        self.state.behavior_time = 0;
        self.unit.actor.behavior_step += 1;
    }

    fn tail_wait(&mut self) {
        let c = &mut self.unit.actor;
        if c.behavior_step == 0 && c.flags & 0x100 == 0 {
            c.item_evasion_cooldown = 60;
            c.behavior_step = 1;
        }
        if c.behavior_step == 1 {
            c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_sub(1);
            if c.item_evasion_cooldown <= 0 {
                self.resume_mission();
            }
        }
    }

    pub(super) fn tail_reaction(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.game.judgment != 1 {
            return Ok(());
        }
        let state = self.unit.actor.behavior_state;
        if state == 7 {
            return self.sighting(roster, data, stage, player, m, timer);
        }
        if matches!(state, 14 | 17) {
            self.look_target(roster, player, 0.1);
        } else if matches!(state, 5 | 8 | 11)
            && self.unit.actor.flags & 0x100 != 0
            && self.look_position(self.state.goal, 0.1)
        {
            self.unit.actor.flags &= !0x100;
        }
        let c = &mut self.unit.actor;
        if state <= 6 {
            if c.flags & 0x8000 != 0 {
                self.state.buttons = 0x200;
                return Ok(());
            }
            if c.behavior_step == 2 {
                if c.flags & 0x30000 == 0 {
                    c.behavior_state = 1;
                    c.behavior_step = 0;
                }
            } else {
                self.tail_wait();
            }
            if self.tail_status(roster, data, stage, player, m)? {
                return Ok(());
            }
        } else {
            if c.flags & 0x8000 == 0 {
                if c.flags & 0x30000 == 0 {
                    match state {
                        8 | 11 => self.unit.voice(data, m, 6, timer),
                        12 | 14 | 17 => self.unit.voice(data, m, 8, timer),
                        _ => (),
                    }
                }
                self.state.buttons = 0x200;
                if state == 12 {
                    m.game.special_end = true;
                }
                return Ok(());
            }
            let turn = data.character(c).turn;
            match state {
                12 | 14 | 17 => {
                    m.game.special_end = true;
                    return Ok(());
                }
                8 | 11 if c.behavior_step == 2 => self.tail_route(roster, stage, turn, m, timer)?,
                8 | 11 => self.tail_wait(),
                _ if c.behavior_step == 0 => self.resume_mission(),
                _ if c.behavior_step == 1 && c.flags & 0x10000 == 0 => {
                    self.tail_route(roster, stage, turn, m, timer)?
                }
                _ => (),
            }
            if self.update_alert(roster, data, stage, player, m, timer)? {
                self.state.buttons = 0;
                return Ok(());
            }
        }
        if matches!(state, 5 | 8) && self.state.investigation_frames > 0 {
            self.state.investigation_frames -= 1;
        }
        Ok(())
    }
}
