use super::{Mission, PI, Player, Resources, Result, wrap};
use crate::{combat::Opponent, player::jump::FallEnd};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(in crate::player) struct Knockdown {
    pub(super) upper: super::upper::Upper,
    pub step: i8,
    pub launched: i32,
    pub landing: i32,
    pub down: i32,
    pub stand: i32,
    pub delay: i16,
    pub face_up: bool,
}

impl Knockdown {
    pub(super) fn set_down(&mut self, face_up: bool) {
        self.down = if face_up { 63 } else { 61 };
        self.stand = self.down + 1;
        self.face_up = face_up;
    }

    pub(super) fn set_launch(&mut self, face_up: bool) {
        self.launched = if face_up { 44 } else { 41 };
        self.landing = self.launched + 1;
        self.set_down(face_up);
    }
}

impl Player {
    pub(super) fn combo_count(&mut self, source: Option<&Opponent>) {
        match source {
            Some(s) if s.category == 10120 => {
                self.actor.damage.successive = self.actor.damage.successive.wrapping_add(1)
            }
            None => self.actor.damage.successive = 0,
            _ => (),
        }
    }

    pub(super) fn launch_init(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let c = &mut self.actor;
        c.think(10);
        c.action_flags = 0x800404;
        self.camera_action = 0;
        c.action_flags2 = (c.action_flags2 & !0x80001c8) | 0x800018;
        self.model.hold(true);
        c.command_angle = c.rotation.y;
        c.command_speed = 0.0;
        self.air.speed = 7.7;
        self.injury(data, m)
    }

    pub(super) fn launched(&mut self, face_up: bool, rise: f32, speed: f32, damping: f32) {
        let k = &mut self.knockdown;
        k.set_launch(face_up);
        k.step = 0;
        self.air.speed = rise;
        self.air.acceleration = 1.0;
        self.actor.command_speed = speed;
        self.actor.command_damping = damping;
        self.actor.command_angle = self.actor.rotation.y;
        self.actor.flags |= 8;
    }

    pub(super) fn ceiling_launch(&mut self, camera: u8) {
        self.camera_action = camera.into();
        self.launched(true, 10.0, 0.0, 0.0);
        self.air.initial_speed = -6.0;
        self.model.hold(true);
    }

    fn start_launch(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let ceiling = self.actor.action == 0x67;
        let spin = self.actor.action == 0x2d;
        let id = if ceiling {
            self.actor.damage.source
        } else {
            self.actor.damage.owner
        };
        let source = m.combat.damage_owner(id).copied();
        self.actor.step = if ceiling || (spin && self.actor.action_flags & 4 == 0) {
            1
        } else {
            2
        };
        self.launch_init(data, m)?;
        self.combo_count(source.as_ref());
        let rear = self.actor.flags & 0x40000000 != 0;
        let strong = self.actor.damage.flags & 0x1000 != 0;
        let (motion, voice, blend) = if ceiling {
            let source = source.ok_or("Missing Kurenai ceiling hit source")?;
            self.ceiling_launch(6);
            (
                223,
                if source.strike.flags & 0x1000 == 0 {
                    21
                } else {
                    22
                },
                10,
            )
        } else {
            let position = if spin {
                source.ok_or("Missing Kurenai spin hit owner")?.position
            } else {
                self.actor.damage.position
            };
            let delta = self.actor.stage_position - position;
            let heading = wrap(crate::math::atan2(delta.x, delta.z));
            // Spin retains the command angle from before the facing correction.
            if spin {
                self.launched(true, 12.0, if rear { -6.0 } else { 6.0 }, 0.994);
                self.knockdown.launched = 47;
                self.knockdown.landing = 48;
                self.air.acceleration = 0.73;
            }
            self.set_yaw(if rear { heading } else { wrap(heading + PI) });
            if spin {
                (if self.actor.step == 1 { 46 } else { 47 }, 22, 0)
            } else {
                let (rise, speed, damping) = if rear != strong {
                    (13.5, 24.0, 0.9)
                } else {
                    (13.0, 15.0, 0.92)
                };
                self.launched(!rear, rise, if rear { -speed } else { speed }, damping);
                (self.knockdown.launched, if strong { 22 } else { 21 }, 0)
            }
        };
        self.damage_params(data, m, (motion, voice, 1, blend), timer)?;
        if spin && self.actor.step == 2 {
            self.actor.position.y = self.actor.stage_position.y;
        }
        self.impact_from(m, id, true);
        Ok(())
    }

    pub(super) fn fly_orbit(&mut self) {
        self.actor.movement.y -= self.air.speed;
        if self.air.speed < -45.0 {
            self.air.speed = -45.0;
        }
        self.air.speed -= self.air.acceleration;
        if self.actor.movement.y > 0.0 {
            self.actor.action_flags2 |= 0x40;
        }
        self.add_movement(self.actor.command_angle, self.actor.command_speed);
        self.actor.command_speed *= self.actor.command_damping;
    }

    pub(super) fn land_launch(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let spin = self.actor.action == 0x2d;
        let step = self.knockdown.step;
        if step <= 2 {
            if step == 0 && self.model.index >= if spin { 10 } else { 13 } {
                self.actor.action_flags2 &= !0x800000;
                self.knockdown.step = 1;
            }
            if spin && step < 2 {
                if !self.motion_end() {
                    self.fly_orbit();
                    return Ok(());
                }
                self.knockdown.step = 2;
            }
            if self.jump_end() {
                self.actor.action_flags2 |= 0x800000;
                self.actor.position.y = self.actor.contact_position.y;
                self.change_motion(data, self.knockdown.landing, 0)?;
                self.knockdown.step = 3;
                self.actor.action_flags = 0x810400;
                self.start_fixed_fall(5.0, 0.2);
            } else {
                self.fly_orbit();
            }
            return Ok(());
        }
        if step == 3 && spin && self.model.index >= 30 && self.actor.action_flags & 4 == 0 {
            self.actor.action_flags = 0x10400;
            self.actor.action_flags2 &= !0x800010;
            self.knockdown.step = 4;
        }
        if step == 3 || (spin && step == 4) {
            if !matches!(self.fixed_fall(), FallEnd::Ground) {
                return Ok(());
            }
            self.end_fixed_fall();
            if !spin {
                self.actor.action_flags2 &= !0x800010;
            }
            self.actor.action_flags = 0x810400;
            self.model.hold(false);
            self.change_motion(data, self.knockdown.down, 0)?;
            self.knockdown.delay = if spin || self.actor.control_type == 0 {
                60
            } else {
                90
            };
            self.knockdown.step += 1;
        }
        if self.knockdown.step == if spin { 5 } else { 4 } {
            self.actor.time = 0;
            self.knockdown.step += 1;
        }
        self.stand_up(data, stage, m, cutscene, timer)
    }

    pub(in crate::player) fn knockback(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.action == 0x29 {
            if self.actor.step != 0 {
                return self.stand_up(data, stage, m, cutscene, timer);
            }
            self.actor.think(10);
            m.injured(data, &mut self.actor)?;
            let voice = if self.actor.life < 1.0 {
                -1
            } else if self.actor.damage.flags & 0x1000 == 0 {
                21
            } else {
                22
            };
            let motion = if self.knockdown.face_up { 66 } else { 65 };
            self.knockdown.stand = if self.knockdown.face_up { 64 } else { 62 };
            self.damage_params(data, m, (motion, voice, 1, 0), timer)?;
            self.impact(m, true);
            self.actor.action_flags2 |= 0x800000;
            self.actor.step = 1;
            self.actor.time = 0;
            self.actor.status_delay = 0;
        } else if self.actor.step == 0 {
            self.start_launch(data, m, timer)?;
        } else if self.actor.step == 1 && self.actor.action != 0x67 {
            if self.motion_end() {
                self.change_motion(data, self.knockdown.launched, 0)?;
                self.actor.step += 1;
            }
        } else {
            self.land_launch(data, stage, m, cutscene, timer)?;
        }
        Ok(())
    }
}
