//! A grenade uses a countdown and can fail to explode. Smoke uses an
//! elapsed counter with a separate collision and sound window.
use super::{lifetime, world::*};
use crate::{
    actors::{Actors, flags},
    bodies::{self, Contacts},
    host::{Memory, op},
    math::wrap,
    random::Random,
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const REGISTER: u32 = 1;
const SMOKE: u32 = 2;
const HISS: u32 = 4;
const TICK: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    players: u32,
    split: u32,
    pal: u32,
    counter: u32,
    empty: u32,
    countdown: u32,
    explode: u32,
}

pub(super) fn source(
    ram: &Memory<'_>,
    bodies: &Contacts,
    item: u32,
    players: u32,
    split: bool,
) -> Result<u32> {
    let hit = ram.read::<u32>(item + 144)?;
    if hit == 0
        || (ram.read::<u32>(item + FLAGS)? & IGNORE_OWNER != 0
            && hit == ram.read::<u32>(item + OWNER)?)
    {
        return Ok(0);
    }
    if ram.read::<i8>(item + 138)? != 0 {
        return Ok(hit);
    }
    bodies.item_contact(ram, item, players, split)
}

pub(super) fn deflect(ram: &mut Memory<'_>, rng: &mut Random, item: u32, hit: u32) -> Result<u32> {
    if hit == 0 || hit == ram.read::<u32>(item + HIT_BODY)? {
        return Ok(0);
    }
    ram.write(item + HIT_BODY, bytes_of(&hit))?;
    flags(ram, item + FLAGS, IGNORE_OWNER, 0)?;
    let mut v = Vec3::from_array(ram.read(item + VELOCITY)?);
    v.x = -((rng.unit() * 0.6 + 0.7) * v.x);
    v.z = -((rng.unit() * 0.6 + 0.7) * v.z);
    ram.write(
        item + VELOCITY,
        bytes_of(&normalize(v).extend(0.).to_array()),
    )?;
    let speed = ram.read::<f32>(item + SPEED)? * 0.7;
    ram.write(item + SPEED, bytes_of(&speed))?;
    let pitch = wrap(ram.read::<f32>(item + ROTATION)? + std::f32::consts::PI);
    ram.write(item + ROTATION, bytes_of(&pitch))?;
    let timer = ram.read::<i16>(item + TIMER)?.wrapping_add(2);
    ram.write(item + TIMER, bytes_of(&timer))?;
    Ok(1)
}

pub(super) fn start(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    item: u32,
    pal: bool,
    countdown: u32,
) -> Result<bool> {
    ram.write(item + POST, bytes_of(&countdown))?;
    ram.write(item + TIME, bytes_of(&if pal { 360i16 } else { 300 }))?;
    flags(ram, item + FLAGS, 0, IGNORE_OWNER)?;
    ram.write(item + 136, &[2, 0])?;
    ram.write(item + 134, &[0; 2])?;
    ram.write(item + 76, bytes_of(&0f32))?;
    ram.write(item + 64, bytes_of(&[20f32, 40.]))?;
    lifetime::register(ram, actors, item, true)
}

fn smoke(ram: &mut Memory<'_>, actors: &mut Actors, item: u32, frame: &Frame) -> Result<u32> {
    let old = ram.read::<i16>(item + TIME)?;
    let elapsed = old.wrapping_add(1);
    ram.write(item + TIME, bytes_of(&elapsed))?;
    let (burst, end) = if frame.pal != 0 { (13, 266) } else { (16, 316) };
    let mut effects = 0;
    if old == burst {
        ram.write(item + 136, &[0, 2])?;
        ram.write(item + 148, bytes_of(&0x8f0020u32))?;
        let bits = ram.read::<u16>(item + 134)? | 1;
        ram.write(item + 134, bytes_of(&bits))?;
        ram.write(item + 76, bytes_of(&10f32))?;
        ram.write(item + 64, bytes_of(&[100f32, -200.]))?;
        if lifetime::register(ram, actors, item, true)? {
            effects |= REGISTER;
        }
        effects |= SMOKE;
    } else if elapsed == end {
        ram.write(item + PHASE, bytes_of(&3i16))?;
        return Ok(0);
    }
    if elapsed > 16 && elapsed < end {
        if elapsed % 13 == 0 {
            effects |= HISS;
        }
        bodies::stagger(ram, item, frame.counter, 0, 2)?;
    }
    Ok(effects)
}

fn grenade(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    rng: &mut Random,
    item: u32,
    frame: &Frame,
) -> Result<u32> {
    let previous = ram.read::<i16>(item + TIME)?;
    let left = previous.wrapping_sub(1);
    ram.write(item + TIME, bytes_of(&left))?;
    if previous < 0 {
        ram.write(item + POST, bytes_of(&frame.empty))?;
        if rng.below(10) != 0 || matches!(ram.read::<i8>(item + MODE)?, 10 | 11) {
            schedule(ram, item, frame.explode)?;
        } else {
            flags(ram, item + MODEL + 212, 0, 0x400)?;
            flags(ram, item + FLAGS, HAS_FUSE, 0)?;
            lifetime::activate(ram, item)?;
            let phase = ram.read::<i16>(item + PHASE)?.wrapping_add(1);
            ram.write(item + PHASE, bytes_of(&phase))?;
        }
    } else {
        bodies::stagger(ram, item, frame.counter, 2, 0)?;
        if source(ram, bodies, item, frame.players, frame.split != 0)? != 0 {
            schedule(ram, item, frame.explode)?;
            ram.write(item + POST, bytes_of(&frame.empty))?;
        } else if left % 20 == 0 {
            return Ok(TICK);
        }
    }
    Ok(0)
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    bodies: &Contacts,
    rng: &mut Random,
    op: u32,
    [item, context, _, _]: [u32; 4],
) -> Result<u32> {
    if op == op::ItemRebound {
        let speed = f32::from_bits(item);
        let amount = if -0.42 >= speed { -0.42 } else { speed };
        return Ok(if amount < 0. { amount * 26. } else { 1.6 }.to_bits());
    }
    let frame: Frame = ram.read(context)?;
    match op {
        op::ItemSource | op::DeflectItem => {
            let hit = source(ram, bodies, item, frame.players, frame.split != 0)?;
            if op == op::ItemSource {
                Ok(hit)
            } else {
                deflect(ram, rng, item, hit)
            }
        }
        op::SmokeBomb => smoke(ram, actors, item, &frame),
        op::GrenadeTimer => grenade(ram, bodies, rng, item, &frame),
        op::StartGrenade => Ok(u32::from(start(
            ram,
            actors,
            item,
            frame.pal != 0,
            frame.countdown,
        )?)),
        _ => unreachable!(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn smoke_staggers_immediately_at_sixty_but_waits_at_fifty() -> Result<()> {
        for (pal, burst) in [(0, 16i16), (1, 13)] {
            let mut ram = Memory(&mut [0; 1024]);
            let item = 32;
            let mut actors = Actors::default();
            let frame = Frame {
                pal,
                counter: 900,
                ..Frame::zeroed()
            };
            ram.write(item + TIME, bytes_of(&burst))?;
            ram.write(frame.counter, &[1])?;
            assert_eq!(
                smoke(&mut ram, &mut actors, item, &frame)?,
                REGISTER | SMOKE
            );
            if pal != 0 {
                assert_eq!(ram.read::<[u8; 2]>(item + 136)?, [0, 2]);
                for _ in 0..2 {
                    smoke(&mut ram, &mut actors, item, &frame)?;
                }
                assert_eq!(ram.read::<u8>(frame.counter)?, 1);
                smoke(&mut ram, &mut actors, item, &frame)?;
            }
            assert_eq!(ram.read::<u8>(frame.counter)?, 2);
            assert_eq!(ram.read::<[u8; 2]>(item + 136)?, [0, 0]);
        }
        Ok(())
    }
}
