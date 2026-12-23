//! Credit can belong to the source body, an owner in one of several
//! different slots, or nobody. Impact direction has its own source.
use super::*;
use crate::actors::health::Queue;
use std::f32::consts::FRAC_PI_2;

pub(crate) fn owner(ram: &Memory<'_>, source: u32) -> Result<u32> {
    let category = ram.read::<i16>(source + 132)?;
    match category {
        10018 | 10031 => {
            let actor = ram.read::<u32>(source + 576)?;
            Ok(if actor != 0 && ram.read::<i16>(actor + 132)? == 13009 {
                0
            } else {
                actor
            })
        }
        13000 => ram.read(source + 176),
        13001 => ram.read(source + 160),
        10032 | 10047 | 11000 | 12000 | 13002..=13007 | 13009 | 13010 => Ok(0),
        10000..=19999 => {
            if ram.read::<i8>(source + world::MODE)? == 10 {
                Ok(0)
            } else {
                ram.read(source + world::OWNER)
            }
        }
        _ => Ok(source),
    }
}

fn facing(ram: &mut Memory<'_>, actor: u32, source: u32) -> Result<()> {
    let category = ram.read::<i16>(source + 132)?;
    let origin = if category == 10002 {
        ram.read(source + world::OWNER)?
    } else {
        source
    };
    let [x, _, z] = ram.read::<[f32; 3]>(actor + 32)?;
    let [sx, _, sz] = ram.read::<[f32; 3]>(origin + 32)?;
    let offset = [sx - x, 0., sz - z, 0.];
    let angle = target::relative(offset[0], offset[2], ram.read(actor + HEADING)?);
    ram.write(actor + DAMAGE, bytes_of(&offset))?;
    ram.write(actor + ANGLE, bytes_of(&angle))?;
    let front = (-FRAC_PI_2..=FRAC_PI_2).contains(&angle);
    flags(ram, actor + COMBAT, FRONT, if front { FRONT } else { 0 })?;
    ram.write(actor + DAMAGE + 37, &[0])?;
    ram.write(actor + DAMAGE + 20, bytes_of(&category))?;
    ram.write(actor + SOURCE, bytes_of(&source))
}

pub(super) fn remember_health(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let current = ram.read::<f32>(actor + 72)?;
    ram.write(actor + 84, bytes_of(&current))
}

pub(crate) fn record(
    ram: &mut Memory<'_>,
    actor: u32,
    source: u32,
    keep: bool,
    queue: Queue,
) -> Result<()> {
    if !keep {
        facing(ram, actor, source)?;
    }
    let attacker = owner(ram, source)?;
    ram.write(actor + 1160, bytes_of(&[actor, source, attacker]))?;
    if crate::arena::is_player(ram.read::<u8>(actor + 915)?)
        && attacker != 0
        && (queue.online != 0 || !crate::arena::is_player(ram.read::<u8>(attacker + 915)?))
    {
        remember_health(ram, attacker)?;
        let effect = u32::from(ram.read::<u8>(actor + 1366)? & 3 != 0);
        queue.display(ram, attacker, actor, true, effect)?;
    }
    Ok(())
}

pub(crate) fn apply(
    ram: &mut Memory<'_>,
    actor: u32,
    source: u32,
    damage: u32,
    queue: Queue,
) -> Result<()> {
    remember_health(ram, actor)?;
    ram.write(source + 148, bytes_of(&damage))?;
    record(ram, actor, source, false, queue)?;
    ram.write(actor + MODEL + 128, &[0; 4])?;
    ram.write(actor + DAMAGE + 36, &[1])?;
    ram.write(actor + COUNT, &[0; 4])?;
    actions::behavior(ram, actor, 6)?;
    let action = if damage & 0x10 != 0 {
        81
    } else if damage & 4 != 0 {
        75
    } else if damage & 2 != 0 {
        73
    } else if damage & 0x1000 != 0 {
        85
    } else if damage & 8 != 0 {
        72
    } else if damage & 0x20 != 0 {
        68
    } else {
        71
    };
    actions::set(ram, actor, action)
}
