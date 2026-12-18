//! The charm remains a contact body while the owner is hidden. Its
//! collision timer and the owner's revival countdown run independently.
use super::{
    aim,
    motion::{FLOOR, Motion},
    world::*,
};
use crate::{
    actors::flags,
    bodies,
    collision::Stage,
    host::{Memory, op},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const DRAW: u32 = 1;
const REGISTER: u32 = 2;
const EFFECT: u32 = 3;
const UNREGISTER: u32 = 4;
const REMOVE: u32 = 5;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Hooks {
    empty: u32,
    contact: u32,
    bounce: u32,
    land: u32,
    counter: u32,
    index: u32,
    spacing: f32,
    pal: u32,
}

fn contact(ram: &mut Memory<'_>, item: u32, counter: u32) -> Result<u32> {
    if ram.read::<u32>(item + FLAGS)? & TRIGGERED != 0 {
        let alpha = ram.read::<f32>(item + 364)? - 0.8;
        ram.write(item + 364, bytes_of(&alpha))?;
        if alpha <= 10. {
            return Ok(REMOVE);
        }
    }
    let time = ram.read::<i16>(item + TIME)?;
    ram.write(item + TIME, bytes_of(&time.wrapping_sub(1)))?;
    if time > 0 {
        bodies::stagger(ram, item, counter, 0, 2)?;
        Ok(0)
    } else {
        Ok(UNREGISTER)
    }
}

fn begin(ram: &mut Memory<'_>, item: u32, empty: u32, rate: i16) -> Result<()> {
    let owner = ram.read::<u32>(item + OWNER)?;
    let p = ram.read::<[f32; 4]>(owner + POSITION)?;
    let heading = ram.read::<f32>(item + 52)?;
    ram.write(item + SPEED, &[0; 4])?;
    ram.write(item + 704, bytes_of(&[0i16, rate]))?;
    ram.write(item + POSITION, bytes_of(&p))?;
    ram.write(item + HEAD, bytes_of(&p))?;
    ram.write(item + ROTATION + 4, bytes_of(&heading))?;
    ram.write(item + VELOCITY, &[0; 16])?;
    ram.write(item + STEP + 4, &[0; 4])?;
    ram.write(item + STEP + 12, &[0; 4])?;
    ram.write(item + 696, bytes_of(&-4f32))?;
    ram.write(item + POST, bytes_of(&empty))?;
    ram.write(item + MODE, &[0])?;
    flags(ram, item + FLAGS, 0x200, 0)?;
    ram.write(item + PHASE, bytes_of(&1i16))
}

fn activate(ram: &mut Memory<'_>, item: u32) -> Result<()> {
    ram.write(item + 136, &[0, 2])?;
    ram.write(item + 148, bytes_of(&0x8f0020u32))?;
    let collision = ram.read::<u16>(item + 134)? | 1;
    ram.write(item + 134, bytes_of(&collision))?;
    ram.write(item + 76, bytes_of(&10f32))?;
    ram.write(item + 64, bytes_of(&[200f32, -200.]))
}

impl Motion<'_> {
    fn charm_step(&mut self, ram: &mut Memory<'_>, item: u32, hooks: &Hooks) -> Result<u32> {
        let velocity = Vec3::from_array(ram.read(item + VELOCITY)?);
        let speed = ram.read::<f32>(item + SPEED)?;
        let mut delta = Vec3::new(
            velocity.x * speed,
            ram.read(item + STEP + 4)?,
            velocity.z * speed,
        );
        ram.write(item + STEP, bytes_of(&delta.to_array()))?;
        let hit = self.advance(ram, item, delta, 10., item + HEAD, item + SURFACE_NORMAL)?;
        let p = ram.read::<[f32; 4]>(item + HEAD)?;
        ram.write(item + POSITION, bytes_of(&p))?;
        if hit & FLOOR != 0 {
            schedule(ram, item, hooks.land)?;
        } else if hit != 0 {
            schedule(ram, item, hooks.bounce)?;
        } else {
            delta.y += 0.5;
            ram.write(item + STEP + 4, bytes_of(&delta.y))?;
            let speed = speed - 0.06;
            let speed = if speed <= 0. { 0. } else { speed };
            ram.write(item + SPEED, bytes_of(&speed))?;
        }
        Ok(DRAW)
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    op: u32,
    item: u32,
    address: u32,
) -> Result<u32> {
    let hooks: Hooks = ram.read(address)?;
    let rate = if hooks.pal != 0 { 50i16 } else { 60 };
    let duration = rate + rate / 2;
    let phase = ram.read::<i16>(item + PHASE)?;
    match op {
        op::CharmContact => return contact(ram, item, hooks.counter),
        op::CharmRetire => {
            retire(ram, item)?;
            ram.write(item + POST, bytes_of(&hooks.empty))?;
            return Ok(0);
        }
        op::CharmEffect => {
            ram.write(item + TIME, bytes_of(&duration))?;
            return Ok(EFFECT);
        }
        op::CharmStarted => {
            ram.write(item + POST, bytes_of(&hooks.contact))?;
            ram.write(item + PHASE, bytes_of(&2i16))?;
            return Ok(0);
        }
        op::UseCharm => match phase {
            0 => {
                begin(ram, item, hooks.empty, rate)?;
                return Ok(0);
            }
            1 => {
                activate(ram, item)?;
                return Ok(REGISTER);
            }
            2 => {
                if ram.read::<i16>(item + TIME)? > duration - rate / 4 {
                    return Ok(0);
                }
                flags(ram, item + FLAGS, 0, CONSUMED)?;
                ram.write(item + PHASE, bytes_of(&3i16))?;
            }
            3 => {}
            _ => return Ok(0),
        },
        op::BounceCharm => {
            if phase == 0 {
                let yaw = aim::turn(ram, item, item + VELOCITY)?.acos();
                ram.write(item + ROTATION + 4, bytes_of(&yaw))?;
                ram.write(item + PHASE, bytes_of(&1i16))?;
            }
        }
        op::LandCharm => {
            if phase == 0 {
                ram.write(item + PHASE, bytes_of(&3i16))?;
            }
            if matches!(phase, 0 | 2 | 3) {
                return Ok(DRAW);
            }
        }
        _ => unreachable!(),
    }
    Motion {
        stage,
        terrain,
        spacing: hooks.spacing,
        index: hooks.index,
    }
    .charm_step(ram, item, &hooks)
}
