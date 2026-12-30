use super::{Player, Resources};
use crate::{
    Stage,
    ground::Ground,
    input::{DOWN, LEFT, R1, RIGHT, UP},
    math::wrap,
};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Turn {
    angle: f32,
    speed: f32,
    progress: f32,
}

impl Player {
    fn start_hanging(&mut self, data: &Resources) -> Result<()> {
        self.actor.think(3);
        self.camera_action = 5;
        self.actor.action_flags2 |= 8;
        self.model.hold(false);
        self.actor.flags |= 8;
        if self.actor.action_flags & 0x80 != 0 || self.actor.rotation.x != 0.0 {
            self.actor.rotation.x = 0.0;
            self.actor.action_flags2 |= 0x800;
            self.actor.action_flags = 0x10000000000040;
        } else {
            self.actor.action_flags = 0x40;
        }
        self.actor.position = self.actor.ledge.anchor;
        self.model.set_position(self.actor.position);
        let angle = wrap(self.actor.ledge.facing - self.actor.rotation.y);
        self.hang_turn = Turn {
            angle,
            speed: angle / 6.0,
            progress: 0.0,
        };
        // The next unaimed arrow still reads the ledge turn at
        // +0x1654, +0x1658 and +0x1684, even after the climb ends.
        self.item.aim = angle;
        self.item.turn_speed = self.hang_turn.speed;
        self.item.turn_progress = 0.;
        if self.actor.action_flags2 & 0x2000000 != 0 {
            self.change_motion(data, 0x63, 0)?;
            self.actor.action_flags &= !0x80;
            self.actor.action_flags2 &= !0x2000000;
            self.actor.step = 1;
        } else {
            self.change_motion(data, 0x64, 0)?;
            self.actor.step = 2;
        }
        self.actor.action_flags2 &= !0x8001c0;
        self.actor.action_flags |= 4;
        self.model.hold(true);
        self.air.steer_delay = 22;
        if self.actor.control_type != 0 {
            self.actor.ledge.flags |= 1;
        }
        Ok(())
    }

    fn turn_on_ledge(&mut self) {
        if self.actor.ledge.flags & 2 != 0 {
            return;
        }
        self.actor.movement = self.actor.ledge.anchor - self.actor.position;
        let turn = &self.hang_turn;
        if (turn.angle < 0.0 && turn.progress <= turn.angle)
            || (turn.angle >= 0.0 && turn.progress >= turn.angle)
        {
            self.set_yaw(self.actor.ledge.facing);
            self.actor.ledge.flags |= 2;
        } else {
            self.turn(turn.speed);
            self.hang_turn.progress += self.hang_turn.speed;
            self.item.turn_progress = self.hang_turn.progress;
        }
    }

    fn ledge_input(&mut self, stage: &Stage) {
        let held = self.input.buttons.held;
        let ready = self.actor.ledge.flags & 1 != 0;
        if ready && held & UP != 0 {
            if self.actor.can_climb(stage, &self.model) {
                self.actor.step = 10;
            }
        } else if ready && held & DOWN != 0 {
            self.actor.change_action(0x1b);
        } else if held & (LEFT | RIGHT) != 0 {
            self.camera_action = 5;
            self.actor.step = 7;
            self.actor.time = i16::from(held & LEFT == 0);
            self.actor.ledge.flags |= 4;
            self.actor.ledge.flags &= !(8 << self.actor.time);
        }
    }

    fn climb(&mut self, data: &Resources, stage: &Stage) -> Result<()> {
        self.actor.step = 12;
        let end = f32::from(data.resolve(self.selected_motion)?.end);
        if self.actor.ledge.flags & 0x20 != 0 && self.model.frame >= 0.5 * end {
            self.add_movement(
                self.actor.rotation.y,
                (2.0 * Ground::new(stage).grid_size()) / end,
            );
        }
        if self.model.frame > 0.91 * end && self.input.buttons.held & R1 != 0 {
            self.actor.action_flags2 &= !8;
            self.actor.action_flags &= !0x44;
            self.add_movement(self.actor.rotation.y, 5.0);
            self.change_motion(data, 0x6a, 10)?;
            self.actor.change_action(8);
        } else if self.motion_end() {
            self.actor.action_flags2 &= !8;
            self.actor.action_flags &= !0x44;
            self.return_neutral(data, 12)?;
        }
        Ok(())
    }

    pub(super) fn hanging(&mut self, data: &Resources, stage: &Stage) -> Result<()> {
        if self.actor.step > 0 && self.actor.rotation.y != self.actor.ledge.goal {
            let angle = wrap(self.actor.ledge.goal - self.actor.rotation.y);
            self.turn(angle.clamp(-PI / 60.0, PI / 60.0));
            self.actor.ledge.facing = self.actor.rotation.y;
        }
        let side = self.actor.time as usize;
        match self.actor.step {
            0 => self.start_hanging(data)?,
            1 => {
                self.turn_on_ledge();
                if self.motion_end() {
                    self.change_motion(data, 0x64, 0)?;
                    self.actor.action_flags &= !0x10000000000000;
                    self.actor.step += 1;
                }
            }
            2 | 3 => {
                if self.actor.step == 2 {
                    self.actor.ledge.flags &= !4;
                    self.blend_frames = 8;
                    self.actor.step += 1;
                }
                self.turn_on_ledge();
                self.blend_frames -= 1;
                if self.blend_frames < 0 {
                    self.set_yaw(self.actor.ledge.facing);
                    self.actor.ledge.flags |= 2;
                    self.actor.step += 1;
                }
            }
            4..=6 => {
                if self.actor.step == 4 && self.motion_end() {
                    self.model.hold(false);
                    self.change_motion(data, 0x5f, 0)?;
                    self.actor.step += 1;
                }
                self.ledge_input(stage);
            }
            7 => {
                self.change_motion(data, [0x60, 0x61][side], 8)?;
                self.model.hold(false);
                self.actor.step += 1;
            }
            8 | 9 => {
                if self.model.index >= 23 {
                    self.actor.step = 9;
                }
                if self.input.buttons.held & [LEFT, RIGHT][side] == 0 {
                    self.model.hold(true);
                    self.change_motion(data, 0x64, 8)?;
                    self.camera_action = 5;
                    self.actor.ledge.flags |= 1;
                    self.actor.step = 2;
                    return Ok(());
                }
                if self.actor.ledge.flags & [0x10, 8][side] == 0 {
                    let angle = wrap(self.actor.rotation.y + [-FRAC_PI_2, FRAC_PI_2][side]);
                    self.add_movement(angle, 0.85);
                }
            }
            10 => {
                self.camera_action = 0;
                self.actor.action_flags |= 4;
                self.camera_dummy_height = None;
                self.change_motion(data, 0x62, 0)?;
                self.model.hold(true);
                self.actor.step += 1;
            }
            11 | 12 => self.climb(data, stage)?,
            13 | 14 => {
                if self.actor.step == 13 && self.motion_end() {
                    self.change_motion(data, 0x5f, 0)?;
                    self.actor.step += 1;
                }
                if self.input.buttons.held & [LEFT, RIGHT][side] == 0 {
                    self.actor.step = 2;
                    return Ok(());
                }
            }
            _ => (),
        }
        if self.camera_action == 5 {
            self.camera_dummy_height = Some(200.0 + self.model.translation.y);
        }
        if self.actor.ledge.flags & 1 == 0 {
            self.air.steer_delay -= 1;
            if self.air.steer_delay < 0 {
                self.actor.ledge.flags |= 1;
            }
        }
        Ok(())
    }

    pub(super) fn drop_ledge(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        mission: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.action_flags &= !0x40;
        }
        self.fall(data, stage, mission, timer)?;
        self.actor.action_flags2 |= 0x10;
        Ok(())
    }
}
