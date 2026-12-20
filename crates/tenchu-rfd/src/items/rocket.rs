//! A launched firework switches from a travelling hitbox to a stationary
//! blast on impact. A clear ascent leaves the sound source on the ground.
use super::{manager, world::*};
use crate::{
    bodies,
    effects::fireworks,
    host::{Host, Memory, op},
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::Result;

const RISE: u32 = 700;
const ALPHA: u32 = 364;

fn damage(
    ram: &mut Memory<'_>,
    item: u32,
    mask: u32,
    dimensions: [f32; 2],
    amount: f32,
) -> Result<()> {
    damage_body(ram, item, mask)?;
    ram.write(item + 64, bytes_of(&dimensions))?;
    ram.write(item + 76, bytes_of(&amount))
}

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [item, manager, pal, resume]: [u32; 4],
) -> Result<u32> {
    let pal = pal != 0;
    let mut phase = ram.read::<i16>(item + PHASE)?;
    if phase == 0 {
        ram.write(item + 64, bytes_of(&10f32))?;
        ram.write(item + HEAD + 12, bytes_of(&1f32))?;
        let mut origin = ram.read::<[f32; 4]>(item + HEAD)?;
        origin[1] -= 120.;
        ram.write(item + POSITION, bytes_of(&origin))?;
        ram.write(item + VELOCITY, bytes_of(&[0f32, -40., 0., 0.]))?;
        ram.write(item + RISE, &[0; 4])?;
        phase = 1;
        ram.write(item + PHASE, bytes_of(&phase))?;
        ram.write(item + TIME, bytes_of(&if pal { 150i16 } else { 180 }))?;
    }
    let time = ram.read::<i16>(item + TIME)?;
    match phase {
        1 => {
            let next = time.wrapping_sub(1);
            ram.write(item + TIME, bytes_of(&next))?;
            if next < 0 {
                fireworks::trail(host, ram, ram.read(item + HEAD)?, 20)?;
                damage(ram, item, 0x800003, [60., -20.], 40.)?;
                ram.write(item + PHASE, bytes_of(&2i16))?;
                return Ok(1);
            }
        }
        2 => {
            let position: Vec3 = ram.read(item + POSITION)?;
            let velocity: Vec3 = ram.read(item + VELOCITY)?;
            if host
                .collision
                .shot_hit(position, velocity, ram.read(item + 64)?, 0x40000, 0)
                .is_some()
            {
                ram.write(item + PHASE, bytes_of(&10i16))?;
                ram.write(item + TIME, bytes_of(&if pal { 8i16 } else { 10 }))?;
            } else {
                ram.write(item + POSITION + 4, bytes_of(&(position.y + velocity.y)))?;
                let distance = ram.read::<f32>(item + RISE)? + velocity.y.abs();
                ram.write(item + RISE, bytes_of(&distance))?;
                if distance > 3000. {
                    ram.write(item + PHASE, bytes_of(&3i16))?;
                }
            }
        }
        3 => {
            manager::request(
                ram,
                &mut host.rng,
                op::SetItemEffect,
                [manager, if pal { 250 } else { 300 }, item + POSITION, 0],
            )?;
            fireworks::sky(host, ram, ram.read(item + POSITION)?)?;
            let origin = ram.read::<[f32; 4]>(item + HEAD)?;
            ram.write(item + POSITION, bytes_of(&origin))?;
            ram.write(item + PHASE, bytes_of(&20i16))?;
            return Ok(2);
        }
        10 if resume == 0 => return Ok(3),
        10 if resume == 1 => {
            damage(ram, item, 0xcf0003, [100., -180.], 70.)?;
            let position = ram.read::<[f32; 4]>(item + POSITION)?;
            ram.write(item + VELOCITY, bytes_of(&position))?;
            return Ok(0);
        }
        10 | 11 => {
            if phase == 10 {
                let y = ram.read::<f32>(item + POSITION + 4)? - ram.read::<f32>(item + 68)?;
                ram.write(item + POSITION + 4, bytes_of(&y))?;
                ram.write(item + PHASE, bytes_of(&11i16))?;
            }
            bodies::stagger(ram, item, manager + manager::CONTACT_INDEX, 0, 2)?;
            let next = time.wrapping_sub(1);
            ram.write(item + TIME, bytes_of(&next))?;
            if next < 0 {
                ram.write(item + PHASE, bytes_of(&20i16))?;
            }
        }
        20 => {
            let alpha = ram.read::<f32>(item + ALPHA)? - if pal { 1.68 } else { 1.4 };
            ram.write(item + ALPHA, bytes_of(&alpha))?;
            if alpha < 10. {
                retire(ram, item)?;
            }
            let next = time.wrapping_add(1);
            ram.write(item + TIME, bytes_of(&next))?;
            if next % 4 == 0 {
                return Ok(4);
            }
        }
        _ => {}
    }
    Ok(0)
}
