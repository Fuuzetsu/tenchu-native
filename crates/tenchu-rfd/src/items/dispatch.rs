//! Enemy and player inventory have different spending rules. Both use
//! the same action transitions and share the six successful starts per tick.
use super::{BAG, BASE, read_bag};
use crate::{
    actors::start_item,
    campaign::Hero,
    host::{Host, Memory},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const STATE: u32 = 800;
const STATUS: u32 = 914;
const ENEMY_CODE: u32 = 934;
use crate::doors::{BASE as DOORS, STRIDE as DOOR_SIZE};
use tenchu_assets::darkness::areas::doors::Opening;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Context {
    player: u32,
    doors: u32,
    uses: i32,
    area: i32,
    hero: i32,
}

fn doors(ram: &Memory<'_>, manager: u32) -> Result<impl Iterator<Item = u32> + use<>> {
    let count = ram.read::<u8>(manager + 34)?;
    if count > 48 {
        return Err("Invalid RFD door count".into());
    }
    Ok((0..u32::from(count)).map(move |i| manager + DOORS + DOOR_SIZE * i))
}

pub(crate) fn reset_locks(ram: &mut Memory<'_>, manager: u32) -> Result<()> {
    for door in doors(ram, manager)? {
        if ram.read::<u8>(door + 7)? == 1 {
            ram.write(door + 6, &[1])?;
        }
    }
    Ok(())
}

impl Context {
    fn unlock(&self, ram: &mut Memory<'_>, defs: &[Opening]) -> Result<bool> {
        for door in doors(ram, self.doors)? {
            let def = usize::from(ram.read::<u8>(door + 1)?);
            let area = defs.get(def).ok_or("Invalid RFD key door")?.area;
            if i32::from(area) == self.area && ram.read::<u8>(door + 6)? != 0 {
                ram.write(door + 6, &[0])?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn stage_result<S: ReadAt>(
        &self,
        host: &Host<S>,
        ram: &mut Memory<'_>,
        stage: u32,
        item: i16,
    ) -> Result<i32> {
        const KEY: i16 = 49;
        const POWDER: i16 = 50;
        let tesshu = self.hero == Hero::Tesshu as i32;
        let zone = match (stage, item) {
            (2, KEY) if self.area == 55 => 0,
            (3, KEY) if self.area == 78 && tesshu => 1,
            (3, KEY) if self.area == 93 && !tesshu => 2,
            (2 | 3, KEY) => return Ok(0),
            (4, KEY) if tesshu => return Ok(0),
            (4, POWDER) if self.hero == Hero::Ayame as i32 => {
                let p = ram.read(self.player + 32)?;
                return Ok(if host.terrain.area(p, 0) == 49 { 2 } else { 0 });
            }
            _ => return Ok(-1),
        };
        let p = ram.read(self.player + 32)?;
        // On success the icon shrinks before the key leaves the bag.
        Ok(i32::from(
            host.files.regions.keys[zone].contains(p)
                && self.unlock(ram, host.files.regions.doors.for_stage(stage))?,
        ))
    }
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn dispatch_item(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, context, enemy, tick]: [u32; 4],
    ) -> Result<u32> {
        let ctx: Context = ram.read(context)?;
        if ctx.uses >= 6 {
            return Ok(0);
        }
        if enemy == 0
            && let Some(wound) = self
                .tools
                .wounds
                .get_mut(usize::from(ram.read::<u8>(actor + 915)?))
            && wound.request_selected()
        {
            return Ok(0);
        }
        if enemy == 2 {
            if !self
                .tools
                .guards
                .spend_shuriken(ram.read(actor + 1220)?, tick)
            {
                return Ok(0);
            }
            return start_item(ram, actor, 10005);
        }
        let mut bag = read_bag(ram, actor + BAG)?;
        let code = if enemy != 0 {
            let code = i32::from(ram.read::<i16>(actor + ENEMY_CODE)?);
            if !bag.consume((code - BASE) as i16) {
                return Ok(0);
            }
            code
        } else {
            let mut state = ram.read::<u32>(actor + STATE)?;
            let status = ram.read::<u8>(actor + STATUS)?;
            if status & 8 != 0 {
                state |= 0x800;
            } else if status & 32 != 0 {
                state |= 0x40000000;
            }
            let Some(item) = bag.usable(state) else {
                return start_item(ram, actor, -1);
            };
            if item == 26
                && self.loading.movesets[usize::from(ram.read::<u8>(actor + 915)?)]
                    .is_some_and(|swap| swap.fighter != Hero::Tesshu as u8)
            {
                return start_item(ram, actor, -1);
            }
            let mut user = ctx;
            if actor != ctx.player && self.story_partners(ram)?.any(|p| p == actor) {
                user.player = actor;
                user.area = self.story_area(ram, actor)?.into();
            }
            let rule = user.stage_result(self, ram, bag.stage, item)?;
            bag.use_selected(rule, ctx.player == actor && self.tools.keep_item(item))
        };
        ram.write(actor + BAG, bytes_of(&bag))?;
        start_item(ram, actor, code)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_key_opens_one_matching_door_and_reset_only_relocks_marked_doors() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let ctx = Context {
            doors: 256,
            area: 78,
            ..Context::zeroed()
        };
        ram.write(ctx.doors + 34, &[3])?;
        let defs = [78, 93].map(|area| Opening {
            area,
            ..Default::default()
        });
        let first = ctx.doors + DOORS;
        let second = first + DOOR_SIZE;
        let third = second + DOOR_SIZE;
        ram.write(first + 1, &[1])?;
        ram.write(first + 6, &[1, 1])?;
        ram.write(second + 6, &[1, 2])?;
        ram.write(third + 6, &[1, 1])?;
        assert!(ctx.unlock(&mut ram, &defs)?);
        assert_eq!(ram.read::<u8>(first + 6)?, 1);
        assert_eq!(ram.read::<u8>(second + 6)?, 0);
        assert_eq!(ram.read::<u8>(third + 6)?, 1);
        assert!(ctx.unlock(&mut ram, &defs)?);
        assert!(!ctx.unlock(&mut ram, &defs)?);
        reset_locks(&mut ram, ctx.doors)?;
        assert_eq!(ram.read::<u8>(second + 6)?, 0);
        assert_eq!(ram.read::<u8>(third + 6)?, 1);
        Ok(())
    }
}
