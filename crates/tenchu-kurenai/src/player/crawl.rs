use super::{Control, Player, Resources};
use crate::{
    Stage,
    input::{DOWN, LEFT, RIGHT, UP},
    math::{sin_cos, wrap},
    mission::Mission,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Crawl {
    pub task: bool,
    pub check: u8,
    entry_frames: i16,
    rise: f32,
}

impl Player {
    fn crawl_region(&self, stage: &Stage, control: Control) -> (u8, Vec3) {
        let p = self.actor.stage_position;
        if control.cutscene_status & 4 != 0 {
            return (0, p);
        }
        let mut probe = p.to_array();
        let player = if control.port == 0 {
            p
        } else {
            control.primary_position.unwrap_or(p)
        };
        let region = stage.crawl_region(&mut probe, player.to_array(), control.judgment);
        (region, probe.into())
    }

    pub(super) fn enter_crawl(&mut self, stage: &Stage, control: Control) -> bool {
        if self.crawl.check == 0 {
            self.crawl.entry_frames = 0;
            self.crawl.check = 1;
        }
        if self.crawl.check == 3 {
            return true;
        }
        let (region, position) = self.crawl_region(stage, control);
        if !(3..=6).contains(&region) {
            if self.crawl.check == 2 {
                self.crawl.check = 0;
            }
            return false;
        }
        if self.crawl.check == 1 {
            self.crawl.check = 2;
            return false;
        }
        self.action_facing = [-FRAC_PI_2, FRAC_PI_2, PI, 0.0][usize::from(region - 3)];
        if wrap(self.actor.rotation.y - self.action_facing).abs() < FRAC_PI_4 {
            self.crawl.entry_frames += 1;
            if self.crawl.entry_frames > 3 {
                self.set_yaw(self.action_facing);
                self.crawl.check = 3;
                self.actor.ledge.anchor = position;
                return true;
            }
        }
        false
    }

    fn leave_crawl(&mut self, stage: &Stage, control: Control) -> bool {
        if control.stage_read_status & 4 != 0 {
            return false;
        }
        match self.crawl_region(stage, control).0 {
            1 => return false,
            region @ 3..=6 => {
                self.actor.command_angle =
                    [FRAC_PI_2, -FRAC_PI_2, 0.0, PI][usize::from(region - 3)];
                self.actor.command_speed = 2.0;
            }
            _ => {
                self.actor.command_angle = self.actor.rotation.y;
                self.actor.command_speed = 0.0;
            }
        }
        true
    }

    pub(super) fn crawl_neutral(&mut self) {
        self.actor.change_action(10);
        self.camera_action = 18;
        self.actor.action_flags = 0x40000;
        self.actor.step = 13;
    }

    fn crawl_motion(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.camera_action = 18;
        if self.leave_crawl(stage, control) {
            self.change_motion(data, 0x99, 0)?;
            self.model.hold(true);
            self.crawl.task = false;
            self.actor.step += 1;
            // The task returns to player_main with the same function but ID 12.
            self.actor.action = 12;
            return Ok(());
        }
        if self.try_item(data, m, timer)? {
            return Ok(());
        }
        let held = self.input.buttons.held;
        if held & UP != 0 {
            self.add_movement(self.actor.rotation.y, 1.5);
        } else if held & DOWN != 0 {
            self.add_movement(self.actor.rotation.y, -0.8);
        }
        if self.input.axes[0] == 0 || held & LEFT != 0 {
            self.turn(-PI / 180.0);
        } else if self.input.axes[0] >= 7 || held & RIGHT != 0 {
            self.turn(PI / 180.0);
        }
        Ok(())
    }

    pub(super) fn crawl(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.step {
            0 => {
                self.change_motion(data, 0x98, 0)?;
                self.model.hold(true);
                self.actor.action_flags = 0x40000;
                // Player_HofukuDeath_SearchVoiceTarget always returns null.
                self.actor.action_flags2 = (self.actor.action_flags2 & !8) | 0x90800000;
                self.actor.position = self.actor.ledge.anchor;
                self.model.set_position(self.actor.position);
                self.actor.step = 1;
            }
            1 | 2 => {
                if self.actor.step == 1 {
                    self.set_yaw(self.action_facing);
                    self.camera_action = 18;
                    self.actor.step = 2;
                }
                if self.motion_end() {
                    self.air.steer_delay = 0;
                    self.actor.step = 3;
                } else {
                    self.add_movement(
                        self.action_facing,
                        100.0 / f32::from(data.resolve(self.selected_motion)?.end),
                    );
                    self.set_yaw(self.action_facing);
                }
            }
            3 | 10 => {
                if self.actor.step == 3 {
                    let delay = self.air.steer_delay;
                    self.air.steer_delay -= 1;
                    if delay >= 0 {
                        return Ok(());
                    }
                }
                self.crawl.task = true;
                self.actor.action_flags2 |= 0x800000;
                self.actor.step = 11;
            }
            11 => {
                // A co-op stealth lock can outlast both the numbered
                // entrance and the seam. Stay prone until the route can run.
                if m.game.shift_locks != 0
                    && (self.actor.id == crate::coop::PARTNER || m.combat.players[1].is_some())
                    && crate::streaming::crawl_entry(stage, self).is_some()
                {
                    return Ok(());
                }
                self.actor.height = -50.0;
                let (sin, cos) = sin_cos(self.action_facing);
                let p = self.actor.stage_position - Vec3::new(sin, 0.0, cos) * 100.0;
                self.actor.position = p;
                self.model.set_position(p);
                self.actor.previous_stage_position = p;
                self.actor.stage_position = p;
                self.actor.action_flags2 &= !0x90800000;
                self.actor.step = 12;
            }
            12 | 13 => {
                if self.actor.step == 12 {
                    self.actor.command_speed = 2.0;
                    self.actor.step = 13;
                }
                self.crawl_motion(data, stage, control, m, timer)?;
            }
            14..=16 => {
                if self.actor.step == 14 {
                    self.actor.action_flags = 2;
                    self.camera_action = 3;
                    self.model.hold(false);
                    self.actor.step = 15;
                    self.crawl.rise = 0.0;
                }
                if self.actor.step == 15 {
                    self.add_movement(self.actor.command_angle, self.actor.command_speed);
                    self.crawl.rise += 2.0;
                    if self.crawl.rise > self.actor.radius {
                        self.actor.step = 16;
                    }
                }
                if self.motion_end() {
                    self.actor.action_flags2 &= !0x10800000;
                    self.end_fixed_fall();
                    self.change_motion(data, 0x6a, 0)?;
                    self.actor.change_action(8);
                }
            }
            _ => (),
        }
        Ok(())
    }
}
