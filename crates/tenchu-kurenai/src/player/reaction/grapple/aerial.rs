//! Rin's airborne strike and its receiver use the non-anchoring motion selectors.
use super::{FallEnd, Mission, Player, Resources, Result, Stage, wrap};
use std::f32::consts::PI;

impl Player {
    fn start_aerial_pair(&mut self, speed: f32) {
        self.air.speed = 8.;
        self.air.acceleration = 0.3;
        self.actor.command_speed = speed;
        self.actor.command_damping = 0.98;
    }

    fn aerial_landed(&mut self, launch_step: i16) -> bool {
        if self.actor.step == launch_step {
            if self.motion_end() {
                self.actor.step += 1;
            }
        } else if self.jump_end() {
            return true;
        }
        self.aerial_orbit();
        false
    }

    pub(super) fn aerial_grab(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(11);
            self.actor.action_flags = 0x2004;
            self.actor.action_flags2 = (self.actor.action_flags2 | 0x18) & !0x800100;
            if m.combat.partner(id).is_some_and(|c| c.step == 0) {
                return Ok(());
            }
            self.actor.step = 1;
        }
        let step = self.actor.step;
        match step {
            1 => {
                self.camera_action = 0;
                self.model.hold(true);
                self.align_throw(m, id, false)?;
                self.select_motion(data, 141, 0, false)?;
                self.start_aerial_pair(4.);
                self.actor.step = 2;
            }
            2 | 3 => {
                if !self.grab_released(data, m, id, 0x45)? && self.aerial_landed(2) {
                    self.actor.end_pair(m, false);
                    self.set_yaw(self.model.rotation.y);
                    self.select_motion(data, 143, 0, false)?;
                    self.tech_camera_target(m, Some(id), 31);
                    self.actor.action_flags2 |= 0x200;
                    self.actor.step = 4;
                }
            }
            4 if self.motion_end() => {
                self.actor.action_flags2 &= !0x200;
                self.neutral_motion(data, 0, 0)?;
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn aerial_victim(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        id: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                let pose = m
                    .combat
                    .poses
                    .get(&id)
                    .ok_or("Missing Kurenai aerial attacker pose")?;
                self.actor.think(12);
                self.camera_action = 0;
                self.actor.action_flags = 0x2004;
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x800018) & !0x100;
                self.actor.flags |= 0x40;
                self.model.hold(true);
                self.action_facing = wrap(pose.object_yaw + PI);
                self.set_yaw(self.action_facing);
                self.select_target_motion(data, 142, 0, false)?;
                self.start_aerial_pair(-4.);
                self.actor.step = 1;
            }
            1 | 2 => {
                if !self.grab_released(data, m, id, 0x44)? && self.aerial_landed(1) {
                    self.select_target_motion(data, 144, 0, false)?;
                    self.start_fixed_fall(0.77, 0.2);
                    self.actor.step = 3;
                }
            }
            3 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.start_fixed_fall(0.77, 0.2);
                self.change_motion(data, 183, 2)?;
                self.actor.action_flags |= 0x810000;
                self.actor.action_flags2 &= !0x800000;
                self.knockdown.stand = 64;
                self.knockdown.face_up = true;
                self.knockdown.delay = 30;
                self.actor.step = 4;
            }
            4 => self.stand_up(data, stage, m, m.game.cutscene_status, timer)?,
            _ => (),
        }
        Ok(())
    }
}
