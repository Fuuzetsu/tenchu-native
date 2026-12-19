//! Cover entries supply the animation, side and return state. Only a
//! standing throw chooses all three here.
use super::*;
use crate::actors::Actors;

const WALL: u32 = 8;
const CEILING: u32 = 0x08000000;
const BARRIER: u32 = 70;

fn release_frame(item: u32, model: u16) -> u16 {
    let [normal, six, nine] = match item {
        // The second assignment for grenades also overwrites model 9's 40.
        9 => [39, 32, 39],
        11 | 59 => [37, 33, 39],
        12 => [37, 32, 40],
        24 => [37, 32, 38],
        51 => [35, 32, 38],
        _ => unreachable!(),
    };
    match model {
        6 => six,
        9 => nine,
        _ => normal,
    }
}

impl Player<'_, '_> {
    fn prepare_hand_item(&mut self, item: u32, toss: bool) -> Result<()> {
        let model = self.throw_model(102)?;
        let release = if !toss && self.has(STATE, WALL)? {
            self.write(SHOW, 12i16)?;
            if model != 6 {
                28
            } else if self.read::<i16>(CLIP)? == 151 {
                33
            } else {
                31
            }
        } else if !toss && self.has(STATE, CEILING)? {
            self.write(SHOW, 20i16)?;
            42
        } else {
            self.write(CLIP, 102i16)?;
            if item != 24 {
                self.write(SHOW, 16i16)?;
                self.write(SIDE, 0i16)?;
            }
            release_frame(item, model)
        };
        self.write(RELEASE, release)?;
        self.write(ITEM, item as u16)?;
        self.write(LANDING, 42u8)
    }

    fn caltrops(&mut self, actors: &mut Actors, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.change(FLAGS, 0, 32)?;
                let model = self.throw_model(156)?;
                let release = if self.has(STATE, WALL)? {
                    if model != 6 {
                        28u16
                    } else if self.read::<i16>(CLIP)? == 151 {
                        29
                    } else {
                        31
                    }
                } else if self.has(STATE, CEILING)? {
                    self.write(SHOW, 20i16)?;
                    42
                } else {
                    self.write(CLIP, 156i16)?;
                    self.write(SIDE, 0i16)?;
                    if model == 6 { 26 } else { 28 }
                };
                self.write(RELEASE, release)?;
                let action: Throw = self.ram.read(self.scene.args[2])?;
                let side = i32::from(self.read::<i16>(SIDE)?);
                let group = action.factory.caltrops(
                    self.ram,
                    actors,
                    self.actor,
                    self.actor + MODEL,
                    side,
                    false,
                )?;
                self.write(HELD_ITEM, group)?;
                self.play(
                    self.read::<i16>(CLIP)? as u32,
                    self.read::<i16>(BLEND)? as u32,
                )?;
                self.phase(1)?;
                return Ok(0);
            }
            1 if self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) => {
                if resume == 0 {
                    return self.call_out(SOUND, 40);
                }
                let group = self.read(HELD_ITEM)?;
                if group != 0 {
                    items::caltrops::release_group(self.ram, group)?;
                    self.phase(2)?;
                }
            }
            1 | 2 => {}
            _ => return Ok(0),
        }
        if self.has(FLAGS, ENDED)? {
            match self.read::<i16>(SIDE)? {
                0 => self.finish(43)?,
                1 | 2 | 8 => self.finish_hand_item(false)?,
                _ => {}
            }
        }
        Ok(0)
    }

    fn place_item(&mut self, item: u32) -> Result<()> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            let action: Throw = self.ram.read(self.scene.args[2])?;
            self.change(FLAGS, 0, 32)?;
            self.play(157, self.read::<i16>(BLEND)? as u32)?;
            self.hold_projectile(&action, item, 0)?;
            self.held_flags(0, world::CULLED)?;
            self.phase(1)?;
            if item != 13 {
                return Ok(());
            }
            phase = 1;
        }
        if phase == 1 && self.read::<i32>(FRAME)? >= 32 {
            self.held_flags(world::CULLED, 0)?;
            self.phase(2)?;
        }
        if matches!(phase, 1 | 2) && self.has(FLAGS, ENDED)? {
            self.finish(44)?;
        }
        Ok(())
    }

    fn use_charm(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                let action: Throw = self.ram.read(self.scene.args[2])?;
                self.change(FLAGS, 0, 32)?;
                self.play(218, self.read::<i16>(BLEND)? as u32)?;
                self.hold_projectile(&action, 43, 0)?;
                let ayame = self.throw_model(self.read(ANIMATION)?)? == 6;
                self.write(RELEASE, if ayame { 110u16 } else { 102 })?;
                self.write(
                    EVENTS,
                    if ayame {
                        self.scene.scripts[45] + 24
                    } else {
                        self.scene.scripts[44]
                    },
                )?;
                self.phase(1)?;
                return Ok(0);
            }
            1 if resume == BARRIER => self.phase(2)?,
            1 if resume == 0
                && self.read::<i32>(FRAME)? >= i32::from(self.read::<u16>(RELEASE)?) =>
            {
                world::retire_held(self.ram, self.actor)?;
                return Ok(BARRIER);
            }
            1 | 2 => {}
            _ => return Ok(0),
        }
        if resume != PLAY {
            return self.events(self.read(EVENTS)?);
        }
        if self.has(FLAGS, ENDED)? {
            self.finish(78)?;
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn select_hand_item(
        &mut self,
        actors: &mut Actors,
        resume: u32,
    ) -> Result<u32> {
        let item = self.scene.args[1];
        match item {
            8 => self.caltrops(actors, resume),
            9 | 11 | 12 | 24 | 51 | 59 => {
                let toss = matches!(item, 24 | 51);
                if self.read::<i16>(PHASE)? == 0 {
                    self.prepare_hand_item(item, toss)?;
                }
                self.hand_item(toss, resume)
            }
            10 | 13 | 41 | 42 | 50 => {
                self.place_item(item)?;
                Ok(0)
            }
            43 => self.use_charm(resume),
            _ => Err(format!("Unknown RFD hand item {item}")),
        }
    }
}
