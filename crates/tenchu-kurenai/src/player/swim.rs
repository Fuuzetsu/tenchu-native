use super::{
    Control, Player, Resources,
    locomotion::{Turn, direction_choice},
};
use crate::{
    Stage,
    input::{CROSS, L1, R1, R2},
    math::wrap,
    mission::Mission,
};
use std::f32::consts::{FRAC_PI_4, PI};
use tenchu_assets::Result;

#[derive(Default, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Swim {
    #[default]
    Idle,
    Stroke,
    Lock,
}

impl Player {
    pub(super) fn swimming_check(&mut self, data: &Resources, stage: &Stage) -> Result<bool> {
        let c = &mut self.actor;
        if c.action == 0xe {
            return Ok(false);
        }
        if matches!(c.action, 0x5b | 0x5c) || c.action_flags & 0x20000000 != 0 {
            if c.motion == 0xc3 && !c.deep_water(stage) {
                c.change_action(0xe);
                return Ok(true);
            }
            return Ok(false);
        }
        if !c.deep_water(stage) {
            return Ok(false);
        }
        if c.life < 1.0 {
            c.change_action(0x5e);
            return Ok(true);
        }
        let motion = if matches!(c.motion, 0x6b..=0x73 | 3..=6) {
            c.action_flags &= !4;
            0xcb
        } else {
            if c.action_flags & 4 != 0 {
                if c.action_flags2 & 0xc0 != 0xc0 {
                    return Ok(false);
                }
                c.action_flags &= !4;
            }
            0xcc
        };
        self.change_motion(data, motion, 0)?;
        self.actor.change_action(0x5b);
        Ok(true)
    }

    fn swim_mode(&mut self, data: &Resources) -> Result<()> {
        self.swim_speed = self.input.level;
        let fast = self.swim_speed == 2;
        self.move_speed = if fast { 5.0 } else { 2.0 };
        self.change_motion(data, if fast { 0xc3 } else { 0xc4 }, 4)
    }

    fn swim_turn(&mut self, data: &Resources, align: bool) {
        let delta = wrap(self.action_facing - self.actor.rotation.y);
        let limit = data.character(&self.actor).turn;
        if delta.abs() < limit {
            self.actor.step = 3;
            if align {
                self.set_facing_aligned(true);
            }
        }
        self.turn(delta.clamp(-limit, limit));
    }

    fn swim_stroke(&mut self, data: &Resources) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.action_flags2 &= !0xc0;
            self.actor.action_flags = 0x20000000;
            self.swim_delay = 100;
            self.set_facing_aligned(false);
            self.swim_mode(data)?;
            self.model.hold(false);
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            self.action_facing = self.move_direction;
            self.actor.step = 2;
        }
        if self.actor.step == 2 {
            self.swim_turn(data, true);
        } else if self.actor.step == 3 && self.input.buttons.buffered & CROSS != 0 {
            self.actor.change_action(0x5f);
        } else {
            if self.actor.step == 3 {
                if self.input.level == 0 || self.input.buttons.held & R1 != 0 {
                    self.actor.change_action(0x5b);
                    return Ok(());
                }
                self.action_facing = self.move_direction;
            }
            if self.swim_speed == self.input.level {
                self.swim_delay = 0;
            } else {
                if self.input.level != 2 {
                    self.swim_delay = self.swim_delay.wrapping_add(1);
                }
                if self.input.level == 2 || self.swim_delay > 6 {
                    self.swim_mode(data)?;
                }
            }
            self.swim_turn(data, false);
            self.add_movement(self.actor.rotation.y, self.move_speed);
        }
        if self.input.buttons.held & R2 != 0 {
            self.actor.swim = Swim::Lock;
            self.actor.step = 0;
        }
        Ok(())
    }

    fn swim_lock(&mut self, data: &Resources) -> Result<()> {
        if self.input.level == 0 || self.input.buttons.held & R1 != 0 {
            self.actor.change_action(0x5b);
            return Ok(());
        }
        if self.actor.step == 0 {
            self.actor.action_flags = 0x20000000;
            self.actor.think(0);
            self.model.hold(false);
            self.previous_target = None;
            self.swim_speed = 2;
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            let target = self.lock_target.map(|t| t.id);
            let changed = target.is_some() && target != self.previous_target;
            self.previous_target = target;
            if changed {
                self.change_motion(data, 0xc5, 4)?;
                self.actor.step = 2;
            } else {
                self.action_facing = self.move_direction;
                let motion = direction_choice(
                    wrap(self.action_facing - self.actor.rotation.y),
                    [0xc4, 0xc5, 0xc6, 0xc7],
                );
                self.camera_action = 1;
                self.move_speed = 2.0;
                if self.actor.motion != motion {
                    self.change_motion(data, motion, 4)?;
                }
                if self.turn_to(0.017453292) == Turn::Untargeted {
                    self.manual_turn();
                }
                self.add_movement(self.action_facing, self.move_speed);
            }
        } else if self.actor.step == 2 && self.turn_to(0.41887903) != Turn::Turning {
            self.actor.step = 1;
        }
        if self.input.buttons.buffered & CROSS != 0 {
            self.actor.change_action(0x5f);
        } else if self.input.buttons.held & R2 == 0 {
            self.actor.swim = Swim::Stroke;
            self.actor.step = 0;
        }
        Ok(())
    }

    pub(super) fn swim_exit(&mut self, data: &Resources) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.action_flags = 0;
            self.change_motion(data, 0xcd, 4)?;
            self.model.hold(true);
            self.actor.step = 1;
        } else if self.motion_end() {
            self.neutral_motion(data, 4, 4)?;
        }
        Ok(())
    }

    pub(super) fn swim(
        &mut self,
        data: &Resources,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let held = self.input.buttons.held;
        let jump = self.input.buttons.buffered & CROSS != 0;
        let locked = held & R2 != 0;
        let stroke = if locked { Swim::Lock } else { Swim::Stroke };
        if self.actor.action == 0x5c && self.actor.swim == Swim::Idle {
            self.actor.swim = stroke;
            self.actor.step = 0;
        }
        match self.actor.swim {
            Swim::Stroke => return self.swim_stroke(data),
            Swim::Lock => return self.swim_lock(data),
            Swim::Idle => (),
        }
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(6);
                self.actor.think(6);
                self.actor.action_flags2 = (self.actor.action_flags2 | 8) & !0x128000b0;
                self.actor.flags &= !0x40;
                self.camera_action = 0;
                self.actor.damage.repeated_item_hits = 0;
                self.actor.damage.successive = 0;
                self.actor.step = 1;
                if self.actor.action_flags & 0x20000000 != 0 {
                    self.change_motion(data, 0xc5, 4)?;
                    self.model.hold(false);
                    self.actor.step = 2;
                }
                self.actor.action_flags = 0x20000000;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0xc5, 0)?;
                self.model.hold(false);
                self.actor.step = 2;
            }
            2 | 3 => {
                if step == 2 {
                    self.actor.action_flags = 0x20000000;
                }
                if jump {
                    self.actor.change_action(0x5f);
                } else if self.try_item(data, m, timer)? {
                    return Ok(());
                } else if held & R1 != 0 {
                    self.camera_action = 0;
                    self.change_motion(data, 0xc8, 4)?;
                    m.items.snorkel(self.actor.id)?;
                    self.actor.step = 4;
                } else if self.input.level > 0 && held & L1 == 0 {
                    self.actor.swim = stroke;
                    self.actor.step = 0;
                } else if locked && !control.view.direct {
                    self.manual_turn();
                }
            }
            4 => {
                self.actor.action_flags |= 0x180000000000;
                if jump {
                    self.actor.action_flags = 0x20000000;
                    self.actor.change_action(0x60);
                    return Ok(());
                }
                if held & R1 == 0 {
                    self.change_motion(data, 0xc5, 4)?;
                    self.actor.step = 2;
                    return Ok(());
                }
                if self.input.level > 0 {
                    let angle = wrap(self.previous_stick - PI);
                    if (-3.0 * FRAC_PI_4..=-FRAC_PI_4).contains(&angle) {
                        self.turn(0.02617994);
                    } else if (FRAC_PI_4..=3.0 * FRAC_PI_4).contains(&angle) {
                        self.turn(-0.02617994);
                    }
                }
                if locked && !control.view.direct {
                    self.manual_turn();
                }
            }
            _ => (),
        }
        Ok(())
    }
}
