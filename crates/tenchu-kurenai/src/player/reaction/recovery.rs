use super::{Mission, Player, Resources, Result, wrap};
use crate::{
    input::{R1, SQUARE},
    player::{jump::FallEnd, locomotion::direction_choice},
};
use std::f32::consts::FRAC_PI_2;

impl Player {
    fn dead_on_ground(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.actor;
        c.think(6);
        c.action_flags2 |= 0x800000;
        c.action_flags = 0x8000;
        c.flags |= 8;
        self.model.flags |= 0x100;
        let (motion, camera) = if self.knockdown.stand == 64 {
            (67, 39)
        } else {
            (68, 40)
        };
        self.change_motion(data, motion, 0)?;
        if self.actor.control_type == 0 {
            self.tech_camera(m, camera);
        }
        let c = &mut self.actor;
        c.damage.source = Some(c.id);
        c.damage.target = Some(c.id);
        c.action_flags2 |= 0x20;
        c.change_action(33);
        if c.action_flags2 & 0x400000 == 0 {
            self.voice(data, m, 20, timer);
            self.actor.action_flags2 |= 0x400000;
        }
        Ok(())
    }

    fn start_stand(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.end_fixed_fall();
        self.actor.action_flags &= !0x10000;
        self.model.hold(false);
        self.actor.action_flags2 |= 0x800000;
        self.change_motion(data, self.knockdown.stand, 0)?;
        self.model.hold(true);
        let c = &mut self.actor;
        c.status_delay = if self.knockdown.stand == 62 { 80 } else { 116 };
        c.time = if c.control_type == 0 { 3 } else { 4 };
        if c.flags & 0x8000 != 0 {
            c.flags |= 0x80000000;
        }
        if c.control_type == 0 {
            if self.input.level <= 1 {
                return Ok(());
            }
            c.rebound_facing = wrap(self.move_direction - c.rotation.y);
            self.action_facing = self.move_direction;
        } else {
            let Some(target) = m.combat.object(c.target) else {
                return Ok(());
            };
            let rate = *data
                .rates
                .stand
                .get(c.guard.mode as usize)
                .ok_or("Kurenai stand-up rate out of range")?;
            if m.random.integer(100, timer()) >= i32::from(rate) {
                return Ok(());
            }
            let delta = target.position - c.stage_position;
            let offset = [0.0, -FRAC_PI_2, FRAC_PI_2][m.random.integer(3, timer()) as usize];
            self.action_facing = wrap(wrap(crate::math::atan2(delta.x, delta.z)) + offset);
            c.rebound_facing = wrap(self.action_facing - c.rotation.y);
        }
        let motion = direction_choice(c.rebound_facing, [257, 258, 259, 260]);
        self.change_motion(data, motion, 4)?;
        self.model.hold(true);
        self.actor.command_speed = 20.0;
        self.actor.command_damping = 0.935;
        self.actor.flags |= 0x40;
        self.start_fixed_fall(7.0, 0.2);
        self.actor.time = 10;
        Ok(())
    }

    fn recovery_roll(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.actor.action_flags2 |= 0x800008;
        if self.model.index > 15 {
            self.actor.flags &= !0x40;
        }
        if self.model.index >= 32 {
            if self.actor.action_flags & 4 != 0 {
                if self.check_jump_attack(data, stage, m, timer) {
                    return Ok(());
                }
            } else if self.input.buttons.buffered & SQUARE != 0 {
                if !self.stealth_or_down(data, stage, m, timer) {
                    self.actor.action_flags &= !2;
                    self.actor.change_action(54);
                }
                return Ok(());
            }
        }
        match self.fixed_fall() {
            FallEnd::Ground => {
                self.end_fixed_fall();
                self.actor.action_flags2 |= 0x10;
                if self.actor.control_type != 0 {
                    self.actor.time = 4;
                } else if self.input.buttons.held & R1 != 0 {
                    self.actor.damage.invulnerable = 20;
                    self.actor.action_flags2 &= !0x800000;
                    self.change_motion(data, 106, 0)?;
                    self.actor.change_action(8);
                } else {
                    self.actor.time = 3;
                }
            }
            FallEnd::Air => self.actor.change_action(25),
            FallEnd::Playing => {
                if self.model.frame > f32::from(data.resolve(self.selected_motion)?.end) * 0.5 {
                    self.actor.action_flags2 &= !0x10;
                }
                let scale = if self.actor.action_flags & 4 != 0 {
                    0.3
                } else {
                    1.0
                };
                self.add_movement(self.action_facing, self.actor.command_speed * scale);
                self.actor.command_speed *= self.actor.command_damping;
            }
        }
        Ok(())
    }

    fn finish_stand(&mut self, data: &Resources, m: &mut Mission, cutscene: u32) -> Result<()> {
        let player = self.actor.time == 3;
        if player {
            if self.model.index > i32::from(self.actor.status_delay)
                && self.input.buttons.buffered & SQUARE != 0
            {
                self.actor.action_flags = (self.actor.action_flags | 2) & !0x400;
                if self.input.level > 0 {
                    self.set_yaw(self.move_direction);
                }
                self.actor.change_action(51);
                return Ok(());
            }
        } else if self.actor.flags & 0x80000000 != 0
            && let Some(target) = m.combat.object(self.actor.target)
        {
            let v = self.actor.position - target.position;
            let diff = wrap(crate::math::atan2(v.x, v.z)) - self.actor.rotation.y;
            if cutscene & 4 != 0 || diff.abs() < 3.054326 {
                self.turn(wrap(diff) * 0.1);
            }
        }
        if self.motion_end() {
            self.actor.action_flags2 &= !0x800000;
            if player {
                self.actor.action_flags &= !0x800400;
                self.actor.flags |= 8;
            } else {
                self.actor.action_flags &= !0x400;
                m.injured(data, &mut self.actor)?;
                self.actor.damage.successive = 0;
            }
            self.return_neutral(data, 22)?;
            if self.actor.damage.repeated_item_hits >= 3 {
                self.actor.damage.invulnerable = 60;
            }
            self.actor.damage.repeated_item_hits = 0;
            self.actor.damage.successive = 0;
            self.offset_prohibition = 60;
            self.offset_state = 0;
            if !player {
                self.actor.guard.boost = 50;
            }
        }
        Ok(())
    }

    pub(super) fn stand_up(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.time == 0 {
            self.start_fixed_fall(10.0, 0.2);
            self.actor.action_flags2 |= 0x10;
            if self.actor.life < 1.0 {
                return self.dead_on_ground(data, m, timer);
            }
            self.actor.action_flags = 0x810400;
            if self.knockdown.delay >= 0 {
                self.actor.status_delay = self.knockdown.delay;
                self.knockdown.delay = -1;
            }
            self.actor.time = 1;
        }
        if self.actor.time == 1 {
            self.actor.time = 2;
        }
        match self.actor.time {
            2 => {
                if matches!(self.fixed_fall(), FallEnd::Ground) {
                    self.actor.status_delay = self.actor.status_delay.wrapping_sub(1);
                    if self.actor.status_delay < 1 {
                        self.start_stand(data, m, timer)?;
                    }
                }
            }
            3 | 4 => self.finish_stand(data, m, cutscene)?,
            10 => self.recovery_roll(data, stage, m, timer)?,
            _ => (),
        }
        Ok(())
    }
}
