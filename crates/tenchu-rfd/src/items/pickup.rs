//! Contact, reservation and collection are separate. The hook can collect
//! remotely and uses different eligibility rules from body contact.
use super::{BAG, BASE, Bag, CAPACITY, pickup_restriction, read_bag, stock::Extra, world::*};
use crate::{
    actors::{flags, set_action},
    host::{Memory, op},
    results::Stats,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const HELD: u32 = 804;
const CURRENT: u32 = 808;
const PLAYER: u32 = 915;
const BAIT_OWNER: u32 = 920;
const FUNDS: u32 = 1400;
const CONTENTS: u32 = 714;
// Funds use a signed variant and bundles use the same field as an unsigned count.
const AMOUNT: u32 = 716;

pub(crate) fn classify(code: i16) -> u32 {
    match code {
        10000..=10033 | 10041..=10999 => 1,
        ..=9999 | 10034..=10040 => 3,
        11000..=19999 => 2,
        _ => 0,
    }
}

fn character(ram: &Memory<'_>, actor: u32) -> Result<i32> {
    let kind = ram.read::<u32>(actor + 816)?;
    Ok(i32::from(ram.read::<u8>(kind)?))
}

impl Bag {
    fn notice(&mut self, explosives: bool) {
        self.slots[CAPACITY] = bytemuck::cast([60i16, i16::from(explosives)]);
    }

    fn bundle(&self, ram: &mut Memory<'_>, actor: u32, item: u32, split: bool) -> Result<bool> {
        let mut code = ram.read::<u16>(item + CONTENTS)?;
        if code == 10005 && !split && character(ram, actor)? == 2 {
            code = 10006;
        }
        // The original stops at the first failure before trying alternatives.
        if !self.can_carry(code.wrapping_sub(BASE as u16) as i16) {
            return Ok(false);
        }
        ram.write(item + CONTENTS, bytes_of(&code))?;
        Ok(true)
    }
}

fn can_take(
    ram: &mut Memory<'_>,
    actor: u32,
    item: u32,
    id: i16,
    split: bool,
    notify: bool,
) -> Result<bool> {
    let mut bag = read_bag(ram, actor + BAG)?;
    let fits = if id == 53 {
        bag.bundle(ram, actor, item, split)?
    } else {
        bag.can_carry(id)
    };
    if !fits && notify {
        bag.notice(false);
        ram.write(actor + BAG, bytes_of(&bag))?;
    }
    Ok(fits)
}

pub(super) fn hook(ram: &mut Memory<'_>, actor: u32, item: u32, split: bool) -> Result<bool> {
    let code = ram.read::<i16>(item + CATEGORY)?;
    match code {
        10056 | 10057 => Ok(true),
        10032 | 10033 | 10047 => Ok(false),
        _ => can_take(
            ram,
            actor,
            item,
            code.wrapping_sub(BASE as i16),
            split,
            true,
        ),
    }
}

enum Pickup {
    Ordinary,
    Equipment,
    Bait,
}

fn contact(
    ram: &mut Memory<'_>,
    actor: u32,
    players: u32,
    split: bool,
    callbacks: u32,
) -> Result<u32> {
    let [first, second] = ram.read::<[u32; 2]>(players)?;
    if ram.read::<f32>(first + 72)? < 1.
        || (split && ram.read::<f32>(second + 72)? < 1.)
        || ram.read::<i16>(actor + CATEGORY)? == 3400
        || ram.read::<u32>(actor + CURRENT)? >= 17
    {
        return Ok(0);
    }
    let item = ram.read::<u32>(actor + 144)?;
    if item == 0 || ram.read::<u8>(actor + 138)? != 0 {
        return Ok(0);
    }
    let code = ram.read::<i16>(item + CATEGORY)?;
    if classify(code) != 1 || ram.read::<u32>(item + FLAGS)? & (ACTIVE | RESERVED) != ACTIVE {
        return Ok(0);
    }
    let [replace, toss, discard] = ram.read::<[u32; 3]>(callbacks)?;
    let player = crate::arena::is_player(ram.read::<u8>(actor + PLAYER)?);
    let id = code - BASE as i16;
    let choice = match id {
        32 | 33 | 47 => {
            if (id != 33 && character(ram, actor)? == 100)
                || !player
                || !can_take(ram, actor, item, id, split, true)?
            {
                return Ok(0);
            }
            Pickup::Equipment
        }
        12 if player => {
            if !can_take(ram, actor, item, id, split, true)? {
                return Ok(0);
            }
            Pickup::Ordinary
        }
        12 if !matches!(ram.read::<u16>(actor + 160 + 216)?, 43 | 54) => {
            if ram.read::<u32>(actor + 1228)? & 0x8000 != 0 || ram.read::<u8>(actor + 1346)? != 0 {
                schedule(ram, item, discard)?;
                ram.write(item + OWNER, bytes_of(&actor))?;
                flags(ram, item + FLAGS, RESERVED, 0)?;
                return Ok(0);
            }
            let source = match pickup_restriction(character(ram, actor)?) {
                1 => return Ok(0),
                2 => 0,
                _ => ram.read::<u32>(item + OWNER)?,
            };
            ram.write(actor + BAIT_OWNER, bytes_of(&source))?;
            Pickup::Bait
        }
        56 | 57 => Pickup::Ordinary,
        _ => {
            if pickup_restriction(character(ram, actor)?) != 0
                || !can_take(ram, actor, item, id, split, player)?
            {
                return Ok(0);
            }
            Pickup::Ordinary
        }
    };
    let action = if matches!(choice, Pickup::Bait) {
        70
    } else {
        25
    };
    set_action(ram, actor, action)?;
    ram.write(item + OWNER, bytes_of(&actor))?;
    ram.write(item + OWNER_ACTION, bytes_of(&(action as i16)))?;
    flags(ram, item + FLAGS, 0, RESERVED)?;
    match choice {
        Pickup::Equipment => ram.write(item + PHASE, &[0; 2])?,
        Pickup::Bait => schedule(ram, item, toss)?,
        Pickup::Ordinary => schedule(ram, item, replace)?,
    }
    ram.write(actor + HELD, bytes_of(&item))?;
    Ok(8)
}

fn react(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if (5100..=5300).contains(&ram.read::<i16>(actor + CATEGORY)?) {
        return Ok(());
    }
    let object = ram.read::<u32>(actor + HELD)?;
    if matches!(
        ram.read::<i16>(object + CATEGORY)?,
        10005
            | 10006
            | 10009
            | 10011
            | 10013
            | 10015
            | 10017
            | 10019
            | 10020
            | 10022
            | 10024
            | 10026
            | 10027
            | 10029
            | 10030
            | 10059
    ) && ram.read::<u16>(actor + 1224)? != 8
    {
        ram.write(actor + 1224, bytes_of(&2u16))?;
    }
    Ok(())
}

pub(crate) fn set_funds(ram: &mut Memory<'_>, actor: u32, stats: u32, funds: i32) -> Result<()> {
    ram.write(actor + FUNDS, bytes_of(&funds))?;
    let player = u32::from(ram.read::<u8>(actor + PLAYER)?);
    if crate::arena::is_player(player as u8) {
        let address = stats + player * size_of::<Stats>() as u32;
        ram.write(
            address + std::mem::offset_of!(Stats, funds) as u32,
            bytes_of(&funds),
        )?;
    }
    Ok(())
}

pub(crate) fn collect(
    ram: &mut Memory<'_>,
    actor: u32,
    item: u32,
    extras: u32,
    stats: u32,
) -> Result<()> {
    let player = u32::from(ram.read::<u8>(actor + PLAYER)?);
    let object = ram.read::<u16>(item + CATEGORY)?;
    let icon = if matches!(object, 10056 | 10057) {
        let amount = i32::from(ram.read::<i16>(item + AMOUNT)?);
        let funds = ram
            .read::<i32>(actor + FUNDS)?
            .wrapping_add(amount)
            .min(1000);
        set_funds(ram, actor, stats, funds)?;
        56
    } else {
        let (code, amount) = if object == 10053 {
            (
                ram.read::<u16>(item + CONTENTS)?,
                ram.read::<u16>(item + AMOUNT)? as u8,
            )
        } else {
            (object, 1)
        };
        if code == 10045 {
            ram.write(actor + 914, &[ram.read::<u8>(actor + 914)? | 0x40])?;
        }
        let id = code.wrapping_sub(BASE as u16) as i16;
        let mut bag = read_bag(ram, actor + BAG)?;
        // The caller checks for -1, while addItem returns zero for a full bag.
        bag.add(id, amount);
        if crate::arena::is_player(player as u8) && object == 10050 {
            bag.notice(true);
        }
        ram.write(actor + BAG, bytes_of(&bag))?;
        if !crate::arena::is_player(player as u8) {
            react(ram, actor)?;
        }
        id
    };
    if crate::arena::is_player(player as u8) {
        let address = extras + player * size_of::<Extra>() as u32;
        let mut list: Extra = ram.read(address)?;
        list.set(icon);
        ram.write(address, bytes_of(&list))?;
    }
    Ok(())
}

pub(crate) fn request(ram: &mut Memory<'_>, op: u32, [actor, item, c, d]: [u32; 4]) -> Result<u32> {
    match op {
        op::CanPickup => Ok(u32::from(hook(ram, actor, item, c != 0)?)),
        op::ItemContact => contact(ram, actor, item, c != 0, d),
        op::CollectWorldItem => {
            collect(ram, actor, item, c, d)?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn full_bag_still_flashes_and_funds_use_the_signed_variant() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let actor = 32;
        let item = 2144;
        let extras = 3104;
        let stats = 3264;
        let mut bag = Bag::zeroed();
        for id in 0..7 {
            assert!(bag.add(id, 1));
        }
        ram.write(actor + BAG, bytes_of(&bag))?;
        ram.write(item + CATEGORY, bytes_of(&10050u16))?;
        collect(&mut ram, actor, item, extras, stats)?;
        let bag = read_bag(&ram, actor + BAG)?;
        assert!(bag.find(50).is_none());
        assert_eq!(bytemuck::cast::<_, [i16; 2]>(bag.slots[CAPACITY]), [60, 1]);
        assert_eq!(ram.read::<Extra>(extras)?.slots[0].item, 50);

        ram.write(actor + FUNDS, bytes_of(&995i32))?;
        ram.write(item + CATEGORY, bytes_of(&10057u16))?;
        for (amount, expected) in [(15i16, 1000), (-12, 988)] {
            ram.write(item + AMOUNT, bytes_of(&amount))?;
            collect(&mut ram, actor, item, extras, stats)?;
            assert_eq!(ram.read::<Stats>(stats)?.funds, expected);
            assert_eq!(ram.read::<u32>(actor + FUNDS)?, expected);
        }
        Ok(())
    }
}
