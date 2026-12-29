use super::{Control, Player, Resources, Turn};
use crate::{
    input::{CROSS, R1, R2, SQUARE},
    math::wrap,
    mission::Mission,
    player::jump::FallEnd,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, PI};
use tenchu_assets::Result;

fn step_motion(angle: f32) -> i32 {
    super::direction_choice(angle, [0x65, 0x66, 0x67, 0x68])
}

fn roll_action(angle: f32) -> i32 {
    if (-FRAC_PI_4..=FRAC_PI_4).contains(&angle) {
        0xf
    } else if angle > FRAC_PI_4 && angle <= 3.0 * FRAC_PI_4 {
        0x12
    } else if (-3.0 * FRAC_PI_4..-FRAC_PI_4).contains(&angle) {
        0x11
    } else {
        0x10
    }
}

impl Player {
    pub(in crate::player) fn step(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(0);
            self.actor.action_flags2 |= 8;
            self.action_facing = self.move_direction;
            if control.lock_target.is_some() {
                self.change_motion(data, 4, 4)?;
                self.actor.step = 3;
                return Ok(());
            }
            self.camera_action = 0;
            self.offset_prohibition = 10;
            self.offset_state = 0;
            self.actor.step = 1;
        }
        if self.actor.step == 3 {
            if self.turn_to(control.lock_target, PI / 7.5) != Turn::Turning {
                self.actor.step = 1;
            }
            return Ok(());
        }
        if self.actor.step == 1 {
            self.relative_heading = wrap(self.action_facing - self.actor.rotation.y);
            self.move_speed = 12.0;
            self.blend_frames = 1;
            self.change_motion(data, step_motion(self.relative_heading), 4)?;
            self.model.hold(true);
            self.actor.step = 2;
        }
        self.turn_to(control.lock_target, PI / 30.0);
        let down = self.input.buttons.buffered;
        let held = self.input.buttons.held;
        if self.motion_event < 0
            && down & SQUARE != 0
            && self.actor.control_type == 0
            && self.start_stealth(data, stage, m, timer)
        {
            return Ok(());
        }
        if self.model.index >= 23 {
            self.actor.action_flags2 &= !8;
            if self.try_grab(data, stage, m, timer)? {
                return Ok(());
            }
            if held & R1 != 0 {
                return self.crouch(data);
            }
            if down & SQUARE != 0 {
                if self.stealth_or_down(data, stage, m, timer) {
                    return Ok(());
                }
                self.actor.change_action(0x33);
                return Ok(());
            }
            if down & CROSS != 0 {
                let moving = self.input.level > 0;
                if held & R2 != 0 {
                    self.actor.change_action(if moving { 0xb } else { 0x15 });
                } else {
                    if moving {
                        self.set_yaw(self.move_direction);
                    }
                    self.actor.change_action(if moving { 0x14 } else { 0x13 });
                }
                return Ok(());
            }
        }
        if self.model.index < 25 {
            self.add_movement(
                wrap(self.relative_heading + self.actor.rotation.y),
                self.move_speed,
            );
            self.move_speed *= 0.96;
        }
        if self.actor.motion == 0x65 && down & SQUARE != 0 && data.definition.actions[0x34] {
            self.actor.change_action(0x34);
        } else if self.motion_end() {
            self.return_neutral(data, self.blend_frames as usize)?;
        }
        Ok(())
    }

    pub(in crate::player) fn squat_idle(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.end_fixed_fall();
            self.camera_action = 3;
            self.model.hold(false);
            self.actor.action_flags = 2;
            self.actor.action_flags2 &= !8;
            self.actor.step = 1;
        }
        let down = self.input.buttons.buffered;
        if self.input.buttons.held & R1 == 0 {
            return self.neutral_motion(data, 4, 4);
        }
        if self.try_item(data)? {
            return Ok(());
        }
        if down & SQUARE != 0 {
            if self.stealth_or_down(data, stage, m, timer) {
                return Ok(());
            }
            self.actor.change_action(0x36);
        } else if self.input.level > 0 {
            self.actor.change_action(9);
        } else if down & CROSS != 0 {
            self.actor.change_action(0x3e);
        } else if self.try_carry(stage, m) {
            return Ok(());
        } else if !self.crouch_skill(false)
            && self.turn_to(control.lock_target, 0.41887903) == Turn::Untargeted
        {
            let motion = if !control.view.direct && self.manual_turn().is_some() {
                0x6c
            } else {
                0x6a
            };
            if self.actor.motion != motion {
                self.change_motion(data, motion, 8)?;
            }
        }
        Ok(())
    }

    pub(in crate::player) fn squat_move(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.input.level == 0 {
            return self.crouch(data);
        }
        if self.actor.step == 0 {
            self.actor.action_flags = 2;
            self.model.hold(false);
            self.crawl.check = 0;
            self.actor.step = 1;
        }
        if self.turn_to(control.lock_target, 0.10471976) == Turn::Untargeted {
            self.manual_turn();
        }
        let stick = wrap(self.previous_stick - PI).abs();
        self.camera_action = 3;
        let left = self.previous_stick < 0.0;
        let held = self.input.buttons.held;
        let mut corridor = false;
        let motion = if stick < FRAC_PI_6 {
            self.add_movement(self.actor.rotation.y, 2.2);
            if self.enter_crawl(stage, control) {
                self.actor.action_flags2 &= !0x80000000;
                self.actor.change_action(10);
                return Ok(());
            }
            corridor = self.crawl.check == 2;
            0x6b
        } else if stick < 1.9198622 || (stick < 2.6179938 && held & R2 != 0) {
            let angle = wrap(self.actor.rotation.y + if left { -FRAC_PI_2 } else { FRAC_PI_2 });
            if self.model.index < 50 {
                self.add_movement(angle, 0.5 * (0.10471976 * self.model.index as f32));
            }
            if left { 0x6d } else { 0x6e }
        } else if stick < 2.6179938 {
            self.turn(if left { -0.02617994 } else { 0.02617994 });
            0x6c
        } else {
            self.add_movement(self.actor.rotation.y, -1.5);
            0x6c
        };
        if self.actor.motion != motion {
            self.change_motion(data, motion, 8)?;
        }
        if held & R1 == 0 {
            return self.neutral_motion(data, 4, 4);
        }
        if self.input.buttons.buffered & CROSS != 0 {
            self.actor.change_action(roll_action(wrap(
                self.move_direction - self.actor.rotation.y,
            )));
        } else if self.try_item(data)? {
            return Ok(());
        } else if self.input.buttons.buffered & SQUARE != 0 {
            if self.stealth_or_down(data, stage, m, timer) {
                return Ok(());
            }
            self.actor.action_flags &= !2;
            self.actor.change_action(0x36);
        } else if self.try_carry(stage, m) {
            return Ok(());
        } else if !self.crouch_skill(true) && !corridor && self.actor.motion != 0x6c {
            self.try_attach(stage, control, true);
        }
        Ok(())
    }

    pub(in crate::player) fn squat_turn(&mut self, data: &Resources) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.action_flags &= !8;
            self.actor.action_flags2 |= 8;
            self.change_motion(data, 0x73, 4)?;
            self.start_fixed_fall(6.0, 0.2);
            self.actor.step = 1;
        } else {
            match self.fixed_fall() {
                FallEnd::Ground => {
                    self.change_motion(data, 0x6a, 0)?;
                    self.actor.change_action(8);
                    self.actor.action_flags2 |= 0x10;
                }
                FallEnd::Air => self.actor.change_action(0x19),
                FallEnd::Playing => (),
            }
        }
        Ok(())
    }
}

impl Player {
    pub(in crate::player) fn roll(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            let index = if self.actor.action == 0x38 {
                0
            } else {
                (self.actor.action - 0xf) as usize
            };
            self.action_facing = [0.0, -PI, -FRAC_PI_2, FRAC_PI_2][index];
            if self.actor.action_flags & 8 != 0 {
                self.set_yaw(wrap(PI + control.view.yaw));
                self.actor.action_flags &= !8;
                return Ok(());
            }
            self.actor.think(6);
            self.actor.action_flags |= 2;
            self.actor.action_flags2 |= 8;
            self.change_motion(data, 0x6f + index as i32, 1)?;
            self.action_facing = wrap(self.model.angles.y + self.action_facing);
            self.actor.command_speed = 15.5;
            self.actor.command_damping = 0.935;
            self.start_fixed_fall(7.0, 0.2);
            self.actor.step = 1;
        } else if !(self.motion_event < 0
            && self.actor.action_flags & 4 != 0
            && self.check_jump_attack(data, stage, m, timer))
        {
            if self.motion_event < 0
                && self.actor.action_flags & 4 == 0
                && self.input.buttons.buffered & SQUARE != 0
                && self.actor.control_type == 0
                && self.start_stealth(data, stage, m, timer)
            {
                return Ok(());
            }
            match self.fixed_fall() {
                FallEnd::Ground => {
                    self.end_fixed_fall();
                    self.actor.action_flags2 |= 0x10;
                    if self.actor.control_type != 0 {
                        self.actor.action_flags &= !2;
                        self.actor.change_action(0x36);
                        return Ok(());
                    }
                    if self.input.buttons.held & R1 != 0
                        && self.actor.action != 0x10
                        && self.try_attach(stage, control, true)
                    {
                        return Ok(());
                    }
                    self.change_motion(data, 0x6a, 0)?;
                    self.actor.change_action(8);
                    return Ok(());
                }
                FallEnd::Air => {
                    self.actor.change_action(0x19);
                    return Ok(());
                }
                FallEnd::Playing => (),
            }
        }
        if self.model.frame > 0.5 * f32::from(data.resolve(self.selected_motion)?.end) {
            self.actor.action_flags2 &= !0x10;
        }
        let speed = if self.actor.action_flags & 4 != 0 {
            self.actor.command_speed * 0.3
        } else {
            self.actor.command_speed
        };
        self.add_movement(self.action_facing, speed);
        self.actor.command_speed *= self.actor.command_damping;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_and_rolls_disagree_on_both_diagonal_boundaries() {
        for (angle, step, roll) in [
            (FRAC_PI_4, 0x68, 0xf),
            (-FRAC_PI_4, 0x67, 0xf),
            (3.0 * FRAC_PI_4, 0x66, 0x12),
            (-3.0 * FRAC_PI_4, 0x66, 0x11),
        ] {
            assert_eq!((step_motion(angle), roll_action(angle)), (step, roll));
        }
    }
}
