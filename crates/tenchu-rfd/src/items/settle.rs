//! Settled pickups poll moving floors across updates. Only one probe
//! per manager tick can advance an item from resting to falling.
use super::{
    draw, lifetime, manager,
    motion::{self, Motion},
    world::*,
};
use crate::{
    actors::{Actors, flags},
    host::{Memory, op},
    math::wrap,
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::Result;

const FLOOR_TIMER: u32 = 184;

#[derive(PartialEq, Eq)]
enum Support {
    Waiting,
    Found,
    Lost,
}

fn support(
    ram: &mut Memory<'_>,
    motion: &mut Motion<'_>,
    item: u32,
    manager: u32,
) -> Result<Support> {
    let checked = manager + manager::FLOOR_CHECKED;
    if ram.read::<u32>(item + FLAGS)? & motion::SPECIAL_FLOOR == 0 || ram.read::<u8>(checked)? != 0
    {
        return Ok(Support::Waiting);
    }
    let timer = ram.read::<i16>(item + FLOOR_TIMER)?.wrapping_add(1);
    if timer <= 20 {
        ram.write(item + FLOOR_TIMER, bytes_of(&timer))?;
        return Ok(Support::Waiting);
    }
    ram.write(checked, &[1])?;
    ram.write(item + FLOOR_TIMER, &[0; 2])?;
    let hit = motion.advance(
        ram,
        item,
        Vec3::new(0., 40., 0.),
        10.,
        item + HEAD,
        item + SURFACE_NORMAL,
    )?;
    let p = ram.read::<[f32; 4]>(item + HEAD)?;
    ram.write(item + POSITION, bytes_of(&p))?;
    Ok(if hit & motion::FLOOR != 0 {
        Support::Found
    } else {
        Support::Lost
    })
}

pub(crate) fn settle(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    geometry: (&mut crate::collision::Stage, &crate::terrain::Terrain),
    op: u32,
    [item, manager, index, params]: [u32; 4],
) -> Result<u32> {
    let [spacing, throw, pal] = ram.read::<[u32; 3]>(params)?;
    let mut motion = Motion {
        stage: geometry.0,
        terrain: geometry.1,
        spacing: f32::from_bits(spacing),
        index,
    };
    if op == op::ItemSupport {
        return Ok(support(ram, &mut motion, item, manager)? as u32);
    }
    let mut register = false;
    if ram.read::<i16>(item + PHASE)? == 0 {
        let mut center = ram.read::<[f32; 4]>(item + HEAD)?;
        center[1] += 8.;
        ram.write(item + SHADOW, bytes_of(&center))?;
        if op != op::PlacedItem {
            ram.write(item + 64, bytes_of(&[30f32, -20.]))?;
            lifetime::activate(ram, item)?;
            register = lifetime::register(ram, actors, item, true)?;
        }
        if op == op::LandKey {
            ram.write(item + TIME, &[0; 2])?;
        }
        ram.write(item + PHASE, bytes_of(&1i16))?;
    }
    if support(ram, &mut motion, item, manager)? == Support::Lost {
        schedule(ram, item, throw)?;
        ram.write(item + MODE, &[9])?;
        flags(ram, item + FLAGS, ACTIVE, 0)?;
    }
    if op == op::LandKey {
        draw::flash(ram, item, pal != 0)?;
    }
    Ok(u32::from(register))
}

pub(crate) fn wait(ram: &mut Memory<'_>, op: u32, [item, action, _, _]: [u32; 4]) -> Result<()> {
    if op == op::SpinItem {
        let pitch = ram.read::<f32>(item + ROTATION)?;
        return ram.write(item + ROTATION, bytes_of(&wrap(pitch + 0.34906587)));
    }
    let replace = op == op::WaitReplaceItem;
    if replace && ram.read::<i16>(item + PHASE)? == 0 {
        ram.write(item + 136, &[0])?;
        ram.write(item + PHASE, bytes_of(&1i16))?;
    }
    let owner = ram.read::<u32>(item + OWNER)?;
    if u32::from(ram.read::<u16>(item + OWNER_ACTION)?) != ram.read::<u32>(owner + 808)? {
        let clear = if replace { RESERVED } else { RESERVED | ACTIVE };
        flags(ram, item + FLAGS, clear, 0)?;
        schedule(ram, item, action)?;
        if replace {
            lifetime::activate(ram, item)?;
        }
    }
    Ok(())
}
