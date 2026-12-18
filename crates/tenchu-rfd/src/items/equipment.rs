//! An enemy's dropped weapon stays attached to the same model. Its
//! pickup body follows the first joint until someone claims it.
use super::{lifetime, manager, spawn::Factory, world::*};
use crate::{
    actors::{Actors, flags},
    bodies,
    host::Memory,
    model,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const EQUIPMENT: u32 = VELOCITY;
const PARENT: u32 = 580;

impl Factory {
    pub(crate) fn drop_weapon(
        &self,
        ram: &mut Memory<'_>,
        actors: &mut Actors,
        attachment: u32,
        origin: [f32; 4],
        category: i16,
    ) -> Result<u32> {
        let item = manager::allocate(
            ram,
            self.manager,
            self.equipment,
            self.equipment,
            SHARED_MODEL,
        )?;
        if item != 0 {
            ram.write(item + EQUIPMENT, bytes_of(&attachment))?;
            ram.write(item + HEAD, bytes_of(&origin))?;
            let mut position = origin;
            position[3] = 1.;
            lifetime::init_at(ram, item, position, category, SHARED_MODEL)?;
            lifetime::register(ram, actors, item, true)?;
            lifetime::activate(ram, item)?;
        }
        Ok(item)
    }
}

fn parent(ram: &Memory<'_>, item: u32) -> Result<u32> {
    ram.read(ram.read::<u32>(item + EQUIPMENT)? + PARENT)
}

pub(crate) fn update(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    manager: u32,
    item: u32,
    ending: bool,
) -> Result<u32> {
    let state = ram.read::<u32>(item + FLAGS)?;
    if ending || state & RETIRE != 0 {
        if state & (RETIRE | RESERVED) == RETIRE | RESERVED {
            flags(ram, parent(ram, item)? + 212, 0, 0x80000000)?;
        }
        ram.write(item + PHASE, bytes_of(&2i16))?;
    }
    match ram.read::<i16>(item + PHASE)? {
        0 => {
            let p = model::joint_point(ram, parent(ram, item)?, 1)?;
            ram.write(item + HEAD, bytes_of(&p))?;
            ram.write(item + POSITION, bytes_of(&p))?;
            bodies::stagger(ram, item, manager + manager::CONTACT_INDEX, 2, 0)?;
        }
        1 if ram.read::<u32>(item + OWNER)? == 0 || moved_on(ram, item)? => {
            flags(ram, item + FLAGS, RESERVED, 0)?;
            lifetime::activate(ram, item)?;
            ram.write(item + PHASE, &[0; 2])?;
        }
        2 => {
            let remove = lifetime::register(ram, actors, item, false)?;
            manager::release(ram, manager, item)?;
            return Ok(remove.into());
        }
        _ => {}
    }
    Ok(0)
}
