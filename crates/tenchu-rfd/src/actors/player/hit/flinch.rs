//! Standing and airborne damage both interrupt the current attack.
//! During a flinch the player can recover early or take another hit.
use super::*;

const REACTION: u32 = WORK + 36;
const IMPACT_FRAME: u32 = WORK + 38;
const FIRST: u32 = 44;
const REPEAT: u32 = 45;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn begin_hit(&mut self, falling: bool) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(STATE, if falling { 0x801200u32 } else { 0x1000 })?;
        self.write(CAMERA, 0i32)?;
        self.change(MODEL + 212, 0, 0x40000000)?;
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, !falling)?;
        }
        self.restore_heading()?;
        if falling {
            self.change(FLAGS, 0x21f1f40, 0x20a0)?;
            end_attack(self.ram, self.actor)?;
            self.change(FLAGS, 0, 32)?;
            self.change(MOTION, 0, 1)?;
            self.change(MODEL + 212, 0x60000, 0)?;
            idle(self.ram, self.actor, self.scene.idle)?;
            self.write(DECAY, 0f32)?;
            self.write(DROP_SPEED, 7.7f32)?;
            self.write(REACTION_DELAY, 0i16)?;
        } else {
            self.change(FLAGS, 0, 32)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.change(FLAGS, !0x7de6f0bf, 0)?;
            self.change(MOTION, 1, 0)?;
            self.change(MODEL + 212, 0x60000, 0)?;
            self.change(COMBAT, 64, 0)?;
            end_attack(self.ram, self.actor)?;
            self.write(IMPACT_FRAME, 0i16)?;
            self.write(DRIFT, 0f32)?;
            self.write(REACTION_DELAY, if self.scene.pal != 0 { 12i16 } else { 15 })?;
            idle(self.ram, self.actor, self.scene.idle)?;
        }
        recover(self.ram, self.actor, self.scene.enemies)?;
        strikes::guard(self.ram, self.actor, false)
    }

    pub(super) fn wait_reaction(&mut self) -> Result<()> {
        let remaining = self.read::<i16>(REACTION_DELAY)?.wrapping_sub(1);
        self.write(REACTION_DELAY, remaining)?;
        if remaining <= 0 {
            self.phase(2)?;
            if self.has(COMBAT, 0x8000)? {
                self.change(COMBAT, 0, 0x80000000)?;
            }
        }
        Ok(())
    }

    pub(super) fn hit_location(&self, source: u32) -> Result<(u8, u32)> {
        let high = self.read::<f32>(STAGE + 4)? - 30. > self.ram.read::<f32>(source + 116)?;
        Ok(if !self.has(COMBAT, FRONT)? {
            (2, 9)
        } else if high {
            (0, 9)
        } else {
            (1, 20)
        })
    }

    pub(in crate::actors::player) fn flinch_clip(
        &mut self,
        simple: bool,
        next: u32,
    ) -> Result<u32> {
        let source = self.read::<u32>(SOURCE)?;
        self.write(HEADING - 4, 0f32)?;
        self.change(COMBAT, 0, 8)?;
        let damage = self.ram.read::<u32>(source + 148)?;
        let soft = damage & 1 == 0;
        self.write(SLIDE, 0f32)?;
        let (clip, joint, blend) = match damage & 0xf0000 {
            kind @ (0x50000 | 0xd0000) if !simple => {
                strikes::anchors(self.ram, self.actor)?;
                if kind == 0x50000 {
                    (55, 2, 66u8)
                } else {
                    (215, 9, 79)
                }
            }
            _ => {
                let (offset, joint) = self.hit_location(source)?;
                let (clip, blend) = if simple || soft { (23, 60) } else { (32, 63) };
                self.write(SLIDE, if offset == 2 { 9f32 } else { -9. })?;
                (clip + u32::from(offset), joint, blend + offset)
            }
        };
        self.write(LANDING, blend)?;
        self.write(REACTION, 0u8)?;
        self.react(next, clip, if soft { 8 } else { 9 }, joint, 0)
    }

    fn finish_flinch(&mut self) -> Result<()> {
        self.change(STATE, 0x1000, 0)?;
        actions::release(self.ram, self.actor, true)?;
        self.finish(self.read(LANDING)?)?;
        recover(self.ram, self.actor, self.scene.enemies)
    }

    pub(in crate::actors::player) fn flinch(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (_, FIRST) => return Ok(VIBRATE),
            (_, VIBRATE) => {
                delay(self.ram, self.actor, self.read(SOURCE)?)?;
                self.phase(1)?;
            }
            (_, REPEAT) => {}
            (0, _) => {
                self.begin_hit(false)?;
                let source = self.read::<u32>(SOURCE)?;
                let simple = self.ram.read::<u32>(source + 148)? & 0x800 == 0
                    && (3000..5100).contains(&self.read::<i16>(132)?);
                return self.flinch_clip(simple, FIRST);
            }
            (1, _) if !crate::arena::is_player(self.read::<u8>(915)?) => {
                self.wait_reaction()?;
            }
            (phase @ (1 | 2), _) => {
                if phase == 1 {
                    if self.read::<i32>(MODEL + 96)? <= 16 && self.ukemi_input(false, true)? {
                        self.write(REACTION_DELAY, 0i16)?;
                        self.write(REACTION, 0u8)?;
                        return Ok(0);
                    }
                    let remaining = self.read::<i16>(REACTION_DELAY)?;
                    if remaining > 0 {
                        self.write(REACTION_DELAY, remaining - 1)?;
                        self.write(REACTION, 0u8)?;
                    } else if self.read::<u8>(REACTION)? != 0 {
                        actions::release(self.ram, self.actor, false)?;
                        actions::anchor(self.ram, self.actor, self.scene.projection)?;
                        return self.flinch_clip(false, REPEAT);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.finish_flinch()?;
                    return Ok(0);
                }
            }
            _ => {}
        }
        let slide = self.read::<f32>(SLIDE)?;
        strikes::movement(self.ram, self.actor, self.read(HEADING)?, slide)?;
        self.write(SLIDE, slide * 0.87)?;
        Ok(0)
    }
}
