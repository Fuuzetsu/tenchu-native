//! EM08 ground attacks. A round of gunfire and a thrown item have
//! distinct recovery clocks, both advanced on the transition tick.
use super::*;
use crate::{
    actors::{Actors, chain},
    items::{pickup, spawn, world},
};
use sequence::{
    AIM, BLEND, CLIP, CONTINUE, COUNTERS, DELAY, FOLLOWUP, NEXT_PHASE, NEXT_READER, NEXT_WINDOW,
    READER,
};

const FRAME: u32 = MODEL + 96;
const SPEED: u32 = 892;
const TIMER: u32 = COUNTERS + 4;
const STEP: u32 = TIMER + 2;
const COMBAT: u32 = 1228;
const INTERACTION: u32 = 804;
const SOUND: u32 = standing::SOUND;

impl Player<'_, '_> {
    fn em08_start(&mut self, clip: u32) -> Result<()> {
        self.start_strike()?;
        self.write(TIMER, [0i16; 2])?;
        if clip != 124 {
            self.write(FRAMES, 0i16)?;
        }
        match clip {
            121 => self.write(MOTION, 1u32)?,
            124 => self.change(MOTION, 1, 0)?,
            _ => {}
        }
        self.play(clip, 8)?;
        self.phase(1)
    }

    fn em08_end(&mut self, blend: u8) -> Result<u32> {
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, 0x100, 0)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, 0x10000, 0)?;
            if blend == 51 {
                self.change(MOTION, 1, 0)?;
            }
            self.finish(blend)?;
        }
        Ok(0)
    }

    fn em08_repeat(&mut self, delay: i16, repeats: i16) -> Result<bool> {
        let step = self.read::<i16>(STEP)?;
        self.write(STEP, step.wrapping_add(1))?;
        if step < delay {
            return Ok(true);
        }
        let count = self.read::<i16>(FRAMES)?;
        self.write(FRAMES, count.wrapping_add(1))?;
        if count < repeats {
            if delay == 40 {
                self.play(122, 8)?;
            }
            self.write(TIMER, [0i16; 2])?;
            self.phase(1)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn em08_whirl(&mut self, resume: u32, actors: &mut Actors) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if !(0..=3).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.em08_start(124)?;
        }
        if phase <= 1 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(125, 0)?;
            self.write(76, 5f32)?;
            self.write(90, 5i16)?;
            strikes::visibility(self.ram, self.actor + MODEL, true, true)?;
            self.write(SPEED, if self.scene.pal != 0 { 4.8f32 } else { 4. })?;
            self.phase(2)?;
        }
        if phase <= 2 {
            if resume == 0 && self.read::<i32>(FRAME)? % 10 == 0 {
                return self.call_out(SOUND, 62);
            }
            let timer = self.read::<i16>(TIMER)?;
            if timer % 8 == 0 {
                let context: StrikeContext = self.ram.read(self.scene.args[1])?;
                actors.begin(
                    self.ram,
                    self.actor,
                    strikes::Strike {
                        hit: strikes::Damage {
                            mask: 0x10000,
                            power: self.read(76)?,
                            flags: 0,
                        },
                        impact: self.read(90)?,
                        final_phase: context.final_phase as i16,
                        codes: context.codes,
                        gauge: context.gauge,
                    },
                )?;
            }
            self.turn_at_speed(0.1)?;
            self.slide_forward(self.read(SPEED)?)?;
            self.write(TIMER, timer.wrapping_add(1))?;
            if timer < 120 {
                return Ok(0);
            }
            strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            strikes::end(self.ram, self.actor)?;
            self.play(126, 0)?;
            self.phase(3)?;
        }
        self.em08_end(50)
    }

    pub(super) fn em08_volley(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if !(0..=5).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.write(CAMERA, 6i32)?;
            self.em08_start(118)?;
        }
        if phase <= 1 {
            if resume == 0 {
                return self.motion_events(11);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(119, 0)?;
            self.phase(2)?;
        }
        if phase <= 2 {
            let timer = self.read::<i16>(TIMER)?;
            if resume != flight::SHOTS {
                if target::player(self.ram, self.actor)? {
                    target::request(
                        self.ram,
                        self.bodies,
                        op::StickTurn,
                        [self.actor, 0.02792527f32.to_bits(), 0, 0],
                    )?;
                } else {
                    self.turn_at_speed(0.1)?;
                }
                if timer % 10 == 0 {
                    return Ok(flight::SHOTS);
                }
            }
            self.write(TIMER, timer.wrapping_add(1))?;
            if timer < 45 {
                return Ok(0);
            }
            self.phase(3)?;
        }
        if phase <= 3 {
            self.play(117, 8)?;
            self.phase(4)?;
        }
        if phase <= 4 {
            if self.em08_repeat(20, 2)? {
                return Ok(0);
            }
            self.play(120, 0)?;
            self.phase(5)?;
        }
        if resume != SOUND && self.read::<i32>(FRAME)? == 18 {
            return self.call_out(SOUND, 3203);
        }
        self.em08_end(52)
    }

    pub(super) fn em08_throw(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if !(0..=4).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            self.em08_start(121)?;
        }
        if phase <= 2 {
            let factory: spawn::Factory = self.ram.read(self.scene.args[1])?;
            if phase <= 1 {
                let item = factory.spawn(self.ram, self.actor, 10009, 0)?;
                self.write(INTERACTION, item)?;
                if item != 0 {
                    self.ram.write(item + world::JOINT, bytes_of(&10i16))?;
                }
                self.phase(2)?;
            }
            if resume == SOUND {
                self.write(INTERACTION, 0u32)?;
                self.phase(3)?;
            } else {
                self.turn_at_speed(0.1)?;
                if self.read::<i32>(FRAME)? > 35 {
                    let item = self.read::<u32>(INTERACTION)?;
                    if item != 0 {
                        spawn::release(self.ram, item, factory.definitions)?;
                    }
                    return self.call_out(SOUND, 3205);
                }
            }
        }
        if phase <= 3 {
            if !self.has(FLAGS, ENDED)? || self.em08_repeat(40, 1)? {
                return Ok(0);
            }
            self.play(123, 0)?;
            self.phase(self.read::<i16>(PHASE)?.wrapping_add(1))?;
        }
        self.em08_end(51)
    }

    pub(super) fn em08_hit(&mut self) -> Result<u32> {
        if self.has(832, X)? {
            let [window, next, phase] = self.scene.args;
            self.write(CLIP, 116i32)?;
            if phase == 2 {
                self.write(READER, self.scene.idle)?;
            }
            self.write(NEXT_READER, next)?;
            self.write(NEXT_PHASE, phase as u16)?;
            self.write(FOLLOWUP, CONTINUE)?;
            self.write(NEXT_WINDOW, window)?;
        }
        Ok(0)
    }

    pub(super) fn em08_combo(&mut self, service: u32, resume: u32) -> Result<u32> {
        let [hooks, negative, positive] = self.scene.args;
        let [window, reader, combo, volley, japanese] = self.ram.read::<[u32; 5]>(hooks)?;
        if service == op::SelectEm08Attack {
            if resume == 0 {
                let ranged = self.has(HELD, RIGHT)?
                    && chain::directional(self.ram, self.actor, japanese != 0)?;
                self.write(UPDATE, if ranged { volley } else { combo })?;
            }
            if self.read::<u32>(UPDATE)? == volley {
                return self.em08_volley(resume);
            }
        }
        if resume == 0 {
            let phase = self.read::<i16>(PHASE)?;
            if phase == 0 {
                self.write(CLIP, 116i32)?;
                self.write(READER, reader)?;
                self.write(NEXT_WINDOW, window)?;
                self.write(COUNTERS, [0u32; 4])?;
                self.write(DELAY, 0u16)?;
                self.write(AIM, 1u16)?;
                self.write(BLEND, 0i32)?;
                self.write(SPEED, 15f32)?;
                if !target::player(self.ram, self.actor)? {
                    self.face_enemy()?;
                }
            }
            if matches!(phase, 0 | 2 | 3) {
                self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 32)?)?;
            }
            if (9..=14).contains(&self.read::<i32>(FRAME)?) {
                self.slide_forward(self.read(SPEED)?)?;
            }
            return self.events(self.read(EVENTS)?);
        }
        self.attack_chain(op::AttackChain, resume, [negative, positive])
    }

    pub(super) fn em08_pickup(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.change(FLAGS, 0, 32)?;
            actions::behavior(self.ram, self.actor, 5)?;
            self.play(50, 0)?;
            self.phase(1)?;
        }
        if matches!(phase, 0 | 1) {
            if resume == 0 {
                return self.call_out(SOUND, 21);
            }
            let [_, extras, stats] = self.scene.args;
            pickup::collect(self.ram, self.actor, self.read(INTERACTION)?, extras, stats)?;
            world::retire_held(self.ram, self.actor)?;
            self.phase(2)?;
            self.write(1212, if self.scene.pal != 0 { 16i16 } else { 20 })?;
        } else if phase == 2 {
            let time = self.read::<i16>(1212)?;
            self.write(1212, time.wrapping_sub(1))?;
            if time < 0 {
                self.change(FLAGS, 32, 0)?;
                if self.has(HELD, LEFT)? {
                    self.play(135, 4)?;
                    self.action(16)?;
                } else {
                    self.finish(45)?;
                }
            }
        }
        Ok(0)
    }
}
