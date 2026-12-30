use super::{Actor, Enemy, Mission, Resources, Result, Roster, Stage};
use crate::math::wrap;
use std::f32::consts::{FRAC_PI_2, PI};

impl Enemy {
    pub(super) fn strike_action(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let a = &mut self.unit;
        let id = a.actor.definition;
        let action = a.actor.action;
        match (action, id) {
            (0x35, 11 | 13 | 14) => {
                if !a.select_item(0x2742) {
                    a.return_neutral(data, 5)?;
                }
                Ok(())
            }
            (0x40 | 0x41, 11 | 13 | 14) => self.rolling_throw(roster, data, player),
            (0x34, 2) => a.fixed_attack(data, 0x5e, 0, 8),
            (0x35, 2) => a.fixed_attack(data, 0x58, 0, 9),
            (0x36, 2) => a.fixed_attack(data, 0x5a, 0, 9),
            (0x37, 2) => a.fixed_attack(data, 0x59, 0, 9),
            (0x38, 2) => a.bs00_throw(data),
            (0x40 | 0x41, 2) => a.special_guard(data),
            (0x35, 3) => a.fixed_attack(data, 0x57, 0, 10),
            (0x36, 3) => a.sand_throw(data),
            (0x37, 3) => a.fixed_attack(data, 0x5d, 0, 9),
            (0x3e..=0x40, 6) => self.avoid_bowgun(roster, data, player),
            (0x33 | 0x41, 4) => self.bs02_melee(roster, data, player),
            (0x35..=0x3b, 4) => self.bs02_burst(roster, data, player, m),
            (0x35, 5) => {
                if a.actor.step == 1 && a.motion_event & 1 != 0 {
                    m.paralysis_hit(stage, a.actor.id, player.actor.stage_position);
                    m.particles
                        .paralysis_rings(a.actor.id, &a.model, &player.actor);
                    a.effects.push(crate::player::Effect::Hit {
                        id: 162,
                        position: Some(a.actor.stage_position),
                        direction: Some(glam::Vec3::NEG_Y),
                    });
                    a.motion_event &= !1;
                }
                a.fixed_attack(data, 0x69, 0, 11)
            }
            (0x36, 5 | 6 | 10) => a.wait_for_counter(data),
            (0x33, 9) => self.charge(roster, data, player, m),
            (0x35, 9) => a.intimidate(data, m),
            (0x35, 10) => a.quick_draw(data, m),
            (0x36, 8) => a.stamp(data, player, m, timer),
            (0x37, 12) => a.earthquake(data),
            (0x38, 6) | (0x39, 5 | 6) | (0x35 | 0x36, 12) => a.throw_windup(data),
            (0x35..=0x38, 7) => self.bowgun(roster, data, player, m, timer),
            (0x34, 7) => a.fixed_attack(data, 0x5e, 0, 10),
            (0x40, 4) | (0x38, 12) => a.fixed_attack(data, 0x55, 0, 9),
            (0x41, 49) => self.dog_sleep(data),
            (0x33, 32 | 33 | 49) => self.dog_attack(roster, data, player),
            (0x35 | 0x37, 35) => a.kick(data, m, timer),
            (0x33, 7) | (0x36, 35) => a.fixed_attack(data, 0x5e, 0, 10),
            (0x33, 12 | 34) => a.fixed_attack(data, 0x54, 0, 10),
            (0x35, 27) | (0x39, 17 | 21 | 36) => a.fixed_attack(data, 0x5d, 0, 9),
            (0x35, 20) | (0x37, 16 | 37) => a.fixed_attack(data, 0x54, 0, 9),
            (0x37, 17 | 21 | 36) => a.fixed_attack(data, 0x55, 0, 9),
            (0x38, 17 | 21 | 36) => a.fixed_attack(data, 0x5e, 0, 9),
            (0x36, 22..=26) | (0x39, 18) => {
                if a.actor.step == 1
                    && !matches!(id, 18 | 23)
                    && a.hit_cancel(&m.combat)
                    && a.motion_event < 0
                    && a.actor.action_flags & 4 == 0
                {
                    if m.random.integer(100, timer()) < 25 {
                        a.actor.change_action(0x33);
                        return Ok(());
                    }
                    a.motion_event &= 0x7f;
                }
                if a.model.frame < f32::from(data.resolve(a.selected_motion)?.end) * 0.5 {
                    self.look_target(roster, player, 0.1);
                }
                self.unit
                    .fixed_attack(data, if id == 18 { 0x56 } else { 0x69 }, 4, 11)
            }
            _ => self.step_attack(roster, data, stage, player, m, timer),
        }
    }

    fn face_target(&mut self, roster: &Roster, player: &Actor) {
        if let Some(t) = roster.actor(self.unit.actor.target, player) {
            let d = self.unit.actor.position - t.actor.position;
            self.unit.set_yaw(wrap(crate::math::atan2(d.x, d.z)));
        }
    }

    fn step_attack(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let a = &mut self.unit;
        let action = a.actor.action;
        let id = a.actor.definition;
        let (motion, primary, alternate, stationary) = match (action, id) {
            (0x35, 28)
            | (0x36, 15 | 16 | 19 | 29..=31 | 37 | 55..=57)
            | (0x38, 8 | 11 | 13 | 14)
            | (0x39, 7)
            | (0x3a, 6) => (0x66, 0x34, None, false),
            (0x36, 11 | 13 | 14) => (0x66, 0x40, None, false),
            (0x37, 11 | 13 | 14) => (0x66, 0x41, None, false),
            (0x37, 5 | 10) => (0x66, 0x34, Some(0x35), true),
            (0x39, 2) => (0x66, 0x34, Some(0x37), true),
            (0x3a, 7) => {
                if a.actor.step == 0 {
                    a.attack.step_attack = if roster.bs04_alive() { 0x36 } else { 0x35 };
                }
                (0x66, a.attack.step_attack, None, false)
            }
            (0x3c, 6) => (0x66, 0x37, Some(0x38), true),
            (0x37, 31 | 57) => (0x65, 0x33, Some(0x42), false),
            (0x38, 10) | (0x39, 8) => (0x65, 0x35, Some(0x42), false),
            (0x38, 5) | (0x3a, 2) | (0x3b, 6) => (
                if m.random.draw(timer()) & 1 != 0 {
                    0x67
                } else {
                    0x68
                },
                0x33,
                None,
                true,
            ),
            _ => {
                return Err(format!(
                    "Unsupported Kurenai enemy attack {action:#x} for character {id}"
                ));
            }
        };
        if a.actor.step == 0 {
            a.actor.flags |= 0x30000;
            a.actor.action_flags2 |= 8;
            a.change_motion(data, motion, 0)?;
            a.action_facing = match motion {
                0x65 => 0.,
                0x66 => PI,
                0x67 => -FRAC_PI_2,
                _ => FRAC_PI_2,
            };
            a.move_speed = 12.;
            a.move_mode = u8::from(stationary);
            a.actor.step = 1;
        } else if a.actor.step == 1 {
            if a.move_mode == 0 && a.model.index < 25 {
                a.add_movement(wrap(a.actor.rotation.y + a.action_facing), a.move_speed);
                a.move_speed *= 0.96;
            }
            if a.motion_end() {
                self.face_target(roster, player);
                let next = alternate
                    .filter(|_| m.random.draw(timer()) & 1 == 0)
                    .unwrap_or(primary);
                if next != 0x42 {
                    self.unit.actor.change_action(next);
                } else if !self.attempt_grab(data, stage, player, m) {
                    self.unit.return_neutral(data, 1)?;
                }
                return Ok(());
            }
        }
        if self.unit.actor.flags & 0x80000000 != 0 {
            self.look_target(roster, player, 0.1);
        }
        Ok(())
    }
}

impl Actor {
    fn kick(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let sweep = self.actor.action == 0x37;
        match self.actor.step {
            0 => {
                self.actor.action_flags = 0x10;
                self.actor.action_flags2 |= 8;
                if sweep {
                    self.model.hold(true);
                    self.change_motion(data, 0x56, 2)?;
                    self.actor.step = if m.random.draw(timer()) & 1 != 0 {
                        1
                    } else {
                        2
                    };
                } else {
                    self.change_motion(data, 0x59, 0)?;
                    self.model.hold(true);
                    self.actor.command_speed = 6.;
                    self.actor.status_delay = 0;
                    self.actor.step = 1;
                }
            }
            1 | 2 if sweep => {
                if self.motion_end() {
                    self.change_motion(data, 0x56 + i32::from(self.actor.step), 0)?;
                    self.actor.step += 1;
                }
            }
            3 if sweep => {
                if self.motion_end() {
                    self.neutral_motion(data, 0, 0)?;
                }
            }
            1 => {
                if self.motion_end() {
                    self.change_motion(data, 0x5a, 0)?;
                    self.model.hold(false);
                    self.actor.step = 2;
                }
            }
            2 | 3 => {
                if self.actor.step == 2 {
                    self.add_movement(self.model.angles.y, self.actor.command_speed);
                    self.actor.status_delay = self.actor.status_delay.wrapping_add(1);
                    if self.actor.status_delay < 60 {
                        return Ok(());
                    }
                    self.change_motion(data, 0x5b, 5)?;
                    self.model.hold(true);
                    self.actor.step = 3;
                }
                if self.model.index < 18 {
                    self.actor.command_speed = (self.actor.command_speed - 0.4).max(0.);
                }
                self.add_movement(self.model.angles.y, self.actor.command_speed);
                if self.motion_end() {
                    self.neutral_motion(data, 0, 0)?;
                    self.actor.flags &= !0x10000;
                }
            }
            _ => (),
        }
        Ok(())
    }
}

impl Enemy {
    fn dog_sleep(&mut self, data: &Resources) -> Result<()> {
        let a = &mut self.unit;
        let step = a.actor.step;
        match step {
            0 => {
                a.actor.action_flags = 0;
                a.change_motion(data, 0x96, 0)?;
                a.model.hold(true);
                a.actor.step = 1;
            }
            1 | 2 => {
                if a.actor.step == 1 && a.motion_end() {
                    a.change_motion(data, 0x98, 0)?;
                    a.model.hold(false);
                    a.actor.step = 2;
                }
                if self.state.buttons & 0x1000000 != 0 {
                    a.change_motion(data, 0x99, 0)?;
                    a.model.hold(true);
                    a.actor.step = 3;
                }
            }
            3 if a.motion_end() => a.neutral_motion(data, 0, 0)?,
            _ => (),
        }
        Ok(())
    }

    fn dog_attack(&mut self, roster: &Roster, data: &Resources, player: &Actor) -> Result<()> {
        let a = &mut self.unit;
        match a.actor.step {
            0 => {
                a.actor.action_flags = 0x14;
                a.actor.action_flags2 |= 0x10;
                a.actor.think(9);
                a.change_motion(data, 0x54, 0)?;
                a.model.hold(true);
                if a.actor.flags & 0x80000000 != 0 {
                    self.face_target(roster, player);
                }
                let a = &mut self.unit;
                a.actor.command_speed = 6.;
                a.air.speed = 7.;
                a.air.acceleration = 0.02;
                a.actor.status_delay = 0;
                a.actor.command_angle = a.actor.rotation.y;
                a.actor.time = 0;
                a.actor.step = 1;
            }
            1 => {
                a.add_movement(a.actor.command_angle, a.actor.command_speed);
                if a.motion_end() {
                    a.change_motion(data, 0x55, 0)?;
                    a.actor.flags |= 0x40;
                    a.actor.command_speed = 12.;
                    a.actor.step = 2;
                }
            }
            2 => {
                if a.jump_end() {
                    a.change_motion(data, 0x56, 0)?;
                    a.actor.flags &= !0x40;
                    a.air.speed = 0.;
                    a.air.acceleration = 0.;
                    a.actor.step = 3;
                } else {
                    let elapsed = f32::from(a.actor.status_delay);
                    a.actor.movement.y = -(a.air.speed - a.air.acceleration * elapsed * elapsed);
                    a.actor.status_delay = a.actor.status_delay.wrapping_add(1);
                    a.add_movement(a.actor.command_angle, a.actor.command_speed);
                    if a.actor.time == 0 && a.actor.movement.y > 0. {
                        a.actor.action_flags2 |= 0x40;
                        a.actor.time = 1;
                    }
                }
            }
            3 => {
                if a.motion_end() {
                    a.actor.action_flags &= !4;
                    if a.actor.flags & 0x8000 != 0 {
                        a.change_motion(data, 0, 4)?;
                        a.actor.status_delay = 60;
                        a.actor.step = 4;
                    } else {
                        a.actor.change_action(5);
                        a.change_motion(data, 8, 4)?;
                    }
                }
            }
            4 => {
                self.look_target(roster, player, 0.1);
                let a = &mut self.unit;
                a.actor.status_delay = a.actor.status_delay.wrapping_sub(1);
                if a.actor.status_delay < 0 {
                    a.neutral_motion(data, 2, 2)?;
                }
            }
            _ => (),
        }
        Ok(())
    }
}
