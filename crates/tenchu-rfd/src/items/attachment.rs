//! Item bindings use the model parent for cleanup, but the actor owner
//! and its action number for handoffs, throwing and release.
use super::{lifetime, manager, world::*};
use crate::{
    actors::{Actors, flags},
    host::{Memory, op},
    math::wrap,
    model::{joint_point, submit::attach},
    random::Random,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const PARENT: u32 = MODEL + 68;
const MODEL_ID: u32 = 216;
const LOADOUT: u32 = 0x100000;

fn from_hand(ram: &mut Memory<'_>, item: u32, joint: u32) -> Result<[f32; 4]> {
    let owner = ram.read::<u32>(item + OWNER)?;
    let p = joint_point(ram, owner + 160, joint)?;
    ram.write(item + POSITION, bytes_of(&p))?;
    Ok(p)
}

pub(super) fn hand(ram: &mut Memory<'_>, item: u32) -> Result<()> {
    let joint = ram.read::<i16>(item + JOINT)? as u32;
    from_hand(ram, item, joint)?;
    Ok(())
}

pub(super) fn detach(ram: &mut Memory<'_>, item: u32, joint: u32) -> Result<()> {
    let p = from_hand(ram, item, joint)?;
    attach(ram, item + MODEL, 0, 0, 0)?;
    ram.write(item + ROTATION, &[0; 16])?;
    ram.write(item + HEAD, bytes_of(&p))
}

pub(super) fn drop_item(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    item: u32,
    drop: u32,
) -> Result<()> {
    if item != 0 {
        detach(ram, item, ram.read::<i16>(item + JOINT)? as u32)?;
        schedule(ram, item, drop)?;
        let angle = (rng.unit() + 1.) * 1.8849558;
        let owner = ram.read::<u32>(item + OWNER)?;
        let heading = wrap(ram.read::<f32>(owner + 52)? + angle);
        ram.write(item + HEADING, bytes_of(&heading))?;
        ram.write(item + TIMER, &[0; 2])?;
        flags(ram, item + FLAGS, ATTACHED, 0)?;
    }
    Ok(())
}

fn place(ram: &mut Memory<'_>, actors: &mut Actors, item: u32, p: u32, placed: u32) -> Result<u32> {
    if item == 0 {
        return Ok(0);
    }
    attach(ram, item + MODEL, 0, 0, 0)?;
    let position = ram.read::<[f32; 4]>(p)?;
    ram.write(item + HEAD, bytes_of(&position))?;
    ram.write(item + POSITION, bytes_of(&position))?;
    ram.write(item + ROTATION, &[0; 16])?;
    let register = lifetime::register(ram, actors, item, true)?;
    lifetime::activate(ram, item)?;
    schedule(ram, item, placed)?;
    flags(ram, item + FLAGS, ATTACHED, 0)?;
    Ok(u32::from(register))
}

pub(crate) fn marker(ram: &Memory<'_>, manager: u32, previous: u32) -> Result<u32> {
    if manager == 0 {
        return Ok(0);
    }
    let mut item = if previous == 0 {
        manager::last(ram, manager)?
    } else {
        ram.read(previous + manager::PREV)?
    };
    while item != 0 {
        let flags = ram.read::<u32>(item + FLAGS)?;
        let code = ram.read::<i16>(item + CATEGORY)?;
        if flags & ACTIVE != 0
            && (matches!(code, 10013 | 10049..=10052) || (code == 10053 && flags & LOADOUT != 0))
        {
            return Ok(item);
        }
        item = ram.read(item + manager::PREV)?;
    }
    Ok(0)
}

fn bound(code: i16) -> bool {
    matches!(code,10000..=10007|10009..=10014|10025|10026|10030|10041|10042|10046|10048|10058|10059)
}

pub(crate) fn remove_attached(
    ram: &mut Memory<'_>,
    manager: u32,
    target: u32,
    by_model: bool,
) -> Result<()> {
    let mut item = manager::last(ram, manager)?;
    while item != 0 {
        if bound(ram.read(item + CATEGORY)?) {
            let parent = ram.read::<u32>(item + PARENT)?;
            let matches = if by_model {
                parent != 0 && u32::from(ram.read::<u16>(parent + MODEL_ID)?) == target
            } else {
                parent == target
            };
            if matches {
                retire(ram, item)?;
            }
        }
        item = ram.read(item + manager::PREV)?;
    }
    Ok(())
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    rng: &mut Random,
    op: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match op {
        op::ItemMarker => return marker(ram, a, b),
        op::DropBait if b == 0 => {}
        op::DropBait => {
            let mut item = manager::last(ram, a)?;
            while item != 0 {
                if ram.read::<i16>(item + CATEGORY)? == 10012
                    && ram.read::<u32>(item + PARENT)? == b
                {
                    drop_item(ram, rng, item, c)?;
                }
                item = ram.read(item + manager::PREV)?;
            }
        }
        op::RemoveAttached | op::RemoveModelItems => {
            remove_attached(ram, a, b, op == op::RemoveModelItems)?
        }
        op::RemoveItemCode => manager::remove_code(ram, a, b as i32)?,
        op::DetachItem => detach(ram, a, b)?,
        op::DropItem => drop_item(ram, rng, a, b)?,
        op::PlaceItem => return place(ram, actors, a, b, c),
        op::GiveItem => give(ram, a, b, c)?,
        op::OwnerMoved => return Ok(u32::from(moved_on(ram, a)?)),
        _ => unreachable!(),
    }
    Ok(0)
}
