//! Prayer motions use the animation's model for their timing and
//! sounds. The disguise itself depends on the actor's base appearance.
use super::*;
use tenchu_assets::darkness::motions::Disguises;

const STATUS: u32 = 914;
const APPEARANCE_TIME: u32 = 906;
const FADE_TIME: u32 = 908;
const DELAY: u32 = 1212;
const ACTION_ITEM: u32 = 1360;
const BARRIER: u32 = 70;
const CHANGE: u32 = 76;
const LIGHT: u32 = 77;
const APPEARANCE: u32 = 78;
const FIRE_RING: u32 = 79;

impl Player<'_, '_> {
    fn start_scroll(&mut self, item: u32) -> Result<()> {
        let action: Throw = self.ram.read(self.scene.args[2])?;
        let held = match item {
            17 => {
                self.write(STATE, 0x800u32)?;
                item
            }
            20 => {
                self.write(STATE, 0x40000000u32)?;
                u32::from(self.read::<u16>(ACTION_ITEM)?) - items::BASE as u32
            }
            _ => item,
        };
        self.change(FLAGS, 0, 32)?;
        self.play(218, self.read::<i16>(BLEND)? as u32)?;
        self.hold_projectile(&action, held, 0)?;
        if matches!(item, 17 | 20) {
            self.change(MOTION, 0, 1)?;
        }
        let model = self.throw_model(self.read(ANIMATION)?)?;
        if matches!(item, 15 | 43) {
            self.write(RELEASE, if model == 6 { 110u16 } else { 102 })?;
        }
        if item != 15 {
            let script = match model {
                6 => self.scene.scripts[45] + 24,
                9 if item != 43 => self.scene.scripts[46],
                _ => self.scene.scripts[44],
            };
            self.write(EVENTS, script)?;
        }
        self.phase(1)
    }

    pub(super) fn cast_scroll(&mut self, item: u32, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.start_scroll(item)?;
                return Ok(0);
            }
            1 if matches!(resume, BARRIER | FIRE_RING) => self.phase(2)?,
            1 if resume == 0
                && self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) =>
            {
                world::retire_held(self.ram, self.actor)?;
                return Ok(if item == 15 { FIRE_RING } else { BARRIER });
            }
            1 | 2 => {}
            _ => return Ok(0),
        }
        if item == 43 && resume != PLAY {
            return self.events(self.read(EVENTS)?);
        }
        if self.has(FLAGS, ENDED)? {
            self.finish(78)?;
        }
        Ok(0)
    }

    fn disguise(&mut self, disguises: &Disguises) -> Result<u32> {
        let hero = match self.kind::<u8>(1)? {
            6 => 1,
            9 => 2,
            _ => 0,
        };
        let choices = disguises[hero]
            .get(self.scene.stage as usize)
            .ok_or("Invalid RFD disguise stage")?;
        let index = if hero == 0 && self.scene.stage == 2 {
            self.rng.below(2) as usize + if self.scene.args[0] == 2 { 2 } else { 0 }
        } else {
            self.rng.below(4) as usize
        };
        self.call_out(APPEARANCE, u32::from(choices[index]))
    }

    fn scroll_status(&mut self, flag: u8) -> Result<()> {
        self.write(STATUS, self.read::<u8>(STATUS)? | flag)?;
        self.write(DELAY, if self.scene.pal != 0 { 25i16 } else { 30 })
    }

    pub(in crate::actors::player) fn scroll(
        &mut self,
        resume: u32,
        disguises: &Disguises,
    ) -> Result<u32> {
        let item = self.scene.args[1];
        if item == 15 {
            return self.cast_scroll(item, resume);
        }
        if resume == LIGHT {
            world::retire_held(self.ram, self.actor)?;
            self.phase(2)?;
            return Ok(0);
        }
        let pal = self.scene.pal != 0;
        match self.read::<i16>(PHASE)? {
            0 => self.start_scroll(item)?,
            1 if resume == 0 => return self.events(self.read(EVENTS)?),
            1 if resume == PLAY && self.has(FLAGS, ENDED)? => {
                return self.call_out(CHANGE, if pal { 75 } else { 90 });
            }
            1 if resume == CHANGE => {
                if item == 17 {
                    self.change(MODEL + 76, 0, 0x20000)?;
                    self.write(FADE_TIME, if pal { 750i16 } else { 900 })?;
                    self.scroll_status(8)?;
                } else {
                    self.change(MODEL + 76, 0, 0x1000)?;
                    self.phase(2)?;
                }
                return Ok(LIGHT);
            }
            2 if item == 20 => {
                if resume != APPEARANCE {
                    return self.disguise(disguises);
                }
                self.write(APPEARANCE_TIME, if pal { 1000i16 } else { 1200 })?;
                self.scroll_status(32)?;
                self.phase(3)?;
            }
            phase if phase == if item == 20 { 3 } else { 2 } => {
                let delay = self.read::<i16>(DELAY)?.wrapping_sub(1);
                self.write(DELAY, delay)?;
                if delay < 0 {
                    self.change(MOTION, 1, 0)?;
                    self.finish(78)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
