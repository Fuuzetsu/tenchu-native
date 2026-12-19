//! BS06 only reacts to contact during frames 26 through 99. While the
//! counter is active the owner disappears, then drops back into play.
use super::*;

const WARP: u32 = 93;
const VOICE: u32 = 27;
const SOUND: u32 = 28;
const TIMER: u32 = 1212;
const HIDDEN: u32 = 0x82002000;
const COMBAT: u32 = 1228;

impl Player<'_, '_> {
    pub(super) fn charm_counter(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 if resume != VOICE => {
                actions::behavior(self.ram, self.actor, 6)?;
                if self.has(FLAGS, 0x10)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.change(FLAGS, 0, 0x20)?;
                self.play(11, 4)?;
                return self.call_out(VOICE, 4);
            }
            0 => self.phase(1)?,
            3 => {
                self.change(STATE, 0, 0x200)?;
                self.change(FLAGS, 0, HIDDEN)?;
                self.change(COMBAT, 0, 64)?;
                self.write(872, self.read::<f32>(604)?)?;
                self.write(TIMER, 30i16)?;
                self.phase(4)?;
            }
            _ => {}
        }
        match self.read::<i16>(PHASE)? {
            1 if resume == WARP => self.phase(3)?,
            1 | 2 => {
                if self.read::<i16>(PHASE)? == 1 {
                    if (26..100).contains(&self.read::<i32>(MODEL + 96)?) {
                        self.write(STATE, 0x1000000u32)?;
                        if self.read::<u32>(144)? != 0 {
                            return Ok(if self.read::<i8>(138)? != 0 { WARP } else { 0 });
                        }
                    } else {
                        self.write(STATE, 0u32)?;
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.rest(0)?;
                }
            }
            4 if resume != SOUND => {
                let timer = self.read::<i16>(TIMER)?.wrapping_sub(1);
                self.write(TIMER, timer)?;
                if timer < 0 {
                    return self.call_out(SOUND, 0xd33);
                }
            }
            4 if self.scene.args[0] == 0xd33 => return self.call_out(SOUND, 0xd5d),
            4 => {
                self.play(120, 0)?;
                self.change(FLAGS, HIDDEN, 0)?;
                self.change(COMBAT, 64, 0)?;
                actions::start(self.ram, self.actor)?;
                self.phase(5)?;
            }
            5 if actions::step(
                self.ram,
                self.actor,
                op::ActorDrop,
                0.,
                0.2,
                self.scene.pal != 0,
            )? != 0 =>
            {
                actions::finish(self.ram, self.actor)?;
                self.change(FLAGS, 0x2000000, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.rest(8)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
