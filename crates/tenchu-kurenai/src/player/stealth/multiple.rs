use super::{Mission, Player, Resources};
use crate::{input::CIRCLE, math::wrap, player::jump::FallEnd};
use std::f32::consts::PI;
use tenchu_assets::{Result, kurenai::player::Hero};

impl Player {
    fn face_victim(&mut self, m: &Mission, id: usize) -> Result<()> {
        let other = m
            .combat
            .object(Some(id))
            .ok_or("Missing Kurenai double kill target")?;
        let d = self.actor.stage_position - other.stage_position;
        self.action_facing = wrap(crate::math::atan2(d.x, d.z));
        Ok(())
    }

    pub(in crate::player) fn double_stealth(
        &mut self,
        data: &Resources,
        m: &mut Mission,
    ) -> Result<()> {
        let first = self
            .actor
            .damage
            .target
            .ok_or("Missing first Kurenai victim")?;
        let second = self
            .secondary_stealth_target
            .ok_or("Missing second Kurenai victim")?;
        let jump = self.actor.action == 0x59;
        let initial = 6 + 4 * u8::from(jump) + 14 * u8::from(data.definition.hero == Hero::Ayame);
        let technique = initial
            + match self.move_mode {
                170 | 178 => 2,
                172 | 180 => 3,
                _ => 1,
            };
        self.model.lod = 0;
        match self.actor.step {
            0 => {
                self.start_technique(m);
                self.face_victim(m, first)?;
                self.set_yaw(self.action_facing);
                if jump {
                    self.model.hold(true);
                    let clip = data.resolve(data.motion(&self.actor, 174)?)?;
                    let height = f32::from(clip.frames[0][1][1]) * 0.03125;
                    self.actor.position.y = height
                        + m.combat
                            .poses
                            .get(&first)
                            .ok_or("Missing Kurenai jump victim pose")?
                            .translation
                            .y;
                    self.model.set_position(self.actor.position);
                    self.change_motion(data, 174, 0)?;
                    self.actor.action_flags |= 4;
                } else {
                    self.change_motion(data, 166, 0)?;
                    self.model.hold(true);
                }
                self.actor.disguise_time = 0;
                self.tech_camera_target(m, Some(first), initial);
                self.actor.step = 1;
            }
            1 => {
                self.stealth_bonus(data, m, first, Some(second), technique);
                if self.motion_end() {
                    self.change_motion(data, self.move_mode.into(), 0)?;
                    self.face_victim(m, second)?;
                    let reverse = if matches!(self.move_mode, 168 | 176) {
                        PI
                    } else {
                        0.
                    };
                    self.actor.rotation.y = wrap(self.action_facing - reverse);
                    self.actor.position = if jump {
                        self.actor.stage_position =
                            self.model.translation.with_y(self.actor.stage_position.y);
                        self.actor.stage_position
                    } else {
                        self.model.translation
                    };
                    self.model.set_position(self.actor.position);
                    self.model.set_direction(self.actor.rotation);
                    self.actor.drop_step = 0;
                    self.tech_camera_target(m, Some(second), technique);
                    self.actor.step = 2;
                }
                if self.input.buttons.pressed & CIRCLE != 0 {
                    self.request_cancel();
                }
            }
            2 => {
                self.stealth_bonus(data, m, second, Some(first), technique);
                if self.motion_end() {
                    self.actor.action_flags &= if jump { !0x204 } else { !0x200 };
                    self.actor.action_flags2 |= 0x200000;
                    self.actor.flags &= !0x40;
                    self.neutral_motion(data, 4, 4)?;
                } else if self.input.buttons.pressed & CIRCLE != 0 {
                    self.request_cancel();
                }
            }
            _ => (),
        }
        Ok(())
    }

    pub(in crate::player) fn double_victim(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        source: &Player,
    ) -> Result<()> {
        let ayame = self.actor.damage.target_motions == Some(1);
        let (paired, last) = match (ayame, self.move_mode) {
            (_, 167) => (None, Some(185)),
            (false, 169) | (true, 171 | 173 | 181) => (None, Some(182)),
            (false, 171) | (true, 169) => (None, Some(184)),
            (false, 179) => (Some(255), Some(184)),
            (false, 173 | 181) | (true, 179) => (None, Some(183)),
            (false, 175) => (Some(253), None),
            (true, 175) => (Some(253), Some(182)),
            (false, 177) => (None, Some(182)),
            (true, 177) => (Some(254), Some(184)),
            _ => {
                return Err(format!(
                    "Invalid Kurenai double kill motion {}",
                    self.move_mode
                ));
            }
        };
        if self.actor.step == 0 {
            self.prepare_victim();
            self.actor.action_flags2 |= 0x200000;
            if !matches!(self.move_mode, 167 | 175) && source.actor.step == 0 {
                return Ok(());
            }
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            let d = self.actor.stage_position - source.actor.stage_position;
            self.actor.rotation = source
                .model
                .angles
                .with_y(wrap(crate::math::atan2(d.x, d.z)));
            self.model.set_direction(self.actor.rotation);
            self.target_motion(data, self.move_mode.into(), 0)?;
            self.start_fixed_fall(5., 0.2);
            self.actor.step = 2;
            return Ok(());
        }
        if let (2, Some(next)) = (self.actor.step, paired) {
            self.refresh_damage(m);
            if matches!(self.fixed_fall(), FallEnd::Ground) {
                self.end_fixed_fall();
                self.target_motion(data, next, 0)?;
                self.actor.action_flags |= 4;
                self.start_fixed_fall(5., 0.2);
                self.actor.step = 3;
            }
            return Ok(());
        }
        if self.actor.step == 2 + i16::from(paired.is_some()) {
            self.refresh_damage(m);
            if !matches!(self.fixed_fall(), FallEnd::Ground) {
                return Ok(());
            }
            self.actor.action_flags |= 4;
            self.model.hold(true);
            let Some(motion) = last else {
                self.finish_victim();
                return Ok(());
            };
            self.change_motion(data, motion, 0)?;
            self.end_fixed_fall();
            self.start_fixed_fall(5., 0.2);
            self.actor.step += 1;
        }
        if matches!(self.fixed_fall(), FallEnd::Ground) {
            self.end_fixed_fall();
            self.model.hold(true);
            self.finish_victim();
        }
        Ok(())
    }
}
