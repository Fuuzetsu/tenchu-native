//! BS16 and BS17 three-hit strings, guarded slides, quake and poison.
use super::sequence::{BLEND, CLIP, CONTINUE, FOLLOWUP, NEXT_PHASE, NEXT_READER, NEXT_WINDOW};
use super::*;

const COMBAT: u32 = 1228;
const FRAME: u32 = MODEL + 96;
const SLIDE: u32 = 892;
const TIMER: u32 = WORK + 52;
const HITS: u32 = WORK + 80;
const SOUND: u32 = 28;
const QUAKE: u32 = 110;
const WAVE: u32 = 111;
const LAST_WAVE: u32 = 113;
const SHAKE: u32 = 114;
const CLOUD: u32 = 115;
const PULSE: u32 = 116;
const STOP: u32 = 117;

impl Player<'_, '_> {
    pub(super) fn start_strike(&mut self) -> Result<()> {
        self.change(STATE, 0, 0x100)?;
        self.change(FLAGS, 0, 32)?;
        self.change(COMBAT, 0, 0x10000)
    }

    pub(super) fn clear_strike(&mut self) -> Result<()> {
        self.change(STATE, 0x100, 0)?;
        self.change(FLAGS, 32, 0)?;
        self.change(COMBAT, 0x10000, 0)
    }

    fn end_strike(&mut self, blend: u8) -> Result<u32> {
        if self.has(FLAGS, ENDED)? {
            self.clear_strike()?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(blend)?;
        }
        Ok(0)
    }

    pub(super) fn slide_hit(&mut self, first: i32, last: i32, damping: f32) -> Result<()> {
        if (first..=last).contains(&self.read::<i32>(FRAME)?) {
            let speed = self.read::<f32>(SLIDE)?;
            self.slide_forward(speed)?;
            self.write(SLIDE, speed * damping)?;
        }
        Ok(())
    }

    pub(super) fn boss_hit(&mut self, bs17: bool) -> Result<u32> {
        if self.has(832, X)? {
            let [window, next, phase] = self.scene.args;
            self.write(CLIP, 115 + phase)?;
            self.write(NEXT_READER, next)?;
            self.write(NEXT_WINDOW, window)?;
            self.write(NEXT_PHASE, phase as u16)?;
            self.write(FOLLOWUP, CONTINUE)?;
            self.write(BLEND, 10i32)?;
            match (bs17, phase) {
                (false, 2) => self.write(SLIDE, 4f32)?,
                (true, 3) => self.write(SLIDE, 8f32)?,
                _ => {}
            }
            self.write(HITS, self.read::<i16>(HITS)?.wrapping_add(1))?;
        }
        Ok(0)
    }

    pub(super) fn boss_combo(&mut self, resume: u32, bs17: bool) -> Result<u32> {
        let [window, reader, turn] = self.scene.args;
        if resume != 0 {
            return self.attack_chain(op::GuardChain, resume, self.ram.read(turn)?);
        }
        let index = match self.read::<i16>(PHASE)? {
            0 => {
                self.initial_combo(reader, window, 0)?;
                Some(8)
            }
            1..=3 => match self.read::<i32>(ANIMATION)? {
                116 => Some(8),
                117 => {
                    if !bs17 {
                        self.slide_hit(19, 25, 0.9)?;
                    }
                    Some(9)
                }
                118 => Some(10),
                _ => None,
            },
            _ => None,
        };
        if let Some(i) = index {
            self.write(EVENTS, actions::handler(self.ram, self.actor, 32, i)?)?;
            if bs17 && i == 10 {
                self.slide_hit(20, 26, 0.9)?;
            }
        }
        self.events(self.read(EVENTS)?)
    }

    pub(super) fn quake(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.start_strike()?;
            self.write(TIMER, 0i16)?;
            self.play(121, 8)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != SOUND {
                match self.read::<i32>(FRAME)? {
                    2 => return self.call_out(SOUND, 0xd7b),
                    28 => return self.call_out(SOUND, 33),
                    47 => return self.call_out(SOUND, 0xd86),
                    _ => {}
                }
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(122, 0)?;
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 {
            match resume {
                SHAKE => self.phase(3)?,
                QUAKE if self.scene.args[1] != 0 => return Ok(SHAKE),
                LAST_WAVE => return Ok(SHAKE),
                QUAKE..LAST_WAVE => {
                    let angle = (resume - QUAKE) as f32 * 2.0943952;
                    return self.call_out(WAVE + (resume - QUAKE), angle.to_bits());
                }
                _ => {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.play(123, 0)?;
                    return Ok(QUAKE);
                }
            }
        }
        if self.read::<i16>(PHASE)? == 3 {
            if !self.spell_ready(80, 66)? {
                return Ok(0);
            }
            self.play(124, 0)?;
            self.phase(4)?;
        }
        if self.read::<i16>(PHASE)? == 4 {
            return self.end_strike(70);
        }
        Ok(0)
    }

    pub(super) fn guard_rush(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.start_strike()?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(119, 8)?;
            strikes::guard(self.ram, self.actor, true)?;
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != SOUND && self.read::<i32>(FRAME)? == 2 {
                return self.call_out(SOUND, 0xd7b);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(120, 0)?;
            strikes::guard(self.ram, self.actor, false)?;
            self.write(SLIDE, 60f32)?;
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 {
            if resume != PLAY {
                self.slide_hit(14, 24, 0.95)?;
                return self.motion_events(7);
            }
            return self.end_strike(70);
        }
        Ok(0)
    }

    pub(super) fn poison_cloud(&mut self, resume: u32) -> Result<u32> {
        let ticks = if self.scene.pal != 0 { 50 } else { 60 };
        if self.read::<i16>(PHASE)? == 0 {
            if resume != SOUND {
                self.start_strike()?;
                self.write(TIMER, 0i16)?;
                self.play(119, 8)?;
                return self.call_out(SOUND, 0xd79);
            }
            strikes::guard(self.ram, self.actor, true)?;
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != CLOUD {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                strikes::guard(self.ram, self.actor, false)?;
                self.play(120, 0)?;
                return self.call_out(CLOUD, ticks);
            }
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 {
            if resume != STOP {
                if resume != PULSE {
                    target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                    if self.read::<i16>(TIMER)? % 16 == 0 {
                        return Ok(PULSE);
                    }
                }
                if !self.spell_ready(60, 50)? {
                    return Ok(0);
                }
                self.play(121, 0)?;
                return Ok(STOP);
            }
            self.phase(3)?;
        }
        if self.read::<i16>(PHASE)? == 3 {
            return self.end_strike(70);
        }
        Ok(0)
    }

    pub(super) fn poison_rush(&mut self, mut resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.prepare_spell(0x20)?;
            self.write(SLIDE, 6.8f32)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(122, 6)?;
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != PLAY {
                return self.motion_events(15);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            actions::release(self.ram, self.actor, false)?;
            self.play(123, 0)?;
            self.phase(2)?;
            resume = 0;
        }
        if self.read::<i16>(PHASE)? == 2 {
            if resume == 0 {
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                if self.read::<i32>(FRAME)? == 0 {
                    return self.call_out(SOUND, 0xd89);
                }
            }
            if resume != PLAY {
                return self.motion_events(11);
            }
            self.slide_forward(self.read(SLIDE)?)?;
            if !self.spell_ready(120, 100)? {
                return Ok(0);
            }
            self.play(124, 0)?;
            self.phase(3)?;
        }
        if self.read::<i16>(PHASE)? == 3 {
            return self.end_strike(52);
        }
        Ok(0)
    }
}
