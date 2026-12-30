use super::{Mission, PI, Player, Resources, Result, wrap};
use crate::{math::between, player::jump::FallEnd};
use std::f32::consts::FRAC_PI_2;

#[derive(Default, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Upper {
    #[default]
    Front,
    Repeat,
    Back,
}

impl Player {
    fn upper_init(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        self.actor.think(10);
        self.camera_action = 0;
        self.actor.action_flags2 = (self.actor.action_flags2 & !0x80001e0) | 0x800018;
        self.model.hold(true);
        self.injury(data, m)
    }

    fn upper_start(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        use Upper::*;
        self.actor.action_flags = 0x800c04;
        let source = m
            .combat
            .damage_owner(self.actor.damage.owner)
            .copied()
            .ok_or("Missing Kurenai uppercut owner")?;
        let delta = self.actor.stage_position - source.position;
        let radius = self.actor.radius + source.radius;
        let distance = delta.x * delta.x + delta.z * delta.z - radius * radius;
        let front = self.actor.flags & 0x40000000 != 0;
        let count = self.actor.damage.successive;
        let (motion, voice, blend) = if count == 0 {
            self.upper_init(data, m)?;
            self.knockdown.upper = if front { Front } else { Back };
            let speed = if distance < 16000.0 { -0.1 } else { 1.0 };
            self.actor.command_speed = if front { speed } else { -speed };
            self.air.speed = 7.0;
            (
                if front { 52 } else { 53 },
                if self.actor.damage.flags & 0x1000 == 0 {
                    21
                } else {
                    22
                },
                5,
            )
        } else {
            self.actor.action_flags2 = (self.actor.action_flags2 | 0x800000) & !0x40;
            self.air.speed = if count > 3 {
                3.4
            } else {
                5.0 - f32::from(count)
            };
            self.knockdown.upper = Repeat;
            self.actor.status_delay = 0;
            self.actor.command_speed = if front { -2.2 } else { 2.2 };
            self.actor.movement.y -= 34.0;
            (49, -1, 0)
        };
        self.air.acceleration = 0.012;
        // The temporary for this particular heading is an integer in radians.
        let heading = wrap(crate::math::atan2(delta.x, delta.z)) as i32 as f32;
        self.set_yaw(if front {
            wrap(heading)
        } else {
            wrap(heading + PI)
        });
        self.actor.action_flags2 |= 0x800000;
        self.damage_params(data, m, (motion, voice, 1, blend), timer)?;
        self.knockdown.step = 0;
        self.actor.status_delay = 0;
        self.actor.step = 1;
        m.injured(data, &mut self.actor)?;
        self.combo_count(Some(&source));
        self.impact(m, true);
        self.model.hold(true);
        Ok(())
    }

    fn upper_move(&mut self, repeat: bool) {
        let time = f32::from(self.actor.status_delay);
        self.actor.movement.y = -(self.air.speed - time * (self.air.acceleration * time));
        self.actor.status_delay = self.actor.status_delay.wrapping_add(1);
        self.add_movement(self.actor.rotation.y, self.actor.command_speed);
        if repeat {
            if self.actor.movement.y >= 0.0 {
                self.actor.action_flags2 |= 0x40;
            }
        } else if self.actor.movement.y > 0.0 {
            self.actor.action_flags2 = (self.actor.action_flags2 | 0x40) & !0x800000;
        }
    }

    fn upper_flight(&mut self, data: &Resources, landing: i8) -> Result<()> {
        use Upper::*;
        let kind = self.knockdown.upper;
        let step = self.knockdown.step;
        if kind == Repeat {
            if step == 0 {
                if self.motion_end() {
                    self.actor.flags |= 8;
                    self.select_motion(data, 50, 24, false)?;
                    self.knockdown.step = 1;
                }
                // A successive hit falls through and can advance twice on this tick.
                self.upper_move(true);
            }
            if self.actor.status_delay > 15 {
                self.actor.action_flags2 &= !0x800000;
            }
        } else {
            if step <= 2 && (step < 2 || kind == Front) && self.motion_end() {
                self.actor.flags |= 8;
                if (step == 0 && kind == Back) || (step == 1 && kind == Front) {
                    self.actor.action_flags2 &= !0x800000;
                }
                self.select_motion(
                    data,
                    49 + i32::from(step),
                    if step == 0 { 3 } else { 16 },
                    false,
                )?;
                if step == 0 && kind == Back {
                    self.actor.status_delay = 0;
                }
                self.knockdown.step += 1;
            }
            if step < 2 {
                if step != 0 || kind == Front {
                    self.upper_move(false);
                }
                return Ok(());
            }
        }
        if !self.jump_end() {
            self.upper_move(kind == Repeat);
            return Ok(());
        }
        if kind == Repeat {
            self.actor.action_flags = 0x10400;
        }
        self.actor.action_flags2 &= !0x8000c0;
        self.actor.position.y = self.actor.contact_position.y;
        self.start_fixed_fall(5.0, 0.2);
        if kind != Front {
            self.actor.flags |= 8;
        }
        self.change_motion(data, 42, if kind == Front { 4 } else { 12 })?;
        self.model.hold(true);
        self.actor.action_flags = if kind == Front { 0x810400 } else { 0x10400 };
        self.knockdown.step = landing;
        Ok(())
    }

    pub(in crate::player) fn upper(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        use Upper::*;
        if self.actor.step == 0 {
            return self.upper_start(data, m, timer);
        }
        let kind = self.knockdown.upper;
        let landing = match kind {
            Front => 4,
            Repeat => 2,
            Back => 3,
        };
        if self.knockdown.step < landing {
            return self.upper_flight(data, landing);
        }
        if self.knockdown.step == landing {
            if kind == Back || (kind == Repeat && self.actor.flags & 0x40000000 == 0) {
                self.add_movement(self.actor.rotation.y, 6.0);
            }
            if !matches!(self.fixed_fall(), FallEnd::Ground) {
                return Ok(());
            }
            self.end_fixed_fall();
            self.actor.action_flags = if kind == Front { 0x10400 } else { 0x810400 };
            self.model.hold(false);
            self.actor.action_flags2 &= !0x800010;
            self.change_motion(data, 61, 0)?;
            self.knockdown.set_down(false);
            self.actor.time = 0;
            self.knockdown.delay = if self.actor.control_type == 0 { 30 } else { 60 };
            self.knockdown.step = landing + 2;
        }
        self.stand_up(data, stage, m, cutscene, timer)
    }
}

impl Player {
    fn pull_start(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        pull: bool,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.upper_init(data, m)?;
        let source = m.combat.damage_owner(self.actor.damage.owner).copied();
        self.combo_count(source.as_ref());
        let pos = if pull {
            let source = source.ok_or("Missing Kurenai pull owner")?;
            let v = source.position - self.actor.stage_position;
            self.actor.damage.angle = wrap(between(v.x, v.z, self.actor.rotation.y));
            if self.actor.damage.angle.abs() <= FRAC_PI_2 {
                self.actor.flags |= 0x40000000;
            } else {
                self.actor.flags &= !0x40000000;
            }
            self.air.acceleration = 60.0 * 0.82;
            let d = source.stage_position - self.actor.stage_position;
            self.air.speed = d.y / self.air.acceleration;
            self.actor.command_speed =
                ((d.x * d.x + d.z * d.z).sqrt() - 70.0) / self.air.acceleration;
            source.position
        } else {
            self.actor.status_delay = 0;
            self.actor.command_speed = if self.actor.flags & 0x40000000 != 0 {
                -20.0
            } else {
                20.0
            };
            self.actor.command_damping = 0.91;
            self.air.speed = 11.0;
            self.air.acceleration = 0.6;
            self.actor.damage.position
        };
        let front = self.actor.flags & 0x40000000 != 0;
        self.knockdown.set_launch(front == pull);
        let air = self.actor.action_flags & 4 != 0;
        let motion = self.knockdown.launched - i32::from(!air);
        self.actor.step = if air { 2 } else { 1 };
        self.actor.action_flags = if pull { 0x801404 } else { 0x800c04 };
        let v = self.actor.stage_position - pos;
        let angle = wrap(crate::math::atan2(v.x, v.z));
        if pull {
            self.action_facing = angle;
        }
        self.set_yaw(if front { angle } else { wrap(angle + PI) });
        self.damage_params(data, m, (motion, 22, 1, 0), timer)?;
        self.impact(m, true);
        self.model.hold(true);
        self.knockdown.step = 0;
        Ok(())
    }

    fn pull_flight(&mut self, data: &Resources, pull: bool) -> Result<()> {
        if self.knockdown.step == 0 {
            self.actor.action_flags |= 4;
            self.knockdown.step = 1;
        }
        if self.jump_end() {
            if pull {
                self.actor.action_flags2 &= !0x800000;
            }
            self.actor.position.y = self.actor.contact_position.y;
            if !pull {
                self.model.hold(true);
            }
            self.actor.action_flags = 0x810400;
            self.change_motion(data, self.knockdown.landing, 0)?;
            self.start_fixed_fall(5.0, 0.2);
            self.knockdown.step = 2;
        } else {
            if pull {
                self.add_movement(self.action_facing, self.actor.command_speed);
                if self.air.speed < -45.0 {
                    self.air.speed = -45.0;
                }
                self.actor.movement.y += self.air.speed;
                self.air.acceleration -= 2.0;
                self.actor.movement.y -= self.air.acceleration * 0.26;
            } else {
                self.add_movement(self.actor.rotation.y, self.actor.command_speed);
                self.actor.command_speed *= self.actor.command_damping;
                self.actor.movement.y -= self.air.speed;
                if self.air.speed < -45.0 {
                    self.air.speed = -45.0;
                }
                self.air.speed -= self.air.acceleration;
            }
            if self.actor.movement.y > 0.0 {
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x40) & !0x800000;
            }
        }
        Ok(())
    }

    pub(in crate::player) fn pull_or_upper(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let pull = self.actor.action == 0x30;
        if self.actor.step == 0 {
            self.pull_start(data, m, pull, timer)?;
        } else if self.actor.step == 1 {
            if self.motion_end() {
                self.change_motion(data, self.knockdown.launched, 3)?;
                self.actor.step = 2;
            }
        } else if self.knockdown.step < 2 {
            self.pull_flight(data, pull)?;
        } else {
            if self.knockdown.step == 2 {
                if !matches!(self.fixed_fall(), FallEnd::Ground) {
                    return Ok(());
                }
                self.end_fixed_fall();
                self.actor.action_flags2 &= !0x800010;
                self.actor.action_flags = 0x400;
                if !pull {
                    self.model.hold(false);
                }
                self.change_motion(data, self.knockdown.down, 0)?;
                self.model.hold(false);
                self.knockdown.delay = match (pull, self.actor.control_type == 0) {
                    (true, true) => 0,
                    (true, false) => 20,
                    (false, true) => 30,
                    (false, false) => 60,
                };
                self.knockdown.step = 4;
                self.actor.time = 0;
            }
            self.stand_up(data, stage, m, cutscene, timer)?;
        }
        if !pull {
            self.actor.action_flags2 &= !0x800000;
        }
        Ok(())
    }
}
