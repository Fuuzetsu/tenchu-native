//! BS00 attacks count logic ticks between clips. The fan fires on
//! animation frame multiples, including repeated visits to the same frame.
use super::*;

const COMBAT: u32 = 1228;
const TIMER: u32 = WORK + 52;
const STEP: u32 = WORK + 54;
const FRAME: u32 = MODEL + 96;
const SOUND: u32 = 28;
const ICE: u32 = 107;
const ROCK: u32 = 108;
const THUNDER: u32 = 109;

impl Player<'_, '_> {
    pub(super) fn prepare_spell(&mut self, flags: u32) -> Result<()> {
        self.change(STATE, 0, 0x100)?;
        self.change(FLAGS, 0, flags)?;
        self.change(COMBAT, 0, 0x10000)?;
        self.write(TIMER, [0i16; 2])?;
        self.write(FRAMES, 0i16)
    }

    pub(super) fn finish_spell(&mut self) -> Result<u32> {
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, 0x100, 0)?;
            self.change(FLAGS, 0x20, 0)?;
            self.change(COMBAT, 0x10000, 0)?;
            self.finish(52)?;
        }
        Ok(0)
    }

    fn begin_spell(&mut self, clip: u32, flags: u32) -> Result<()> {
        self.prepare_spell(flags)?;
        self.play(clip, 8)?;
        self.phase(1)
    }

    pub(super) fn spell_ready(&mut self, normal: i16, pal: i16) -> Result<bool> {
        let ticks = self.read::<i16>(TIMER)?.wrapping_add(1);
        self.write(TIMER, ticks)?;
        Ok(ticks >= if self.scene.pal != 0 { pal } else { normal })
    }

    pub(super) fn ice_fan(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.begin_spell(116, 32)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume == 0 && self.read::<i32>(FRAME)? == 6 {
                return self.call_out(SOUND, 48);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(117, 0)?;
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 {
            if resume != SOUND || self.scene.args[0] != 0xd68 {
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                if !self.spell_ready(15, 12)? {
                    return Ok(0);
                }
                self.play(118, 0)?;
                return self.call_out(SOUND, 0xd68);
            }
            self.phase(3)?;
        }
        match self.read::<i16>(PHASE)? {
            3 if self.has(FLAGS, ENDED)? => {
                self.play(119, 0)?;
                self.phase(4)?;
            }
            4 => {
                let step = self.read::<i16>(STEP)?;
                if resume == ICE {
                    self.write(STEP, step.wrapping_add(1))?;
                } else if self.read::<i32>(FRAME)? % 5 == 0 && step < 5 {
                    let yaw = wrap(
                        (f32::from(step) * 22.5 - 45.) * 0.017453292 + self.read::<f32>(HEADING)?,
                    );
                    return self.call_out(ICE, yaw.to_bits());
                }
                return self.finish_spell();
            }
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn rocks(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.begin_spell(120, 32)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != ROCK {
                if resume == 0 {
                    match self.read::<i32>(FRAME)? {
                        4 => return self.call_out(SOUND, 33),
                        41 => return self.call_out(SOUND, 0xd88),
                        _ => {}
                    }
                }
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.play(121, 0)?;
                return Ok(ROCK);
            }
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 {
            if !self.spell_ready(90, 75)? {
                return Ok(0);
            }
            self.play(122, 0)?;
            self.phase(3)?;
        }
        if self.read::<i16>(PHASE)? == 3 {
            return self.finish_spell();
        }
        Ok(0)
    }

    pub(super) fn thunder(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.begin_spell(123, 0x2020)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != THUNDER {
                if resume == 0 && self.read::<i32>(FRAME)? == 16 {
                    return self.call_out(SOUND, 67);
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.change(FLAGS, 0x2000, 0)?;
                self.play(124, 0)?;
                return Ok(THUNDER);
            }
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 {
            return self.finish_spell();
        }
        Ok(0)
    }
}
