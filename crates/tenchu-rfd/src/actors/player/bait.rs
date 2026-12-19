//! Human and animal bait actions. Humans may change animation after
//! pickup. EM12 can reach both triggers in the same tick.
use super::*;
use crate::items::world;
use tenchu_assets::darkness::motions::Bites;
const SOUND: u32 = 28;
const BAIT_EFFECT: u32 = 157;
const FRAME: u32 = MODEL + 96;

impl Player<'_, '_> {
    fn take_bait(&mut self, alternate: bool, resume: u32) -> Result<bool> {
        if resume != 0 {
            return Ok(false);
        }
        world::give(self.ram, self.read(804)?, self.actor, self.scene.args[0])?;
        if alternate {
            self.channel(1, 7, 1)?;
        }
        Ok(alternate)
    }
    fn consume_bait(&mut self, resume: u32, phase: i16) -> Result<Option<u32>> {
        if resume != BAIT_EFFECT {
            world::retire_held(self.ram, self.actor)?;
            let effect = if self.rng.below(3) == 1 { 4 } else { 15 };
            return self.call_out(BAIT_EFFECT, effect).map(Some);
        }
        self.write(1346, 1u8)?;
        self.phase(phase)?;
        self.channel(1, 2, 1)?;
        Ok(None)
    }
    fn cancel_bait(&mut self) -> Result<()> {
        actions::release(self.ram, self.actor, false)?;
        self.action(0)?;
        self.change(STATE, 0x40000, 0)
    }
    fn finish_bait(&mut self) -> Result<()> {
        self.change(FLAGS, 32, 0)?;
        self.change(STATE, 0x40000, 0)?;
        actions::release(self.ram, self.actor, false)?;
        self.finish(46)
    }
    fn begin_bait(&mut self) -> Result<()> {
        self.change(FLAGS, 64, 32)?;
        self.write(STATE, 0x40000u32)?;
        actions::behavior(self.ram, self.actor, 8)
    }
    pub(super) fn bait(&mut self, data: &Bites, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.begin_bait()?;
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.write(CAMERA, 0i32)?;
                let alternate = matches!(self.kind::<u8>(0)?, 48 | 51 | 65 | 110);
                self.write(WORK, if alternate { 2i32 } else { 0 })?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(if alternate { 52 } else { 51 }, 0)?;
                self.phase(1)?;
            }
            1 => {
                let alternate = self.read::<i32>(WORK)? == 2;
                if self.read::<i32>(FRAME)? >= data.ordinary[usize::from(alternate)][0] {
                    if self.take_bait(alternate, resume)? {
                        return self.call_out(SOUND, 0xc17);
                    }
                    self.phase(if self.read::<i32>(ANIMATION)? == 52 {
                        3
                    } else {
                        2
                    })?;
                }
            }
            2 if self.has(FLAGS, ENDED)? => {
                self.play(52, 0)?;
                self.phase(3)?;
            }
            phase @ (3 | 4) => {
                if phase == 3 {
                    let alternate = self.read::<i32>(WORK)? == 2;
                    if self.read::<i32>(FRAME)? >= data.ordinary[usize::from(alternate)][1]
                        && let Some(event) = self.consume_bait(resume, 4)?
                    {
                        return Ok(event);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.finish_bait()?;
                    return Ok(0);
                }
            }
            _ => {}
        }
        if self.has(HELD, B)? {
            self.cancel_bait()?;
        }
        Ok(0)
    }
    pub(super) fn em12_bait(&mut self, data: &Bites, resume: u32) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.begin_bait()?;
            self.reset_anchors()?;
            self.play(52, 0)?;
            self.write(CAMERA, 0i32)?;
            self.write(WORK, if self.kind::<u8>(0)? == 79 { 2i32 } else { 0 })?;
            self.phase(1)?;
            return Ok(0);
        }
        let alternate = self.read::<i32>(WORK)? == 2;
        let [take, eat] = data.bait[usize::from(alternate)];
        let frame = self.read::<i32>(FRAME)?;
        if phase == 1 && frame >= take {
            if self.take_bait(alternate, resume)? {
                return self.call_out(SOUND, 0xc17);
            }
            phase += 1;
            self.phase(phase)?;
        }
        if matches!(phase, 1 | 2) && frame >= eat {
            phase += 1;
            if let Some(event) = self.consume_bait(resume, phase)? {
                return Ok(event);
            }
        }
        if (1..=3).contains(&phase) && self.has(HELD, B)? {
            self.cancel_bait()?;
        } else if (1..=4).contains(&phase) && self.has(FLAGS, ENDED)? {
            self.finish_bait()?;
        }
        Ok(0)
    }
}
