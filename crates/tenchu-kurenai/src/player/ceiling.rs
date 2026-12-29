use super::{Player, Resources};
use crate::{input::R1, math::wrap, mission::Mission};
use std::f32::consts::{FRAC_PI_4, PI};
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Warning {
    step: u8,
    remaining: i16,
    strength: i16,
}

impl Player {
    pub(super) fn start_climb_warning(&mut self, drain: i16) {
        self.warning.remaining = (self.climb_stamina / drain - 360).max(0);
        self.warning.step = 0;
    }

    pub(super) fn climb_warning(&mut self, mission: &mut Mission) {
        if self.warning.step == 0 {
            self.warning.strength = 50;
            self.warning.step = 1;
        }
        if self.warning.step == 1 {
            self.warning.remaining -= 1;
            if self.warning.remaining >= 0 {
                return;
            }
            self.warning.step = 2;
        }
        if self.warning.step == 2 {
            self.warning.remaining = 30;
            self.vibrate(
                mission,
                crate::input::Pulse::Grip,
                0,
                self.warning.strength,
                30,
            );
            self.warning.strength += 15;
            self.warning.step = 3;
        }
        if self.warning.step == 3 {
            self.quake_requests += 1;
            self.warning.remaining -= 1;
            if self.warning.remaining >= 0 {
                return;
            }
            self.warning.remaining = 30;
            self.vibrate(
                mission,
                crate::input::Pulse::Grip,
                0,
                self.warning.strength,
                30,
            );
            self.warning.step = 4;
        }
        if self.warning.step == 4 {
            self.quake_requests += 1;
            self.warning.remaining -= 1;
            if self.warning.remaining < 0 {
                self.warning.step = 2;
            }
        }
    }

    fn ceiling_position(&mut self) {
        self.actor.position.y = self.actor.ledge.anchor.y;
        self.model.set_position(self.actor.position);
    }

    fn ceiling_turn(&mut self) {
        let mut turn = match self.input.axes[0] {
            0 => -1,
            7.. => 1,
            _ => 0,
        };
        if self.input.level > 0 {
            let angle = wrap(self.previous_stick - PI);
            if (-3.0 * FRAC_PI_4..=-FRAC_PI_4).contains(&angle) {
                turn = 1;
            } else if (FRAC_PI_4..=3.0 * FRAC_PI_4).contains(&angle) {
                turn = -1;
            }
        }
        if turn != 0 {
            self.turn(0.02617994 * turn as f32);
        }
    }

    pub(super) fn ceiling(
        &mut self,
        data: &Resources,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.step {
            0 => {
                self.camera_dummy_height = Some(self.actor.ledge.anchor.y);
                self.actor.rotation.x = 0.0;
                self.actor.action_flags2 |= 0x800;
                self.actor.action_flags = 0x80000004;
                self.ceiling_position();
                self.select_motion(data, 0xdb, 0, false)?;
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x10) & !0x1c0;
                self.model.hold(true);
                self.air.steer_delay = 5;
                self.start_climb_warning(self.air.steer_delay);
                self.camera_action = 15;
                self.actor.step = 1;
            }
            1 => {
                if self.motion_end() {
                    self.ceiling_position();
                    self.set_yaw(self.model.rotation.y);
                    self.select_motion(data, 0xdd, 0, false)?;
                    self.camera_action = 16;
                    self.actor.step = 2;
                }
            }
            2 => {
                self.ceiling_turn();
                if self.actor.motion != 0xdd || self.motion_end() {
                    self.ceiling_position();
                    self.select_motion(data, 0xdd, 8, false)?;
                    self.model.hold(true);
                }
            }
            20 => {
                self.camera_dummy_height = Some(50.0 + self.model.translation.y);
                if self.motion_end() {
                    self.actor.action_flags2 = (self.actor.action_flags2 | 0x40) & !0x800000;
                    self.actor.change_action(0x19);
                    self.camera_action = 6;
                }
                return Ok(());
            }
            _ => (),
        }
        self.climb_stamina -= self.air.steer_delay;
        if (self.input.buttons.held & R1 == 0 && self.actor.step > 1) || self.climb_stamina < 0 {
            self.ceiling_position();
            self.select_motion(data, 0xdc, 0, false)?;
            self.camera_action = 17;
            self.model.hold(true);
            self.actor.action_flags2 |= 0x800000;
            self.actor.step = 20;
            self.vibrate(mission, crate::input::Pulse::Grip, 0, 0, 1);
            return Ok(());
        }
        if (2..100).contains(&self.actor.step)
            && self.input.buttons.buffered & crate::input::TRIANGLE != 0
        {
            self.item.side = 8;
            self.item.motion = 0xde;
            self.item.saved_motion = 0xdd;
            self.item.saved_step = 2;
            if self.try_item(data, mission, timer)? {
                // The zero-frame item blend shares ceilingWarningStep.
                // The suspended timer and stamina survive the throw.
                self.warning.step = 0;
                return Ok(());
            }
        }
        self.climb_warning(mission);
        Ok(())
    }
}
