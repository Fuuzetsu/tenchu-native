//! A prone hit changes the recovery clip even if the victim has died.
//! Fire arrows instead hold a standing flinch through a second clip.
use super::*;

const START_FIRE: u32 = 47;
const ARROW_IMPACT: u32 = 48;
const PRONE_IMPACT: u32 = 49;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn hit_prone(&mut self, resume: u32) -> Result<u32> {
        let source = self.read::<u32>(SOURCE)?;
        let player = crate::arena::is_player(self.read::<u8>(915)?);
        match (self.read::<i16>(PHASE)?, resume) {
            (_, PRONE_IMPACT) => return Ok(VIBRATE),
            (_, VIBRATE) => {
                delay(self.ram, self.actor, source)?;
                self.change(FLAGS, 0, IN_EVENT)?;
                self.phase(1)?;
                self.write(FRAMES, 0i16)?;
                self.write(DELAY, 0i16)?;
                return Ok(0);
            }
            (0, 0) => {
                actions::behavior(self.ram, self.actor, 6)?;
                recover(self.ram, self.actor, self.scene.enemies)?;
                let drift = self.read::<f32>(DRIFT)?;
                if drift != 0. {
                    target::rotate(self.ram, self.actor, drift)?;
                }
                if self.has(FLAGS, ANCHORED)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                let cry = if self.read::<f32>(72)? < 1. {
                    -1
                } else if self.ram.read::<u32>(source + 148)? & 1 == 0 {
                    8
                } else {
                    9
                };
                let down = self.read::<u32>(KNOCKED_DOWN)? != 0;
                self.write(knockdown::GET_UP, if down { 44u32 } else { 42 })?;
                return self.react(PRONE_IMPACT, if down { 46 } else { 45 }, cry, 1, 0);
            }
            (1, 0) if self.read::<i16>(FRAMES)? == 0 => return self.events(self.scene.scripts[32]),
            _ => {}
        }
        self.knockdown(player, resume)
    }

    pub(in crate::actors::player) fn hit_fire_arrow(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (_, ARROW_IMPACT) => return Ok(START_FIRE),
            (_, START_FIRE) => {
                self.write(REACTION_DELAY, if self.scene.pal != 0 { 8i16 } else { 10 })?;
                recover(self.ram, self.actor, self.scene.enemies)?;
                self.phase(1)?;
            }
            (0, _) => {
                self.begin_hit(false)?;
                let (offset, joint) = self.hit_location(self.read(SOURCE)?)?;
                return self.react(ARROW_IMPACT, 32 + u32::from(offset), 9, joint, 0);
            }
            (1, _) => self.wait_reaction()?,
            (2, _) if self.has(FLAGS, ENDED)? => {
                actions::release(self.ram, self.actor, false)?;
                self.play(215, 6)?;
                self.phase(3)?;
            }
            (3, _) if self.has(FLAGS, ENDED)? => {
                self.change(STATE, 0x1000, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.finish(79)?;
                recover(self.ram, self.actor, self.scene.enemies)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
