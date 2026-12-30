use super::{Effect, Mission, PI, Player, Resources, Result, wrap};
use crate::{math::between, player::jump::FallEnd};
use std::f32::consts::FRAC_PI_4;
use tenchu_assets::kurenai::motion::{BONES, Clip};

// motionTransGetExtra walks rows one key shorter than normal playback
// and reads the second key. This can sample a different bone each row.
fn translation_z(clip: &Clip, index: i32) -> f32 {
    let frame = (index as usize).min(usize::from(clip.end & 0x7ffe));
    let key = 1 + (frame >> 1) * (BONES - 1);
    let z = |k: usize| f32::from(clip.frames[k / BONES][k % BONES][2]) * 0.03125;
    if frame & 1 == 0 {
        z(key)
    } else {
        (z(key) + z(key + BONES - 1)) * 0.5
    }
}

impl Player {
    fn crash_start(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.camera_action = 0;
        self.model.hold(false);
        self.actor.think(10);
        self.actor.action_flags2 = (self.actor.action_flags2 & !0x5c0) | 0x800018;
        self.injury(data, m)?;
        let front = self.actor.flags & 0x40000000 != 0;
        let motion = if front { 54 } else { 57 };
        let k = &mut self.knockdown;
        k.launched = motion + 1;
        k.landing = motion + 2;
        k.set_down(front);
        self.actor.action_flags = 0x1800404;
        let delta = self.actor.stage_position - self.actor.damage.position;
        let angle = wrap(crate::math::atan2(delta.x, delta.z));
        self.set_yaw(if front { angle } else { wrap(angle + PI) });
        self.actor.rebound_facing = if front {
            wrap(self.actor.rotation.y + PI)
        } else {
            self.actor.rotation.y
        };
        self.actor.command_speed = if front { -18.0 } else { 18.0 };
        self.knockdown.step = 0;
        self.air.acceleration = 0.0;
        self.damage_params(data, m, (motion, 21, 1, 0), timer)?;
        self.combo_count(m.combat.damage_owner(self.actor.damage.owner));
        self.actor.step = 1;
        m.start_clash_flash(&self.actor, 1, 1);
        self.effects.push(Effect::Fade { kind: 1, frames: 1 });
        Ok(())
    }

    fn crash_flight(&mut self, data: &Resources) -> Result<()> {
        if self.jump_end() {
            self.actor.position.y = self.actor.contact_position.y;
            if self.actor.motion == 54 {
                self.turn(PI);
            }
            self.change_motion(data, 60, 3)?;
            self.start_fixed_fall(5.0, 0.2);
            self.actor.step = 2;
            return Ok(());
        }
        if self.actor.action_flags2 & 0x400 != 0 {
            let normal = self.actor.wall_normal;
            let mut angle = between(normal.x, normal.z, 0.0);
            if self.actor.motion == 57 {
                angle = wrap(angle + PI);
            }
            if wrap(angle - self.actor.rotation.y).abs() < FRAC_PI_4 {
                self.set_yaw(angle);
                self.change_motion(data, self.knockdown.launched, 0)?;
                self.model.hold(true);
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x40) & !0x800000;
                self.air.speed = 0.0;
                self.actor.step = 10;
                return Ok(());
            }
        }
        self.add_movement(self.actor.rotation.y, self.actor.command_speed);
        self.actor.command_speed *= 0.98;
        if self.knockdown.step == 0 {
            self.air.acceleration -= 0.005;
            self.air.speed = 0.0;
            self.knockdown.step = 1;
        }
        if self.knockdown.step == 1 {
            self.air.acceleration *= 2.0;
            self.air.speed += self.air.acceleration;
            self.actor.movement.y = self.air.speed;
            if self.air.acceleration < -8.0 {
                self.knockdown.step = 2;
            }
        } else {
            self.air.acceleration += 0.4;
            self.actor.movement.y = self.air.acceleration;
        }
        if self.actor.movement.y > 0.0 {
            self.actor.action_flags2 |= 0x40;
        }
        Ok(())
    }

    fn wall_impact(&mut self, data: &Resources) -> Result<()> {
        let clip = data.resolve(self.selected_motion)?;
        let front = self.actor.motion == 55;
        if self.actor.step == 10 {
            let z = translation_z(clip, self.model.index);
            if (front && z < 0.0) || (!front && z > 0.0) {
                self.actor.step += 1;
            }
        }
        if self.model.frame > f32::from(clip.end) * 0.7 {
            self.actor.action_flags2 |= 0x800000;
        }
        if self.motion_end() {
            self.actor.command_speed = if front { 0.0 } else { 4.0 };
            self.air.speed = if front { 8.2 } else { 8.0 };
            self.actor.step += 1;
        }
        Ok(())
    }

    pub(in crate::player) fn crash(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => self.crash_start(data, m, timer)?,
            1 => self.crash_flight(data)?,
            2 | 3 => {
                if step == 2 {
                    if self.model.frame > f32::from(data.resolve(self.selected_motion)?.end) * 0.5 {
                        self.actor.action_flags2 |= 0x800000;
                    }
                    if !matches!(self.fixed_fall(), FallEnd::Ground) {
                        return Ok(());
                    }
                    self.end_fixed_fall();
                    self.knockdown.set_down(true);
                    self.set_yaw(self.actor.rotation.y);
                }
                self.actor.action_flags2 &= !0x800000;
                self.actor.action_flags = 0x810400;
                self.change_motion(data, self.knockdown.down, 0)?;
                self.knockdown.delay = if self.actor.control_type == 0 { 30 } else { 60 };
                self.actor.step = 4;
            }
            4 | 5 => {
                self.actor.step = 5;
                self.stand_up(data, stage, m, cutscene, timer)?;
            }
            10 | 11 => self.wall_impact(data)?,
            12 | 13 => {
                if step == 12 && !self.motion_end() {
                    self.actor.action_flags2 &= !0x80;
                    return Ok(());
                }
                self.actor.step = 13;
                if self.jump_end() {
                    self.actor.position.y = self.actor.contact_position.y;
                    self.set_yaw(self.actor.rotation.y);
                    self.change_motion(data, self.knockdown.landing, 0)?;
                    self.start_fixed_fall(5.0, 0.2);
                    self.actor.step = 14;
                } else {
                    self.air.speed += 0.1;
                    self.actor.movement.y = self.air.speed;
                    self.actor.command_speed *= 0.98;
                    self.add_movement(self.actor.rotation.y, -self.actor.command_speed);
                }
            }
            14 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.actor.step = 3;
            }
            _ => (),
        }
        Ok(())
    }
}
