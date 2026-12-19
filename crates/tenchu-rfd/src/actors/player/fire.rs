use super::*;
use crate::effects::breath;

const EMITTER: u32 = 1388;
const RELEASE: u32 = 766;
const FRAME: u32 = MODEL + 96;
const COMBAT: u32 = 1228;
const SOUND: u32 = 28;

pub(crate) fn cancel_breath(ram: &mut Memory<'_>, actor: u32, manager: u32) -> Result<()> {
    let flame = ram.read::<u32>(actor + EMITTER)?;
    if flame != 0 {
        breath::stop(ram, manager, flame)?;
        ram.write(actor + EMITTER, bytes_of(&0u32))?;
    }
    Ok(())
}

impl Player<'_, '_> {
    pub(super) fn fire_breath(&mut self, resume: u32) -> Result<u32> {
        let pal = self.scene.pal != 0;
        let (first, duration, interval, hold, stop) = if pal {
            (34, 98, 13, 100 - 34, 12)
        } else {
            (41, 118, 16, 120 - 41, 15)
        };
        let manager = self.scene.args[1];
        loop {
            match self.read::<i16>(PHASE)? {
                0 => {
                    self.change(FLAGS, 0, 0x20)?;
                    self.change(COMBAT, 0, 0x30000)?;
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.play(119, 10)?;
                    self.write(RELEASE, 0i16)?;
                    self.write(FRAMES, 0i16)?;
                    self.phase(1)?;
                }
                1 if resume == SOUND => self.phase(2)?,
                1 if self.read::<i32>(FRAME)? >= first => {
                    let flame = breath::start(self.ram, manager, self.actor + MODEL, duration)?;
                    self.write(EMITTER, flame)?;
                    return Ok(SOUND);
                }
                2 if self.has(FLAGS, ENDED)? => {
                    self.play(120, 6)?;
                    self.phase(3)?;
                }
                3 if self.has(FLAGS, ENDED)? => {
                    let frames = self.read::<i16>(FRAMES)?.wrapping_add(1);
                    self.write(FRAMES, frames)?;
                    if frames < hold {
                        break;
                    }
                    self.play(121, 6)?;
                    self.phase(4)?;
                }
                4 if self.read::<i32>(FRAME)? >= stop => {
                    cancel_breath(self.ram, self.actor, manager)?;
                    self.phase(5)?;
                }
                5 if self.has(FLAGS, ENDED)? => {
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(71)?;
                    self.change(FLAGS, 0x20, 0)?;
                    self.change(COMBAT, 0x30000, 0)?;
                    break;
                }
                _ => break,
            }
        }
        target::turn_toward(self.ram, self.actor, pal)?;
        let time = self.read::<i16>(RELEASE)?;
        if time < duration && self.read::<u32>(EMITTER)? != 0 {
            self.write(RELEASE, time + 1)?;
            return Ok(u32::from((time + 1) % interval == 0));
        }
        Ok(0)
    }
}
