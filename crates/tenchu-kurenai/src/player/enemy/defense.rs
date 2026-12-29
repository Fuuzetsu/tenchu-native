use super::{Actor, Enemy, Resources, Result, Roster};
use crate::math::wrap;
use std::f32::consts::FRAC_PI_2;

impl Actor {
    pub(super) fn special_guard(&mut self, data: &Resources) -> Result<()> {
        let prepare = self.actor.action == 0x41;
        let step = self.actor.step;
        if step == 0 {
            self.actor.think(9);
            self.actor.action_flags = 0x400000000000;
            self.actor.action_flags2 |= 8;
            if prepare {
                self.change_motion(data, 0x5c, 0)?;
                self.model.hold(true);
                self.actor.step = 1;
                return Ok(());
            }
        }
        match step - i16::from(prepare) {
            0 if !prepare || self.motion_end() => {
                self.actor.action_flags |= 0x4000000000000;
                self.change_motion(data, 0x12, 0)?;
                self.model.hold(false);
                self.actor.clash_frames = 30;
                self.actor.step += 1;
            }
            1 => {
                self.actor.clash_frames -= 1;
                if self.actor.clash_frames <= 0 {
                    self.change_motion(data, 0x5b, 0)?;
                    self.model.hold(true);
                    self.actor.step += 1;
                }
            }
            2 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }

    pub(super) fn bs00_throw(&mut self, data: &Resources) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(9);
                self.actor.action_flags = 0x10;
                self.actor.action_flags2 |= 8;
                self.change_motion(data, 0x5d, 0)?;
                self.model.hold(true);
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0x57, 0)?;
                self.actor.step = 2;
            }
            2 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }

    pub(super) fn sand_throw(&mut self, data: &Resources) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(9);
            self.actor.action_flags |= 0x10;
            self.actor.action_flags2 |= 8;
            self.change_motion(data, 0x58, 0)?;
            self.attack.cancel_step = 0;
            self.actor.step = 1;
        } else if self.motion_end() {
            self.actor.flags &= !0x30040;
            self.neutral_motion(data, 4, 4)?;
        }
        Ok(())
    }
}

impl Enemy {
    pub(super) fn avoid_bowgun(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
    ) -> Result<()> {
        let a = &mut self.unit;
        let side = a.actor.action - 0x3e;
        if a.actor.step == 0 {
            a.move_speed = if side == 0 { -12. } else { 12. };
            a.actor.action_flags2 |= 8;
            a.actor.flags |= 0x30000;
            a.change_motion(data, 0x102 + side, 0)?;
            a.actor.step = 1;
        } else if a.actor.step == 1 {
            if a.model.index >= 30 && self.state.communication_move == 0 {
                a.actor.change_action(8);
            } else if a.motion_end() {
                a.return_neutral(data, 1)?;
            }
        }
        if a.actor.control_type != 0 && a.actor.flags & 0x80000000 != 0 {
            self.look_target(roster, player, 0.1);
        }
        let a = &mut self.unit;
        if a.model.index < 25 {
            let yaw = a.actor.rotation.y;
            let angle = match side {
                1 => wrap(yaw - FRAC_PI_2),
                2 => wrap(yaw + FRAC_PI_2),
                _ => yaw,
            };
            a.add_movement(angle, a.move_speed);
            a.move_speed *= 0.96;
        }
        Ok(())
    }
}
