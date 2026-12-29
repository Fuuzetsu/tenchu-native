mod evasion;
use super::{Control, Player, Resources, Target};
use crate::{
    input::{CIRCLE, CROSS, L1, R1, R2, SQUARE},
    math::wrap,
    mission::Mission,
};
use std::f32::consts::{FRAC_PI_4, PI};
use tenchu_assets::{Result, kurenai::sequence::Event};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Turn {
    Untargeted,
    Turning,
    Aligned,
}

pub(super) fn direction_choice(angle: f32, [front, back, left, right]: [i32; 4]) -> i32 {
    if -FRAC_PI_4 < angle && angle < FRAC_PI_4 {
        front
    } else if (FRAC_PI_4..3.0 * FRAC_PI_4).contains(&angle) {
        right
    } else if -3.0 * FRAC_PI_4 < angle && angle <= -FRAC_PI_4 {
        left
    } else {
        back
    }
}

impl Player {
    pub(super) fn turn_to(&mut self, target: Option<Target>, limit: f32) -> Turn {
        let Some(target) = target.filter(|_| self.input.buttons.held & R2 != 0) else {
            return Turn::Untargeted;
        };
        let offset = target.position - self.actor.stage_position;
        let absolute = wrap(offset.x.atan2(offset.z));
        let delta = wrap((absolute - self.actor.rotation.y) - PI);
        self.turn(delta.clamp(-limit, limit));
        if delta.abs() <= limit {
            Turn::Aligned
        } else {
            Turn::Turning
        }
    }

    pub(super) fn return_neutral(&mut self, data: &Resources, transition: usize) -> Result<()> {
        self.actor.flags |= 0x30000;
        let blends = if self.lance_blends {
            data.definition.lance_blends[transition]
        } else {
            data.character(&self.actor).neutral_blends[transition]
        };
        self.neutral_motion(data, blends[0].into(), blends[1].into())
    }

    pub(super) fn neutral_motion(
        &mut self,
        data: &Resources,
        crouch: i16,
        standing: i16,
    ) -> Result<()> {
        if self.actor.flags & 0x8000 != 0 {
            self.actor.change_action(1);
            self.change_motion(data, 0, standing)
        } else {
            self.actor.change_action(5);
            self.change_motion(data, 8, crouch)
        }
    }

    pub(super) fn crouch(&mut self, data: &Resources) -> Result<()> {
        self.change_motion(data, 0x6a, 4)?;
        self.actor.change_action(8);
        Ok(())
    }

    pub(super) fn guard(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(6);
            self.events.push(Event::AnimateShape {
                channel: 1,
                animation: 3,
            });
            self.camera_action = 0;
            self.actor.action_flags2 |= 8;
            self.actor.action_flags = 0;
            self.change_motion(data, 0x12, 4)?;
            self.model.hold(true);
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            self.actor.step = 2;
        }
        if self.actor.step == 2 && self.input.buttons.held & CIRCLE == 0 {
            return self.neutral_motion(data, 6, 6);
        }
        if self.input.buttons.held & R1 != 0 && !self.try_attach(stage, control, false) {
            self.crouch(data)?;
        } else {
            self.turn_to(control.lock_target, 0.41887903);
        }
        Ok(())
    }

    pub(crate) fn clear_state(&mut self) {
        self.actor.action_flags2 &= !0x128000b8;
        self.actor.flags = (self.actor.flags & !0x40) | 0x400;
        if !matches!(self.camera_action, 0x25 | 0x26) {
            self.camera_action = 0;
        }
        if self.actor.rotation.x != 0.0 {
            self.actor.rotation.x = 0.0;
            self.actor.action_flags2 |= 0x800;
        }
    }

    pub(super) fn manual_turn(&mut self) -> Option<i32> {
        match self.input.axes[0] {
            0 => {
                self.turn(-0.02617994);
                Some(6)
            }
            7.. => {
                self.turn(0.02617994);
                Some(5)
            }
            _ => None,
        }
    }

    pub(super) fn neutral(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.clear_state();
            self.actor.action_flags = 0;
            self.events.extend([
                Event::AnimateShape {
                    channel: 0,
                    animation: i16::from(control.precaution >= 17),
                },
                Event::AnimateShape {
                    channel: 1,
                    animation: 2,
                },
                Event::Shape {
                    channel: 2,
                    target: 0,
                    blend: 1,
                },
                Event::Shape {
                    channel: 3,
                    target: 0,
                    blend: 1,
                },
            ]);
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            if self.model.blending() {
                return Ok(());
            }
            self.model.hold(false);
            self.actor.step = 2;
        }
        match self.actor.step {
            2 => {
                self.actor.action_flags = 0;
                if control.view.direct || control.game_flags & 1 != 0 {
                    self.actor.time = 0;
                } else {
                    let old = self.actor.time;
                    self.actor.time = old.wrapping_add(1);
                    if old > 720 {
                        self.change_motion(data, 0xe, 8)?;
                        self.actor.step = 3;
                    }
                }
            }
            3 => {
                if self.motion_end() || control.view.direct {
                    self.change_motion(data, 0, 8)?;
                    self.actor.step = 2;
                    self.actor.time = 0;
                }
            }
            _ => self.actor.step = 0,
        }
        let held = self.input.buttons.held;
        let down = self.input.buttons.buffered;
        if self.try_grab(data, stage, m, timer)? {
            return Ok(());
        }
        if held & CIRCLE != 0 && data.definition.actions[0] {
            self.actor.change_action(0);
            return Ok(());
        }
        if held & R1 != 0 {
            if self.try_attach(stage, control, false) {
                return Ok(());
            }
            return self.crouch(data);
        }
        if self.try_item(data)? {
            return Ok(());
        }
        let moving = self.input.level > 0 && held & L1 == 0;
        if held & R2 != 0 {
            if moving && held & CROSS != 0 {
                self.actor.change_action(0xb);
                return Ok(());
            } else if !moving && down & CROSS != 0 {
                self.actor.change_action(0x15);
                return Ok(());
            }
        } else if down & CROSS != 0 {
            if moving {
                self.set_yaw(self.move_direction);
                self.actor.change_action(0x14);
            } else {
                self.actor.change_action(0x13);
            }
            return Ok(());
        }
        if down & SQUARE != 0 {
            if self.stealth_or_down(data, stage, m, timer) {
                return Ok(());
            }
            if held & R2 == 0 && self.input.level > 0 {
                self.set_yaw(self.move_direction);
            }
            self.actor.change_action(0x33);
            return Ok(());
        }
        if moving {
            self.actor.change_action(if held & R2 != 0 { 2 } else { 3 });
        } else if self.turn_to(control.lock_target, 0.41887903) == Turn::Untargeted {
            let mut motion = if self.actor.motion == 0xe { 0xe } else { 0 };
            if held & R2 != 0
                && !control.view.direct
                && let Some(turn) = self.manual_turn()
            {
                motion = turn;
            }
            if self.actor.motion != motion {
                self.change_motion(data, motion, 8)?;
            }
        }
        Ok(())
    }

    fn run_keys(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
        locked: bool,
    ) -> Result<()> {
        let held = self.input.buttons.held;
        let down = self.input.buttons.buffered;
        if self.try_grab(data, stage, m, timer)? {
            return Ok(());
        }
        if held & CIRCLE != 0 && data.definition.actions[0] {
            self.actor.change_action(0);
        } else if held & R1 != 0 {
            if down & SQUARE != 0 {
                if self.stealth_or_down(data, stage, m, timer) {
                    return Ok(());
                }
                self.actor.change_action(0x36);
            } else if !self.try_attach(stage, control, false) {
                self.crouch(data)?;
            }
        } else if self.try_item(data)? {
            return Ok(());
        } else if down & SQUARE != 0 {
            if self.stealth_or_down(data, stage, m, timer) {
                return Ok(());
            }
            if !locked && held & R2 == 0 && self.input.level > 0 {
                self.set_yaw(self.move_direction);
            }
            self.actor.change_action(0x33);
        } else if down & CROSS != 0 {
            if locked {
                self.actor.change_action(0xb);
            } else {
                if self.input.level > 0 {
                    self.set_yaw(self.move_direction);
                }
                self.actor.change_action(0x14);
            }
        } else if locked != (held & R2 != 0) {
            self.actor.change_action(if locked { 3 } else { 2 });
        }
        Ok(())
    }

    fn run_mode(&mut self, data: &Resources) -> Result<()> {
        self.move_mode = self.input.level;
        let motion = if self.move_mode == 2 {
            self.move_speed = data.definition.run;
            self.camera_action = 2;
            1
        } else {
            self.move_speed = data.definition.walk;
            self.camera_action = 1;
            3
        };
        self.change_motion(data, motion, 4)
    }

    pub(super) fn run(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(0);
            self.blend_frames = 100;
            self.aligned = false;
            self.run_mode(data)?;
            self.model.hold(false);
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            self.action_facing = self.move_direction;
            self.actor.step = 2;
        }
        if self.actor.step == 3 {
            if self.input.level == 0 {
                return self.return_neutral(data, 0);
            }
            self.action_facing = self.move_direction;
        }
        let moving = matches!(self.actor.step, 3 | 4);
        if moving {
            if self.move_mode == self.input.level {
                self.blend_frames = 0;
            } else if self.input.level == 2 {
                self.run_mode(data)?;
            } else {
                self.blend_frames = self.blend_frames.wrapping_add(1);
                if self.blend_frames > 6 {
                    self.run_mode(data)?;
                }
            }
        }
        let limit = data.definition.turn;
        let difference = wrap(self.action_facing - self.actor.rotation.y);
        if difference > -limit && difference < limit {
            if !moving {
                self.aligned = true;
            }
            self.actor.step = 3;
        }
        self.turn(difference.clamp(-limit, limit));
        if moving {
            self.add_movement(self.actor.rotation.y, self.move_speed);
        }
        self.run_keys(data, stage, control, m, timer, false)
    }

    pub(super) fn lock_run(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.input.level == 0 {
            return self.return_neutral(data, 0);
        }
        if self.actor.step == 0 {
            self.actor.think(0);
            self.previous_target = None;
            self.move_mode = 2;
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            let target = control.lock_target.map(|t| t.id);
            if target.is_some() && target != self.previous_target {
                self.change_motion(data, 4, 4)?;
                self.previous_target = target;
                self.actor.step = 2;
            } else {
                self.previous_target = target;
                self.action_facing = self.move_direction;
                let delta = wrap(self.move_direction - self.actor.rotation.y);
                let def = &data.definition;
                let (motion, speed) = if -FRAC_PI_4 < delta && delta < FRAC_PI_4 {
                    (3, def.walk)
                } else if (FRAC_PI_4..3.0 * FRAC_PI_4).contains(&delta) {
                    (5, def.strafe)
                } else if -3.0 * FRAC_PI_4 < delta && delta <= -FRAC_PI_4 {
                    (6, def.strafe)
                } else {
                    (4, def.backpedal)
                };
                self.camera_action = 1;
                self.move_speed = speed;
                if self.actor.motion != motion {
                    self.change_motion(data, motion, 4)?;
                }
                if self.turn_to(control.lock_target, 0.017453292) == Turn::Untargeted {
                    self.manual_turn();
                }
                self.add_movement(self.action_facing, self.move_speed);
            }
        } else if self.actor.step == 2
            && self.turn_to(control.lock_target, 0.41887903) != Turn::Turning
        {
            self.actor.step = 1;
        }
        self.run_keys(data, stage, control, m, timer, true)
    }
}
