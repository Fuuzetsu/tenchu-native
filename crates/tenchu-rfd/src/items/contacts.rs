//! The fire ring moves one body between eight points. The barrier and
//! gun shot have separate lifetimes for collision and visual effects.
use super::{aim, lifetime, manager, motion::Motion, world::*};
use crate::{
    actors::{Actors, flags, player::view},
    bodies::{self, Contacts},
    host::{Memory, op},
    terrain::normalize,
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::Result;

const RING: u32 = 192;
const ARM: u32 = 196;
const ELAPSED: u32 = 198;
const REMAINING: u32 = 196;
const TRAVEL: u32 = 192;
const DIRECTION: u32 = 208;
const DISTANCE: u32 = 224;
const REGISTER: u32 = 1;
const REMOVE: u32 = 2;
const FREE: u32 = 4;
const MUZZLE: u32 = 8;
const SWEEP: u32 = 16;

fn body(
    ram: &mut Memory<'_>,
    manager: u32,
    owner: u32,
    callbacks: [u32; 2],
    position: [f32; 4],
    category: i16,
) -> Result<u32> {
    let item = manager::allocate(ram, manager, callbacks[0], callbacks[1], 0)?;
    if item != 0 {
        let (radius, height) = match category {
            10015 => (90., -100.),
            10043 => (200., -100.),
            _ => (50., 30.),
        };
        ram.write(item + OWNER, bytes_of(&owner))?;
        let rotation = ram.read::<[f32; 4]>(owner + 48)?;
        ram.write(item + POSITION, bytes_of(&[position, rotation]))?;
        Contacts::init_body(ram, item, radius, height, category)?;
        ram.write(item + MODE, &[0])?;
    }
    Ok(item)
}

pub(crate) fn ring(
    ram: &mut Memory<'_>,
    [manager, owner, effect, update]: [u32; 4],
) -> Result<u32> {
    if effect == 0 {
        return Ok(0);
    }
    let item = body(
        ram,
        manager,
        owner,
        [update; 2],
        ram.read(owner + POSITION)?,
        10015,
    )?;
    if item != 0 {
        ram.write(item + RING, bytes_of(&effect))?;
        ram.write(item + ARM, &[0; 2])?;
        ram.write(item + 90, bytes_of(&160i16))?;
    }
    Ok(item)
}

pub(crate) fn barrier(
    ram: &mut Memory<'_>,
    [manager, owner, callbacks, pal]: [u32; 4],
) -> Result<u32> {
    let duration = if pal != 0 { 1000i16 } else { 1200 };
    let item = body(
        ram,
        manager,
        owner,
        ram.read(callbacks)?,
        ram.read(owner + POSITION)?,
        10043,
    )?;
    if item != 0 {
        ram.write(item + 90, &[0; 2])?;
        ram.write(item + REMAINING, bytes_of(&duration))?;
    }
    ram.write(callbacks + 8, bytes_of(&i32::from(duration)))?;
    Ok(item)
}

pub(crate) fn shoot(
    ram: &mut Memory<'_>,
    manager: u32,
    owner: u32,
    update: u32,
    muzzle: [f32; 4],
) -> Result<()> {
    body(ram, manager, owner, [update; 2], muzzle, 10054)?;
    Ok(())
}

fn damage(ram: &mut Memory<'_>, item: u32, mask: u32, power: f32) -> Result<()> {
    ram.write(item + 148, bytes_of(&mask))?;
    ram.write(item + 76, bytes_of(&power))
}

fn activate(ram: &mut Memory<'_>, actors: &mut Actors, item: u32, collision: u16) -> Result<()> {
    ram.write(item + 136, &[0, 2])?;
    ram.write(item + 134, bytes_of(&collision))?;
    lifetime::register(ram, actors, item, true)?;
    ram.write(item + PHASE, bytes_of(&1i16))
}

fn remove(ram: &mut Memory<'_>, actors: &mut Actors, item: u32) -> Result<u32> {
    Ok(if lifetime::register(ram, actors, item, false)? {
        REMOVE
    } else {
        0
    })
}

fn fire_ring(ram: &mut Memory<'_>, actors: &mut Actors, item: u32, ending: bool) -> Result<u32> {
    let ring = ram.read::<u32>(item + RING)?;
    if ending || ram.read::<i16>(ring + 220)? <= 1 {
        return Ok(remove(ram, actors, item)? | FREE);
    }
    match ram.read::<i16>(item + PHASE)? {
        0 => {
            damage(ram, item, 0x490003, 50.)?;
            activate(ram, actors, item, 0)?;
            return Ok(REGISTER);
        }
        1 if ram.read::<f32>(ring + 176)? > 200. => {
            damage(ram, item, 0x490001, 25.)?;
            ram.write(item + PHASE, bytes_of(&2i16))?;
        }
        2 if ram.read::<f32>(ring + 176)? > 350. => {
            damage(ram, item, 0x490001, 25.)?;
            ram.write(item + 152, bytes_of(&actors.serial()))?;
            ram.write(item + PHASE, bytes_of(&3i16))?;
            ram.write(item + ELAPSED, &[0; 2])?;
        }
        3 => {
            let time = ram.read::<i16>(item + ELAPSED)?.wrapping_add(1);
            ram.write(item + ELAPSED, bytes_of(&time))?;
            if time % 20 == 0 {
                ram.write(item + 152, bytes_of(&actors.serial()))?;
            }
        }
        _ => {}
    }
    let mut arm = ram.read::<i16>(item + ARM)?.wrapping_add(1);
    if arm >= 8 {
        arm = 0;
    }
    ram.write(item + ARM, bytes_of(&arm))?;
    let p = ram.read::<[f32; 4]>((ring + 48).wrapping_add_signed(16 * i32::from(arm)))?;
    ram.write(item + POSITION, bytes_of(&p))?;
    Ok(0)
}

fn shield(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    item: u32,
    manager: u32,
    phase: i16,
) -> Result<u32> {
    let mut status = 0;
    let limit = match phase {
        0 | 1 => {
            if phase == 0 {
                ram.write(item + CATEGORY, bytes_of(&10043i16))?;
                damage(ram, item, 0x8f0020, 0.)?;
                activate(ram, actors, item, 1)?;
                status = REGISTER;
            }
            bodies::stagger(ram, item, manager + manager::CONTACT_INDEX, 0, 2)?;
            0
        }
        2 | 3 => {
            if phase == 2 {
                status = remove(ram, actors, item)?;
                ram.write(item + PHASE, bytes_of(&3i16))?;
            }
            -5
        }
        100 => return Ok(remove(ram, actors, item)? | FREE),
        _ => return Ok(0),
    };
    let ticks = ram.read::<i16>(item + REMAINING)?.wrapping_sub(1);
    ram.write(item + REMAINING, bytes_of(&ticks))?;
    if ticks < limit {
        ram.write(item + PHASE, bytes_of(&if limit == 0 { 2i16 } else { 100 }))?;
    }
    Ok(status)
}

fn start_shot(ram: &mut Memory<'_>, actors: &mut Actors, item: u32, cameras: u32) -> Result<u32> {
    flags(ram, item + FLAGS, 0, IGNORE_OWNER)?;
    let collision = ram.read::<u16>(item + 134)? | 5;
    damage(ram, item, 0x80002, 120.)?;
    activate(ram, actors, item, collision)?;
    let owner = ram.read::<u32>(item + OWNER)?;
    let player = ram.read::<u8>(owner + 915)?;
    let direction = if crate::arena::is_player(player)
        && view::state(ram, ram.read(cameras + 4 * u32::from(player))?)? == 2
    {
        let (eye, target) = aim::camera(ram, owner)?;
        Vec3::from_slice(&target) - Vec3::from_slice(&eye)
    } else {
        let yaw = ram.read::<f32>(owner + 292)?;
        Vec3::new(-yaw.sin(), 0., -yaw.cos())
    };
    ram.write(
        item + DIRECTION,
        bytes_of(&normalize(direction).extend(0.).to_array()),
    )?;
    ram.write(item + DISTANCE, &[0; 4])?;
    Ok(REGISTER | MUZZLE | SWEEP)
}

pub(crate) fn update(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    op: u32,
    [item, manager, end, cameras]: [u32; 4],
) -> Result<u32> {
    let ending = end != 0 || ram.read::<u32>(item + FLAGS)? & RETIRE != 0;
    if op == op::UpdateKaryuContact {
        return fire_ring(ram, actors, item, ending);
    }
    if ending {
        ram.write(item + PHASE, bytes_of(&100i16))?;
    }
    let phase = ram.read::<i16>(item + PHASE)?;
    if op == op::UpdateKekkaiContact {
        return shield(ram, actors, item, manager, phase);
    }
    match phase {
        0 => start_shot(ram, actors, item, cameras),
        100 => Ok(remove(ram, actors, item)? | FREE),
        _ => Ok(SWEEP),
    }
}

pub(crate) fn sweep(
    ram: &mut Memory<'_>,
    motion: &mut Motion<'_>,
    item: u32,
    pal: bool,
) -> Result<u32> {
    let speed = if pal { 72. } else { 60. };
    let [x, y, z, w] = ram.read::<[f32; 4]>(item + DIRECTION)?;
    match ram.read::<i16>(item + PHASE)? {
        1 => {
            ram.write(
                item + TRAVEL,
                bytes_of(&[x * speed, y * speed, z * speed, w]),
            )?;
            let distance = ram.read::<f32>(item + DISTANCE)? + speed;
            ram.write(item + DISTANCE, bytes_of(&distance))?;
            if distance > 1000. {
                ram.write(item + PHASE, bytes_of(&2i16))?;
            }
        }
        2 => {
            ram.write(
                item + TRAVEL,
                bytes_of(&[x * speed * 0.5, speed, z * speed * 0.5]),
            )?;
            if ram.read::<f32>(item + POSITION + 4)? > 10. {
                ram.write(item + PHASE, bytes_of(&100i16))?;
            }
        }
        _ => {}
    }
    let step = Vec3::from_array(ram.read(item + TRAVEL)?);
    let (contact, _) = motion.sweep(ram, item, step, 10., item + POSITION)?;
    if contact != 0 {
        ram.write(item + PHASE, bytes_of(&100i16))?;
    }
    Ok(contact)
}
