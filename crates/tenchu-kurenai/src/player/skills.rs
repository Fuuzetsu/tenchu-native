//! Character-specific skills use the same thirteen save bits for both players.
use super::{Player, Resources};
use crate::{
    input::{CIRCLE, CROSS, L3, R1, SQUARE},
    math::{sin_cos, wrap},
    mission::Mission,
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{Result, kurenai::player::Hero};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Effect {
    Hit {
        id: u16,
        position: Option<Vec3>,
        direction: Option<Vec3>,
    },
    Fade {
        kind: u8,
        frames: i16,
    },
    Konoha {
        position: Vec3,
        frames: i16,
    },
}

pub fn unlocked_abilities(hero: Hero, mask: u32) -> u32 {
    let mut abilities = ((mask & 0xff) << 8) | ((mask >> 8) & 1);
    abilities |= match hero {
        Hero::Rin => ((mask >> 8) & 0xe) | ((mask & 0x1000) << 4),
        Hero::Ayame => (mask >> 5) & 0xf0,
    };
    abilities
}

impl Player {
    pub fn searching_map(&self) -> bool {
        self.actor.action_flags2 & 0x20000000000 != 0
    }

    pub(super) fn update_concealment(&mut self, m: &mut crate::mission::Mission) {
        if self.actor.status & 0x18 != 0 {
            self.actor.status_time = self.actor.status_time.wrapping_sub(1);
            if self.actor.status_time < 0 || self.actor.life < 1.0 {
                self.model.render_flags &= !0x20000;
                m.particles
                    .hit(111, self.actor.id, self.actor.position, Vec3::NEG_Y);
                self.effects.push(Effect::Hit {
                    id: 0x6f,
                    position: Some(self.actor.position),
                    direction: Some(Vec3::NEG_Y),
                });
                m.hit_events.push(self.actor.sound_event(0x3e));
                self.actor.status &= !0x18;
            } else {
                self.model.render_flags |= 0x20000;
            }
        }
    }

    pub(super) fn crouch_skill(&mut self, moving: bool) -> bool {
        if self.input.buttons.held & R1 == 0 {
            return false;
        }
        let down = self.input.buttons.buffered;
        if down & CIRCLE != 0
            && ((self.actor.abilities & 2 != 0 && self.actor.status & 0x10 == 0)
                || self.actor.abilities & 0x20 != 0)
        {
            self.actor.change_action(0x3b);
        } else if down & L3 != 0 && self.actor.abilities & 0x40 != 0 {
            self.actor.change_action(0x39);
        } else if !moving
            && down & L3 != 0
            && self.actor.abilities & 0x10000 != 0
            && self.actor.status & 0x10 == 0
        {
            self.actor.change_action(0x38);
        } else {
            return false;
        }
        true
    }

    fn search_map(&mut self, data: &Resources) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.action_flags2 |= 8;
                self.change_motion(data, 11, 4)?;
                self.actor.action_flags2 |= 0x20000000000;
                self.model.hold(true);
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 12, 4)?;
                self.model.hold(false);
                self.actor.step = 2;
            }
            2 if self.input.buttons.held & (R1 | CIRCLE) != (R1 | CIRCLE) => {
                self.actor.action_flags2 &= !0x20000000000;
                self.change_motion(data, 13, 4)?;
                self.model.hold(true);
                self.actor.step = 3;
            }
            3 if self.motion_end() => {
                self.change_motion(data, 106, 0)?;
                self.actor.change_action(8);
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn search_or_whistle(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if data.definition.hero == Hero::Ayame {
            return self.search_map(data);
        }
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.action_flags2 |= 8;
                self.change_motion(data, 149, 4)?;
                self.actor.step = 1;
            }
            1 if self.model.index > 32 => {
                self.whistle_requested = true;
                self.play_whistle(m, timer);
                self.actor.step = 2;
            }
            1 if self.input.buttons.held & R1 == 0 => self.neutral_motion(data, 4, 4)?,
            1 | 2 if self.motion_end() => {
                self.change_motion(data, 106, 0)?;
                self.actor.change_action(8);
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn conceal(
        &mut self,
        data: &Resources,
        m: &mut crate::mission::Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.action_flags = 0;
                self.actor.action_flags2 |= 8;
                self.change_motion(data, 230, 2)?;
                self.model.hold(true);
                self.actor.step = 1;
            }
            1 | 2 => {
                if self.actor.step == 1 {
                    let (sin, cos) = sin_cos(self.actor.rotation.y);
                    let position = self.actor.stage_position - Vec3::new(sin, 0.0, cos) * 100.0;
                    if self.motion_event & 4 != 0 {
                        self.actor.action_flags2 |= 0x200;
                        self.motion_event &= !4;
                    }
                    if self.motion_event & 1 != 0 {
                        m.start_clash_flash(&self.actor, 4, 10);
                        m.conceal_effect(&self.actor, &self.model, position);
                        self.effects.push(Effect::Fade {
                            kind: 4,
                            frames: 10,
                        });
                        self.effects.push(Effect::Hit {
                            id: 156,
                            position: Some(position),
                            direction: Some(Vec3::NEG_Y),
                        });
                        self.motion_event &= !1;
                    }
                    if self.motion_event & 2 != 0 {
                        self.model.render_flags |= 0x20000;
                        self.actor.status |= 0x10;
                        self.actor.status_time =
                            (data.resolve(self.selected_motion)?.end as i16).wrapping_add(240);
                        m.leaf_hit(&self.actor, position);
                        self.effects.push(Effect::Konoha {
                            position,
                            frames: self.actor.status_time,
                        });
                        self.motion_event &= !2;
                    }
                }
                if self.motion_end() {
                    self.change_motion(data, 231, 0)?;
                    self.actor.step = 3;
                }
            }
            3 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }

    pub(super) fn hide_run(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut crate::mission::Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        const LIMIT: f32 = 0.034906585;
        let down = self.input.buttons.buffered;
        let turn = wrap(self.move_direction - self.actor.rotation.y);
        match self.actor.step {
            0 => {
                self.actor.think(0);
                self.actor.action_flags2 |= 8;
                self.camera_action = 3;
                self.change_motion(data, 9, 4)?;
                self.model.hold(false);
                self.actor.command_speed = 18.0;
                self.actor.command_damping = 0.98;
                self.air.steer_delay = 30;
                m.particles
                    .dash(&self.actor, &self.model, 0, m.selection.current_costume);
                self.effects.push(Effect::Hit {
                    id: 73,
                    position: None,
                    direction: None,
                });
                self.actor.step = 1;
                return Ok(());
            }
            1 => {
                if down & SQUARE != 0 {
                    if self.stealth_or_down(data, stage, m, timer) {
                        return Ok(());
                    }
                    self.actor.action_flags &= !2;
                    self.actor.change_action(52);
                    return Ok(());
                }
                self.air.steer_delay = self.air.steer_delay.wrapping_sub(1);
                if self.air.steer_delay < 0 || down & CIRCLE != 0 {
                    self.change_motion(data, 10, 2)?;
                    self.model.hold(true);
                    self.actor.command_speed = 13.0;
                    self.actor.command_damping = 0.93;
                    self.actor.step = 2;
                } else if turn.abs() <= 0.75 * PI {
                    if down & CROSS != 0 && turn.abs() >= LIMIT {
                        self.actor.change_action(if turn < 0.0 { 17 } else { 18 });
                    } else {
                        self.turn(turn.clamp(-LIMIT, LIMIT));
                    }
                }
            }
            2 => {
                if down & CROSS != 0 {
                    if turn.abs() >= LIMIT {
                        self.actor.change_action(if turn < 0.0 { 17 } else { 18 });
                    }
                } else if down & SQUARE != 0 {
                    if self.stealth_or_down(data, stage, m, timer) {
                        return Ok(());
                    }
                    self.actor.change_action(51);
                    return Ok(());
                } else if self.motion_end() || down & R1 != 0 {
                    self.change_motion(data, 106, 4)?;
                    self.actor.change_action(8);
                    return Ok(());
                }
            }
            _ => (),
        }
        self.add_movement(self.actor.rotation.y, self.actor.command_speed);
        self.actor.command_speed *= self.actor.command_damping;
        Ok(())
    }
}
