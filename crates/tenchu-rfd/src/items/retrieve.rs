//! The retrieving hook searches the active item list in insertion order.
//! One refused pickup prevents it from testing later candidates that tick.
use super::{lifetime, manager, pickup, world::*};
use crate::{
    actors::{Actors, flags},
    host::Memory,
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::Result;

const PARENT: u32 = VELOCITY;

pub(crate) fn catch(
    ram: &mut Memory<'_>,
    [hook, manager, split, callbacks]: [u32; 4],
) -> Result<u32> {
    let owner = ram.read::<u32>(hook + OWNER)?;
    if ram.read::<u32>(hook + FLAGS)? & (TRIGGERED | SHARED_MODEL) != 0 || owner == 0 {
        return Ok(0);
    }
    let p = Vec3::from_array(ram.read(hook + POSITION)?);
    let (mut item, count) = manager::first(ram, manager)?;
    for _ in 0..count {
        if ram.read::<u32>(item + FLAGS)? & (ACTIVE | RESERVED) == ACTIVE {
            let other = Vec3::from_array(ram.read(item + POSITION)?);
            if (p - other).length_squared() < 1728. {
                if !pickup::hook(ram, owner, item, split != 0)? {
                    break;
                }
                let [reel, follow] = ram.read::<[u32; 2]>(callbacks)?;
                flags(ram, hook + FLAGS, 0, TRIGGERED)?;
                schedule(ram, hook, reel)?;
                schedule(ram, item, follow)?;
                flags(ram, item + FLAGS, 0, RESERVED)?;
                ram.write(item + PARENT, bytes_of(&hook))?;
                return Ok(1);
            }
        }
        item = ram.read(item + manager::NEXT)?;
    }
    Ok(0)
}

pub(crate) fn follow(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    [item, drop, _, _]: [u32; 4],
) -> Result<u32> {
    let hook = ram.read::<u32>(item + PARENT)?;
    let mut phase = ram.read::<i16>(item + PHASE)?;
    let mut remove = false;
    if phase == 0 {
        remove = lifetime::register(ram, actors, item, false)?;
        let owner = ram.read::<u32>(hook + OWNER)?;
        ram.write(item + OWNER, bytes_of(&owner))?;
        phase = 1;
        ram.write(item + PHASE, bytes_of(&phase))?;
    }
    if phase == 1 {
        let state = ram.read::<u32>(hook + FLAGS)?;
        if state & CONSUMED != 0 {
            return Ok(u32::from(remove) | 2);
        }
        if state & RETIRE != 0 {
            flags(ram, item + FLAGS, RESERVED, 0)?;
            schedule(ram, item, drop)?;
            ram.write(item + MODE, &[5])?;
        }
    }
    let mut p = ram.read::<[f32; 4]>(hook + POSITION)?;
    p[3] = 1.;
    ram.write(item + POSITION, bytes_of(&p))?;
    ram.write(item + HEAD, bytes_of(&p))?;
    Ok(u32::from(remove))
}
