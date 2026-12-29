use super::{Enemy, Roster, navigation::forward};
use crate::{
    Stage,
    ground::Ground,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::Result;

impl Enemy {
    pub(super) fn normal(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if !self.civilian() && self.unit.actor.flags & 0x8000 != 0 {
            self.state.buttons = 0x200;
            return Ok(());
        }
        if self.unit.actor.flags & 0x10000 == 0 {
            if self.civilian() {
                self.civilian_walk(stage, m, timer);
            } else {
                self.wander(data, stage, m, timer);
            }
        }
        if self.unit.actor.guard.mode != 54
            && !self.change_status(roster, data, stage, player, m)?
        {
            self.distraction(stage, m);
        }
        Ok(())
    }

    fn wander(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.unit.actor;
        let def = data.character(c);
        let yaw = c.rotation.y;
        match c.behavior_step {
            0 => {
                c.flags &= !0x20000000;
                let origin = c.stage_position + Vec3::Y * (0.9 * c.height);
                // _WallFaceCheck discards BOH hits when no hit position is requested.
                if Ground::new(stage)
                    .player_eyes(origin, forward(self.unit.model.rotation.y), 200.)
                    .0
                {
                    c.flags |= 0x20000000;
                } else {
                    self.state.behavior_time = 0;
                    let choice = m.random.integer(100, timer());
                    if choice > 75 && !matches!(choice & 7, 0 | 3) {
                        if choice & 7 != 2 && def.motions[143].is_some() {
                            self.state.buttons = 0x80000;
                            return;
                        }
                        if def.motions[14].is_some() {
                            self.state.buttons = 0x100000;
                            return;
                        }
                    }
                }
                c.behavior_step = if m.random.draw(timer()) & 1 != 0 {
                    1
                } else {
                    2
                };
                c.item_evasion_cooldown =
                    m.random.integer(120, timer()) + if c.behavior_step == 1 { 300 } else { 120 };
            }
            1 => {
                let frames = c.item_evasion_cooldown;
                c.item_evasion_cooldown = frames.wrapping_sub(1);
                if frames <= 0 {
                    c.behavior_step = 0;
                    return;
                }
                if self.danger(stage, m, yaw, 30.) {
                    self.unit.actor.behavior_step = 10;
                    return;
                }
                let c = &self.unit.actor;
                if c.action_flags2 & 0x400 != 0 || c.flags & 0x10 != 0 {
                    if c.faces_wall() && !c.animal() {
                        if c.flags & 0x1000 != 0 {
                            self.unit.actor.behavior_step = 10;
                            return;
                        }
                        if self.jump_wall(stage, m, yaw) {
                            if m.random.integer(100, timer()) < 90 {
                                self.state.buttons = 0x1040;
                            } else {
                                self.unit.actor.behavior_step = 10;
                            }
                            return;
                        }
                    }
                } else if self.state.placement_flags & 2 == 0 && c.drop_ahead(stage, yaw, 20., 100.)
                {
                    self.unit.actor.behavior_step = 10;
                    return;
                }
                self.state.buttons = 0x1000;
            }
            2 => {
                let old = c.item_evasion_cooldown;
                c.item_evasion_cooldown = old.wrapping_sub(1);
                if old < 0 {
                    c.behavior_step = 0;
                }
            }
            10 | 11 => {
                if c.behavior_step == 10 {
                    let turn = (m.random.integer(9, timer()) + 9) as f32 * 0.17453292;
                    self.state.escape_heading = wrap(if m.random.draw(timer()) & 1 != 0 {
                        yaw - turn
                    } else {
                        yaw + turn
                    });
                    c.behavior_step = 11;
                }
                if (self.state.escape_heading - yaw).abs() <= 0.034906585 {
                    self.state.patrol.blocked = 0;
                    c.behavior_step = 0;
                } else {
                    self.turn_toward(self.state.escape_heading, def.turn);
                }
            }
            _ => (),
        }
    }
}
