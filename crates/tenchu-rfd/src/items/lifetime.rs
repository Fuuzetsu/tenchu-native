//! World items finish their action and post-action on the tick they
//! cross a fall boundary. Shutdown then takes two separate updates.
use super::{manager, world::*};
use crate::{
    actors::{Actors, flags},
    bodies::Contacts,
    enemy,
    host::{Host, Memory, op},
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

const CONTACT: u32 = 136;
const SERIAL: u32 = 152;
const RIPPLE: u32 = 167;
const RING_INDEX: u32 = 714;
const ALTERNATE_INDEX: u32 = 716;
const PART: u32 = 724;

const FALLEN: u32 = 16;
const REGISTERED: u32 = 64;
const NOTICEABLE: u32 = 128;

pub(super) fn init_at(
    ram: &mut Memory<'_>,
    item: u32,
    p: [f32; 4],
    category: i16,
    state: u32,
) -> Result<()> {
    ram.write(item + ROTATION, &[0; 16])?;
    ram.write(item + HEAD + 12, bytes_of(&1f32))?;
    ram.write(item + RIPPLE, &[0])?;
    ram.write(item + POSITION, bytes_of(&p))?;
    ram.write(item + POSITION + 16, &[0; 16])?;
    Contacts::init_body(ram, item, 5., -10., category)?;
    ram.write(item + 90, bytes_of(&160i16))?;
    ram.write(item + LAYER, &[0; 4])?;
    ram.write(item + FLAGS, bytes_of(&state))?;
    ram.write(item + JOINT, bytes_of(&[7i16, 0]))?;
    ram.write(item + SHADOW, bytes_of(&p))?;
    ram.write(item + SHADOW + 16, bytes_of(&[0f32, 0., 1.]))?;
    ram.write(item + SHADOW + 28, &[0; 2])
}

fn registration(ram: &mut Memory<'_>, item: u32, bit: u32, enable: bool) -> Result<bool> {
    let state = ram.read::<u32>(item + FLAGS)?;
    if (state & bit != 0) == enable {
        return Ok(false);
    }
    let state = if enable {
        state | bit
    } else if bit == NOTICEABLE {
        // The game's stop-notice operation keeps only this bit.
        state & NOTICEABLE
    } else {
        state & !bit
    };
    ram.write(item + FLAGS, bytes_of(&state))?;
    Ok(true)
}

pub(super) fn notice(ram: &mut Memory<'_>, item: u32, enabled: bool) -> Result<bool> {
    registration(ram, item, NOTICEABLE, enabled)
}

pub(super) fn activate(ram: &mut Memory<'_>, item: u32) -> Result<()> {
    ram.write(item + CONTACT, &[2, 0])?;
    flags(ram, item + FLAGS, 0, ACTIVE)
}

pub(super) fn register(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    item: u32,
    enable: bool,
) -> Result<bool> {
    let changed = registration(ram, item, REGISTERED, enable)?;
    if changed && enable {
        ram.write(item + SERIAL, bytes_of(&actors.serial()))?;
    }
    Ok(changed)
}

fn shutdown(ram: &mut Memory<'_>, item: u32, manager: u32) -> Result<u32> {
    const REMOVE: u32 = 1;
    const STOP: u32 = 2;
    const RELEASE_MODEL: u32 = 4;
    const FREE: u32 = 8;
    match ram.read::<i16>(item + PHASE)? {
        0 => {
            ram.write(item + 4, &[0; 4])?;
            flags(ram, item + MODEL + 212, 0, 0x400)?;
            let category = ram.read::<i16>(item + CATEGORY)?;
            let mut steps = 0;
            if category == 10008 {
                let parent = ram.read::<u32>(item + ALTERNATE_INDEX)?;
                if parent != 0 {
                    let part = ram.read::<i16>(item + PART)?;
                    let slot = (parent + 192).wrapping_add_signed(4 * i32::from(part));
                    ram.write(slot, &[0; 4])?;
                }
            } else {
                let index = match category {
                    10023 => Some(RING_INDEX),
                    10005 | 10006 | 10055 => Some(ALTERNATE_INDEX),
                    _ => None,
                };
                if let Some(field) = index {
                    manager::untrack(ram, manager, item, ram.read(item + field)?)?;
                }
                if registration(ram, item, REGISTERED, false)? {
                    steps |= REMOVE;
                }
                if matches!(category, 10012 | 10025) && notice(ram, item, false)? {
                    steps |= STOP;
                }
            }
            ram.write(item + PHASE, bytes_of(&1i16))?;
            Ok(steps)
        }
        1 if ram.read::<u32>(item + FLAGS)? & SHARED_MODEL == 0 => Ok(RELEASE_MODEL | FREE),
        1..=3 => Ok(FREE),
        _ => Ok(0),
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    op: u32,
    [item, b, c, d]: [u32; 4],
) -> Result<u32> {
    match op {
        op::InitWorldItem => {
            let mut position: [f32; 4] = ram.read(b)?;
            // Some spawns pass the item's own model position as the source.
            if b == item + HEAD {
                position[3] = 1.;
            }
            init_at(ram, item, position, c as i16, d)?;
        }
        op::ActivateWorldItem => activate(ram, item)?,
        op::WorldAction => schedule(ram, item, b)?,
        op::WorldRegistration => return Ok(u32::from(register(ram, actors, item, b != 0)?)),
        op::WorldNotice => return Ok(u32::from(notice(ram, item, b != 0)?)),
        op::RetireWorldItem => retire(ram, item)?,
        op::ShutdownWorldItem => return shutdown(ram, item, b),
        op::BeginWorldItem => {
            if ram.read::<u32>(item + FLAGS)? & (RETIRE | FALLEN) != 0
                || b != 0
                || ram.read::<f32>(item + HEAD + 4)? >= 200.
            {
                ram.write(item, bytes_of(&c))?;
                ram.write(item + PHASE, &[0; 2])?;
                return Ok(1);
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn finish_world_item(
        &self,
        ram: &mut Memory<'_>,
        [item, map, zone, _]: [u32; 4],
    ) -> Result<()> {
        if ram.read::<i16>(item + CATEGORY)? != 10002
            && ram.read::<u32>(item + FLAGS)? & (FALLEN | ATTACHED) == 0
        {
            let p = ram.read(item + POSITION)?;
            let layer = enemy::layer(map, p, ram.read(item + LAYER)?, |i| self.terrain.area(p, i));
            ram.write(item + LAYER, bytes_of(&layer))?;
            if self
                .terrain
                .in_fall_zone(&self.files.regions, zone, p, layer)
            {
                flags(ram, item + FLAGS, 0, FALLEN)?;
            }
        }
        Ok(())
    }
}
