//! BS21 turns after a grab. The longer capture has separate recovery
//! clips for the uninterrupted attack and a victim leaving early.
use super::*;

const FLASH: u32 = 150;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn bs21_grab(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.change(COMBAT, 0, 0x30040)?;
            self.change(FLAGS, 0x400, 0x400020)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.change(MOTION, 0, 1)?;
            self.play(189, 6)?;
            self.phase(1)?;
        } else if matches!(phase, 1 | 2) {
            if phase == 1 && self.read::<i32>(FRAME)? >= 2 {
                if resume == 0 {
                    return self.call_out(VOICE, 19);
                }
                self.phase(2)?;
            }
            if self.has(FLAGS, ENDED)? {
                self.change(COMBAT, 0x30040, 0)?;
                self.change(FLAGS, 0x400000, 0)?;
                self.turn(PI)?;
                actions::release(self.ram, self.actor, true)?;
                self.change(MOTION, 1, 0)?;
                self.rest(0)?;
            }
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn bs21_capture(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                if resume == 0 {
                    actions::behavior(self.ram, self.actor, 6)?;
                    self.write(STATE, 0x4000000u32)?;
                    self.change(COMBAT, 0, 0x30040)?;
                    self.change(FLAGS, 0, 32)?;
                    strikes::end(self.ram, self.actor)?;
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.play(193, 8)?;
                    return self.call_out(SOUND, 5);
                }
                self.phase(1)?;
            }
            1 => {
                if resume == 0 && self.read::<i32>(FRAME)? == 7 {
                    return Ok(FLASH);
                }
                if resume != PLAY {
                    return self.motion_events(15);
                }
                let target = self.read::<u32>(SUBJECT)?;
                if self.ram.read::<u32>(target + ACTION)? != 39 {
                    self.phase(100)?;
                } else if self.has(FLAGS, ENDED)? {
                    stealth::unpair(self.ram, self.actor)?;
                    self.change(MOTION, 0, 0x300)?;
                    self.change(COMBAT, 0x30040, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(59)?;
                }
            }
            100 | 101 => {
                if phase == 100 {
                    actions::release(self.ram, self.actor, false)?;
                    self.play(5, 8)?;
                    self.phase(101)?;
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(COMBAT, 0x30040, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    self.change(MOTION, 0, 0x101)?;
                    self.finish(52)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
