use super::{Actor, Enemy, HitEvent, Mission, Resources, Result, Roster, Stage, idle::jump};
use crate::math::wrap;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::sequence::Event;

impl Enemy {
    pub(super) fn battle_keys(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
    ) -> bool {
        let buttons = self.state.buttons;
        let c = &mut self.unit.actor;
        if buttons & 0x80 != 0 {
            let base = if buttons & 4 != 0 {
                0x38
            } else if buttons & 8 != 0 {
                0x3d
            } else {
                0x33
            };
            let offset = if buttons & 0x1000 != 0 {
                1
            } else if buttons & 0x8000 != 0 {
                2
            } else if buttons & 0x4000 != 0 {
                3
            } else if buttons & 0x2000 != 0 {
                4
            } else {
                0
            };
            let action = base + offset;
            if data.character(c).actions[action] {
                c.change_action(action as i32);
                return true;
            }
        }
        if buttons & 0x20 != 0 && self.attempt_grab(data, stage, player, m) {
            return true;
        }
        if let Some(action) = jump(buttons) {
            self.unit.actor.change_action(action);
            return true;
        }
        false
    }

    fn battle_command(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
        boss: bool,
    ) -> Result<bool> {
        let buttons = self.state.buttons;
        let a = &mut self.unit;
        if buttons & 0x200 != 0 && (!boss || a.actor.guard.mode != 1) {
            a.actor.change_action(5);
            a.actor.flags |= 0x30000;
            return Ok(true);
        }
        let (motion, blend, step, voice) = if buttons & 0x8000000 != 0 {
            (2, 10, 5, Some(18))
        } else if buttons & 0x40000000 != 0 {
            (0x107, 10, 5, Some(15))
        } else if buttons & 0x10000000 != 0 {
            (0x105, 4, 12, None)
        } else if buttons & 0x400000 != 0 {
            (0x91, 4, 15, None)
        } else {
            return Ok(false);
        };
        if data.character(&a.actor).motions[motion].is_none() {
            return Ok(false);
        }
        if motion == 0x107 {
            let position = roster
                .actor(a.actor.target, player)
                .map_or(a.actor.stage_position, |t| t.actor.stage_position);
            m.hit_events.push(HitEvent::Noise {
                position,
                range_squared: 6250000.,
                kind: 2,
                difficulty: 7,
            });
        }
        a.actor.change_action(1);
        a.model.hold(true);
        a.change_motion(data, motion as i32, blend)?;
        a.actor.flags |= 0x30000;
        if let Some(id) = voice {
            a.voice(data, m, id, timer);
        }
        a.actor.step = step;
        Ok(true)
    }

    fn begin_battle(&mut self, data: &Resources, boss: bool) -> Result<()> {
        let a = &mut self.unit;
        if a.actor.step == 0 {
            a.clear_state();
            a.actor.think(0);
            a.actor.action_flags = 0;
            a.actor.flags |= 0x30000;
            a.actor.step = 1;
        }
        if a.actor.step == 1 {
            if boss {
                a.actor.flags |= 0x8000;
            } else if a.actor.flags & 0x8000 == 0 {
                a.model.hold(true);
                a.change_motion(data, 15, 8)?;
                a.actor.flags |= 0x30000;
                a.actor.step = 50;
                return Ok(());
            }
            a.actor.step = 2;
        }
        if a.actor.step == 2 {
            a.face_ready(1);
            a.actor.step = 3;
        }
        if a.actor.step == 3 && !a.model.blending() {
            a.model.hold(false);
            a.actor.flags &= !0x30000;
            a.actor.step = 4;
        }
        Ok(())
    }

    fn battle_active(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
    ) -> Result<bool> {
        if self.battle_keys(data, stage, player, m) {
            return Ok(true);
        }
        let buttons = self.state.buttons;
        let c = &mut self.unit.actor;
        if buttons & 2 != 0 && buttons & 0xf000 != 0 {
            c.change_action(2);
        } else if buttons & 2 == 0 && buttons & 0x1000 != 0 {
            c.change_action(3);
        } else if buttons & 2 == 0 && buttons & 0xa000 != 0 {
            c.status_delay = 0;
            c.change_action(4);
        } else {
            return self.enemy_item(data);
        }
        Ok(true)
    }

    pub fn battle_action(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &self.unit.actor;
        if c.action != 1 {
            return self.battle_move(roster, data, stage, player, m);
        }
        let boss = match c.definition {
            2 => c.guard.mode != 45,
            3..=14 => true,
            _ => false,
        };
        if c.step <= 3 {
            self.begin_battle(data, boss)?;
            if !matches!(self.unit.actor.step, 4 | 5) {
                return Ok(());
            }
        }
        let step = self.unit.actor.step;
        if matches!(step, 4 | 5) && self.battle_command(roster, data, player, m, timer, boss)? {
            return Ok(());
        }
        match step {
            4 => {
                if self.battle_active(data, stage, player, m)? {
                    self.unit.actor.flags |= 0x20000;
                }
            }
            5 | 10 | 12 | 15..=17 if !boss || step < 15 => {
                if step >= 12 {
                    self.look_target(roster, player, 0.1);
                }
                if self.unit.motion_end() {
                    if matches!(step, 15 | 16) {
                        self.unit
                            .change_motion(data, if step == 15 { 0x92 } else { 0x93 }, 0)?;
                        self.unit.actor.step += 1;
                    } else {
                        self.unit
                            .change_motion(data, 0, if step == 12 { 4 } else { 8 })?;
                        self.unit.actor.step = 2;
                    }
                }
            }
            50 | 51 if !boss => {
                if step == 50 && self.unit.motion_event < 0 {
                    self.unit.actor.flags |= 0x8000;
                    self.unit.actor.step = 51;
                }
                if self.unit.model.index < 16 && self.stealth(data, stage, player, m)? {
                    let a = &mut self.unit;
                    a.actor.flags |= 0x38000;
                    if a.weapons.restore & 1 == 0 {
                        a.weapons.event(Event::Weapon(true), &a.actor, &mut a.model);
                    }
                } else if self.unit.motion_end() {
                    self.unit.actor.flags |= 0x8000;
                    self.unit.change_motion(data, 0, 10)?;
                    self.unit.actor.step = 2;
                }
            }
            _ => self.unit.actor.step = 0,
        }
        Ok(())
    }

    fn battle_move(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
    ) -> Result<()> {
        let buttons = self.state.buttons;
        let action = self.unit.actor.action;
        if action == 2 && self.unit.actor.step == 1 && self.unit.actor.flags & 0x80000000 != 0 {
            self.look_target(roster, player, 0.1);
        }
        let a = &mut self.unit;
        let def = data.character(&a.actor);
        let start = a.actor.step == 0;
        let motion = match action {
            2 if buttons & 0x4000 != 0 => 4,
            2 if buttons & 0x8000 != 0 => 6,
            2 if buttons & 0x2000 != 0 => 5,
            2 => 3,
            3 if a.actor.animal() && buttons & 1 != 0 => {
                a.move_speed = data.definition.run;
                1
            }
            3 => {
                a.move_speed = if buttons & 4 != 0 { def.walk } else { def.run };
                if self.state.escape_state == 1 {
                    11
                } else if buttons & 4 != 0 {
                    3
                } else {
                    1
                }
            }
            _ if buttons & 0x2000 != 0 => 5,
            _ => 6,
        };
        // movementMotion shares the short that Ene_SuperJump reads as jumpType.
        if start || a.move_mode != motion {
            a.move_mode = motion;
            a.change_motion(data, motion.into(), 4)?;
            if action == 2 {
                let yaw = a.actor.rotation.y;
                (a.action_facing, a.move_speed) = match motion {
                    4 => (yaw, -def.backpedal),
                    5 => (wrap(FRAC_PI_2 + yaw), def.strafe),
                    6 => (wrap(yaw - FRAC_PI_2), def.strafe),
                    _ => (yaw, def.lock_run),
                };
            } else if start && action == 4 {
                // Changing turn clips in step 1 keeps the original speed.
                a.action_facing = if motion == 5 {
                    0.66 * def.turn
                } else {
                    -0.66 * def.turn
                };
            }
            a.actor.step = 1;
        }
        if action == 3 {
            if buttons & 0x8000 != 0 {
                a.turn(-def.turn);
            }
            if buttons & 0x2000 != 0 {
                a.turn(def.turn);
            }
            a.add_movement(a.actor.rotation.y, a.move_speed);
        } else if action == 2 {
            a.add_movement(a.action_facing, a.move_speed);
        }
        if (action != 4
            && self.state.buttons & 0x20 != 0
            && self.attempt_grab(data, stage, player, m))
            || self.battle_keys(data, stage, player, m)
        {
            return Ok(());
        }
        let a = &mut self.unit;
        let moving = buttons & 0xf000 != 0;
        match action {
            2 if !moving => a.return_neutral(data, 0)?,
            2 if buttons & 2 == 0 => a.actor.change_action(3),
            3 | 4 if moving && buttons & 2 != 0 => a.actor.change_action(2),
            3 if buttons & 0x1000 == 0 => a.return_neutral(data, 0)?,
            4 if buttons & 0xa000 == 0 => a.return_neutral(data, 0)?,
            4 => a.turn(a.action_facing),
            _ => (),
        }
        Ok(())
    }
}

impl Enemy {
    pub(super) fn battle_step(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
    ) -> Result<()> {
        let a = &mut self.unit;
        let action = a.actor.action;
        let root_only =
            matches!(a.actor.definition, 5 | 6) || (a.actor.definition == 2 && action != 0xb);
        if a.actor.step == 0 {
            if !root_only {
                a.move_speed = if action == 0xc { -12. } else { 12. };
            }
            a.actor.flags |= 0x30000;
            a.actor.action_flags2 |= 8;
            a.change_motion(data, 0x65 + action - 0xb, 0)?;
            a.actor.step = 1;
        } else if a.actor.step == 1 {
            if !root_only && a.model.index < 25 {
                let yaw = a.actor.rotation.y;
                let angle = match action {
                    0xd => wrap(yaw - FRAC_PI_2),
                    0xe => wrap(yaw + FRAC_PI_2),
                    _ => yaw,
                };
                a.add_movement(angle, a.move_speed);
                a.move_speed *= 0.96;
            }
            if a.model.index >= 23 {
                a.actor.action_flags2 &= !8;
            }
            if a.motion_end() {
                a.return_neutral(data, 1)?;
            }
        }
        if a.actor.flags & 0x80000000 != 0 {
            self.look_target(roster, player, 0.1);
        }
        if !root_only {
            let a = &mut self.unit;
            if action == 0xb && self.state.buttons & 0x1000 != 0 {
                if a.matched_commands & 0x100 != 0 {
                    a.actor.change_action(0x16);
                } else if a.matched_commands & 2 != 0 {
                    a.actor.change_action(0x34);
                }
            } else if action == 0xc
                && a.matched_commands & 1 != 0
                && self.state.buttons & 0x4000 != 0
                && data.character(&a.actor).actions[0x35]
            {
                a.actor.change_action(0x35);
            }
        }
        Ok(())
    }
}
