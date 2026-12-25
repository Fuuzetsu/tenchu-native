//! The departing attachment determines the motion. Its replacement
//! supplies the animation bank and blend rates before the motion starts.
use super::*;
use crate::actors::health::Queue;

const REPLACE: u32 = 80;
const AURA: u32 = 81;
const DISPATCH: u32 = 82;
const PROGRAM: u32 = 1172;
const ACTION_ITEM: u32 = 1360;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Loadout {
    animations: [[u32; 2]; 3],
    blends: [[u32; 2]; 3],
    others: [u32; 2],
    other_blends: [u32; 2],
    motions: [u32; 2],
    bows: [u32; 2],
    health: Queue,
}

impl Loadout {
    fn program(&self, player: &Player<'_, '_>, character: u8, alternate: bool) -> Result<[u32; 2]> {
        let set = usize::from(alternate);
        let hero = usize::from(character);
        match character {
            0..=2 => Ok([self.animations[hero][set], self.blends[hero][set]]),
            // Campaign profiles have no equipment table. The disc also
            // leaves 88 and 89 null. Keep their own motion and blend banks.
            3..=85 | 88 | 89
                if tenchu_assets::darkness::arena::fighter(character.into()).is_some() =>
            {
                Ok([player.kind(28)?, player.kind(16)?])
            }
            86..=105 => {
                let offset = 4 * u32::from(character - 86);
                Ok([
                    player.ram.read(self.others[set] + offset)?,
                    player.ram.read(self.other_blends[set] + offset)?,
                ])
            }
            _ => Err(format!("Invalid RFD equipment character {character}")),
        }
    }
}

impl Player<'_, '_> {
    pub(super) fn equip_motion(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(CAMERA, 0i32)?;
                self.change(FLAGS, 0, 32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                let [clip, normal, alternate] = self.scene.args;
                // Some campaign profiles use an unrelated common motion in
                // slot 158. Borrow only the Versus equip / return animation.
                if clip == 158
                    && self.kind::<u8>(0)? > 2
                    && motion::clip(self.ram, self.actor, false, clip)?[1] == 84
                {
                    let drawing = matches!(self.read::<u16>(ACTION_ITEM)?, 10032 | 10047);
                    let table = self
                        .ram
                        .read::<u32>(if drawing { alternate } else { normal })?;
                    self.write(820, table)?;
                    self.shared(clip, 8)?;
                } else {
                    self.play(clip, 8)?;
                }
                self.phase(1)?;
            }
            1 if resume != PLAY => return self.events(self.read(EVENTS)?),
            1 if self.has(FLAGS, ENDED)? => {
                actions::release(self.ram, self.actor, false)?;
                self.finish(34)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn finish_equipping(&mut self, item: u16, character: u8, loadout: &Loadout) -> Result<u32> {
        match item {
            35 | 38 => {
                let health = self.read::<f32>(72)?;
                self.write(84, health)?;
                let next = health - 20.;
                self.write(72, if next < 1. { 1. } else { next })?;
                loadout.health.change(self.ram, self.actor)?;
            }
            39 => return Ok(AURA),
            40 => {
                self.write(EVENTS, self.scene.scripts[53])?;
                self.write(UPDATE, loadout.motions[0])?;
            }
            32 | 47 => self.write(UPDATE, loadout.motions[0])?,
            _ => {}
        }
        if matches!(character, 86 | 99 | 101) && matches!(item, 32 | 34) {
            let group = if item == 32 { 1 } else { 2 };
            commands::reset(self.ram, self.read(1192)?, group)?;
        }
        Ok(0)
    }

    pub(super) fn change_equipment(&mut self, resume: u32) -> Result<u32> {
        if resume == AURA {
            return Ok(0);
        }
        let loadout: Loadout = self.ram.read(self.scene.args[1])?;
        let item = self.read::<u16>(ACTION_ITEM)?.wrapping_sub(10000);
        let character = self.kind::<u8>(0)?;
        if resume == REPLACE {
            return self.finish_equipping(item, character, &loadout);
        }
        let model = match item {
            32 | 47 => {
                if character <= 2 || item == 32 {
                    self.write(PROGRAM, loadout.program(self, character, true)?)?;
                    let track = match character {
                        1 => 52,
                        2 => 54,
                        _ => 49,
                    };
                    self.write(EVENTS, self.scene.scripts[track])?;
                }
                if item == 32 { 17 } else { 21 }
            }
            33 => {
                let low = self.has(STATE, 0x20000000)?;
                self.write(UPDATE, loadout.bows[usize::from(low)])?;
                return Ok(DISPATCH);
            }
            34..=39 => {
                let swap = !matches!(equipment(self.ram, self.actor)?, 17 | 21);
                self.write(UPDATE, loadout.motions[usize::from(swap)])?;
                let track = if item < 37 { 47 } else { 50 };
                self.write(EVENTS, self.scene.scripts[track + usize::from(swap)])?;
                let model = match (item, character) {
                    (34, 0) => 1,
                    (34, _) => u32::from(self.kind::<u16>(4)?),
                    (35, 0) => 4,
                    (36, 0) => 5,
                    (37, 1) => 20,
                    (38, 1) => 6,
                    (39, 1) => 7,
                    _ => return Ok(0),
                };
                self.write(PROGRAM, loadout.program(self, character, false)?)?;
                model
            }
            40 if character == 2 => {
                self.write(PROGRAM, loadout.program(self, character, false)?)?;
                3
            }
            40 => return self.finish_equipping(item, character, &loadout),
            _ => return Ok(0),
        };
        self.call_out(REPLACE, model)
    }
}
