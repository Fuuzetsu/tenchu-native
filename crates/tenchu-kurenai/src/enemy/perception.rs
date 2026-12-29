use super::{Enemy, Roster};
use crate::{
    Stage,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::Result;

impl Enemy {
    pub(super) fn look_position(&mut self, position: Vec3, blend: f32) -> bool {
        let c = &self.unit.actor;
        let d = c.position - position;
        let angle = wrap(wrap(d.x.atan2(d.z)) - c.rotation.y);
        self.unit.turn(angle * blend);
        angle.abs() <= 0.034906585
    }

    pub(crate) fn look_target(&mut self, roster: &Roster, player: &Actor, blend: f32) {
        if let Some(t) = roster.actor(self.unit.actor.target, player) {
            self.look_position(t.actor.position, blend);
        }
    }

    fn spotted(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        attack: bool,
    ) -> Result<()> {
        self.look_target(roster, player, 0.1);
        let action = self.state.behavior_time;
        if attack {
            self.notify(data, m, 17, 5)?;
        } else {
            self.state.alert_range = 800.;
            self.notify(data, m, 7, -1)?;
        }
        self.state.behavior_time = action;
        Ok(())
    }

    pub(super) fn patrol_perception(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &self.unit.actor;
        let cmd = self.state.patrol.command;
        match c.guard.mode {
            54 => return Ok(()),
            45 if cmd == 29 => return Ok(()),
            45 => {
                if c.flags & 0x81000000 != 0 {
                    self.spotted(roster, data, player, m, true)?;
                } else if m.master.precaution > 7 {
                    self.notify(data, m, 9, 1)?;
                } else if !self.evidence(roster, data, stage, m)? {
                    return Ok(());
                }
                self.state.buttons = 0;
                return Ok(());
            }
            _ => (),
        }
        if c.flags & 0x80000000 != 0 && !matches!(cmd, 7 | 14) {
            return self.spotted(roster, data, player, m, false);
        }
        if c.flags & 0x1000000 != 0 || m.master.precaution > 7 {
            self.notify(data, m, 9, 1)?;
            if matches!(cmd, 7 | 14) {
                self.state.patrol.index = self.state.patrol.index.wrapping_add(1);
                if cmd == 14 {
                    self.unit.actor.flags |= 0x8000;
                    self.state.behavior_time = 200;
                }
            }
            return Ok(());
        }
        if c.flags & 0x2000000 != 0 {
            // The first duration is overwritten after choosing a side.
            m.random.integer(45, timer());
            self.state.movement_buttons = if m.random.draw(timer()) & 1 != 0 {
                0x9000
            } else {
                0x3000
            };
            self.unit.actor.item_evasion_cooldown = m.random.integer(45, timer()) + 23;
            self.unit.actor.behavior_step = 10;
            self.state.behavior_time = 0;
        }
        if !self.distraction(stage, m) {
            self.evidence(roster, data, stage, m)?;
        }
        Ok(())
    }

    pub(super) fn change_status(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<bool> {
        let c = &self.unit.actor;
        if c.flags & 0x80000000 != 0 {
            match c.behavior_state {
                0 | 3 | 4 | 7 | 17 => (),
                state => {
                    let attack = !matches!(state, 1 | 2 | 5 | 6);
                    self.spotted(roster, data, player, m, attack)?;
                    if !attack {
                        self.state.behavior_time = 0;
                    }
                    return Ok(true);
                }
            }
        }
        if !self.evidence(roster, data, stage, m)? {
            let c = &self.unit.actor;
            if m.master.precaution == 17 {
                self.notify(data, m, 13, 4)?;
            } else if c.flags & 0x1000000 != 0 || (m.master.precaution > 7 && c.behavior_state <= 7)
            {
                self.notify(data, m, 9, 1)?;
            } else {
                return Ok(false);
            }
        }
        m.enemy_control &= !0x40;
        Ok(true)
    }

    pub(super) fn watch_fireworks(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let c = &self.unit.actor;
        if !matches!(c.motion, 141 | 142) {
            self.state.buttons = 0x2000000;
        } else if m.master.precaution == 17 {
            self.notify(data, m, 13, 4)?;
        } else if c.flags & 0x1000000 != 0 || m.master.precaution > 7 {
            self.notify(data, m, 9, 1)?;
        } else if m.items.fireworks_frames == 0 {
            self.reset_behavior(1);
            self.state.placement_flags |= 0x400;
        }
        Ok(())
    }
}
