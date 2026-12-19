//! An alert guard remembers the last visible position. A new noise can
//! start a search, prolong it or interrupt a scripted conversation.
use crate::{
    actors::{flags, target},
    enemy::noise,
    host::{Host, Memory, op},
    math::wrap,
};
use bytemuck::bytes_of;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};
use tenchu_assets::Result;

const TARGET: u32 = 1268;
const HEADING: u32 = 292;
const PHASE: u32 = 1276;
const TIMER: u32 = 1280;
const COMBAT: u32 = 1228;
const ALERT: u32 = 1224;
const VISIBLE: u32 = 0x80000000;
const ROUTE: u32 = 696;

fn remember(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if ram.read::<u16>(actor + ALERT)? & 8 != 0 && ram.read::<u32>(actor + COMBAT)? & VISIBLE != 0 {
        let target = ram.read::<u32>(actor + TARGET)?;
        if target != 0 {
            let p = ram.read::<[f32; 4]>(target + 32)?;
            ram.write(actor + ROUTE, bytes_of(&p))?;
            flags(ram, actor + COMBAT, 0, 0x100)?;
        }
    }
    Ok(())
}

pub(super) fn facing(ram: &Memory<'_>, actor: u32, limit: f32) -> Result<bool> {
    let target = ram.read::<u32>(actor + TARGET)?;
    if target == 0 {
        return Ok(false);
    }
    let [x, z] = target::delta(ram, target + 32, actor + 32)?;
    Ok(wrap(wrap(x.atan2(z)) - ram.read::<f32>(actor + HEADING)?).abs() < limit)
}

fn aim(ram: &mut Memory<'_>, actor: u32, point: u32, mode: u32) -> Result<()> {
    let heading = ram.read::<f32>(actor + HEADING)?;
    let (angle, pitch) = if facing(ram, actor, FRAC_PI_2)?
        && ram.read::<u16>(actor + ALERT)? == 8
        && (ram.read::<u32>(actor + COMBAT)? & VISIBLE != 0 || !matches!(mode, 0 | 3))
        && ram.read::<u32>(actor + 800)? & 0x16081040 == 0
    {
        let [x, z] = target::delta(ram, point, actor + 32)?;
        let [a, b, c] = ram.read::<[f32; 3]>(point)?;
        let [sx, sy, sz] = ram.read::<[f32; 3]>(actor + 600)?;
        let dx = sx - a;
        let dz = sz - c;
        (wrap(x.atan2(z)), (sy - b).atan2((dx * dx + dz * dz).sqrt()))
    } else {
        (heading, 0.)
    };
    let mut turn = angle - heading;
    if turn > PI {
        turn -= TAU
    } else if turn < -PI {
        turn += TAU
    }
    let [yaw, tilt] = ram.read::<[f32; 2]>(actor + 264)?;
    let next = [
        yaw + wrap(0. - turn.clamp(-0.87266463, 0.87266463) - yaw) * 0.08,
        tilt + wrap(pitch.clamp(-FRAC_PI_6, 0.43633232) - tilt) * 0.08,
    ];
    ram.write(actor + 264, bytes_of(&next))
}

fn ambient(model: u16, frame: u32) -> u32 {
    match model {
        19 | 43 if frame.is_multiple_of(100) => 3202,
        44 if frame.is_multiple_of(120) => 3228,
        _ => 0,
    }
}

impl<S> Host<S> {
    fn hear(&mut self, ram: &mut Memory<'_>, actor: u32, stage: u32, pal: bool) -> Result<u32> {
        let alert = ram.read::<u16>(actor + ALERT)?;
        if matches!(alert, 16 | 8) || ram.read::<u32>(actor + 800)? & 0x24489bc4 != 0 {
            return Ok(0);
        }
        let group = ram.read::<u16>(actor + 1302)?;
        if ram.read::<u8>(stage + 0x2d4 + u32::from(group))? != 0 {
            return Ok(0);
        }
        let Some(position) = noise::audible(ram, stage, actor)? else {
            return Ok(0);
        };
        flags(ram, actor + COMBAT, 0, 0x80000)?;
        flags(ram, actor + 1232, 0, 0x400)?;
        if ram.read::<u16>(actor + 1244)? != 14 {
            if alert != 2 {
                ram.write(actor + PHASE, bytes_of(&0u16))?;
                ram.write(actor + TIMER, bytes_of(&0i32))?;
            } else {
                let ticks = self.rng.below(120) + 480;
                ram.write(
                    actor + TIMER,
                    bytes_of(&if pal { ticks * 50 / 60 } else { ticks }),
                )?;
            }
            ram.write(actor + ALERT, bytes_of(&2u16))?;
            ram.write(actor + ROUTE, bytes_of(&position))?;
            return Ok(2);
        }
        ram.write(actor + ALERT, bytes_of(&2u16))?;
        ram.write(actor + TIMER, bytes_of(&0i32))?;
        flags(ram, actor + COMBAT, 0, 0x8080)?;
        if ram.read::<u16>(actor + PHASE)? < 200 {
            let talking = matches!(ram.read::<u32>(actor + 792)?, 196 | 198);
            ram.write(actor + PHASE, bytes_of(&if talking { 200u16 } else { 0 }))?;
        }
        Ok(1)
    }

    pub(super) fn attention(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, _]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::RememberTarget => remember(ram, a)?,
            op::EnemyAim => aim(ram, a, b, c)?,
            op::EnemyFacing => return Ok(u32::from(facing(ram, a, f32::from_bits(b))?)),
            op::EnemyHear => return self.hear(ram, a, b, c != 0),
            op::EnemyAmbient => return Ok(ambient(ram.read(a + 376)?, b)),
            _ => unreachable!(),
        }
        Ok(0)
    }
}
