//! The initial hand pose also selects the release policy. Some hidden
//! items drop when interrupted, while others retire without a draw.
use super::{
    attachment::{drop_item, hand},
    world::*,
};
use crate::{actors::flags, host::Memory, math::wrap, model::submit::attach, random::Random};
use bytemuck::bytes_of;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use tenchu_assets::Result;

const FUSE: u32 = 0x80000;
const DRAW: u32 = 1;
const LIGHT_FUSE: u32 = 2;
const FUSE_SOUND: u32 = 4;

fn initial(ram: &mut Memory<'_>, item: u32) -> Result<u32> {
    let model = ram.read::<u32>(item + OWNER)? + 160;
    let id = ram.read::<u16>(model + 216)?;
    let [x, _, z] = ram.read::<[f32; 3]>(model + 128)?;
    ram.write(item + SURFACE_NORMAL, bytes_of(&[x.sin(), 0., z.cos(), 0.]))?;
    let mut joint = if id == 47 {
        11
    } else {
        ram.read::<u16>(item + JOINT)?
    };
    let mut position = [0f32, 0., 0., 1.];
    let mut rotation = [0f32; 4];
    let mut phase = 1i16;
    let mut state = ATTACHED;
    let code = ram.read::<i16>(item + CATEGORY)?;
    match code {
        10023 | 10027 => {
            if code == 10027 {
                position[2] = -10.;
            }
            let variant = ram.read::<i16>(item + 716)?;
            rotation[1] = wrap(f32::from(variant) * -0.19634955 - FRAC_PI_4);
            phase = 2;
        }
        10000..=10002 => {
            rotation[0] = -0.31415927;
            rotation[1] = FRAC_PI_2;
            position[1] = 5.;
            phase = 2;
        }
        10030 => {
            rotation[1] = PI;
            position[1] = 3.;
            position[2] = -20.;
        }
        10006 => {
            position[1] = 5.;
            position[2] = -10.;
        }
        10009 | 10003 | 10004 | 10014 | 10046 | 10048 | 10058 => {
            let lit = ram.read::<i8>(item + MODE)? == 11;
            if code == 10009 && lit {
                state |= FUSE;
                phase = 7;
            }
            rotation[0] = FRAC_PI_2;
            position[1] = 5.;
            if id == 43 && !lit {
                state |= CULLED;
                phase = 3;
            }
        }
        10012 => {
            rotation[0] = FRAC_PI_2;
            rotation[1] = FRAC_PI_2;
            position[1] = 5.;
        }
        10026 => {
            joint = 5;
            state |= CULLED;
            phase = 2;
        }
        10007 => {
            position = [-2., 3., 25., 1.];
            phase = 5;
        }
        10008 | 10054 | 10055 => {
            state |= CULLED;
            phase = 3;
        }
        10015 | 10017 | 10020 | 10029 => {
            state |= CULLED;
            phase = 4;
        }
        _ => position[1] = 3.,
    }
    attach(ram, item + MODEL, model, joint, 0)?;
    ram.write(item + HEAD, bytes_of(&position))?;
    ram.write(item + ROTATION, bytes_of(&rotation))?;
    ram.write(item + PHASE, bytes_of(&phase))?;
    flags(ram, item + FLAGS, 0, state)?;
    Ok(if state & FUSE != 0 { LIGHT_FUSE } else { 0 })
}

pub(crate) fn hold(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    [item, drop, played, _]: [u32; 4],
) -> Result<u32> {
    let phase = ram.read::<i16>(item + PHASE)?;
    let mut effect = 0;
    match phase {
        0 => effect = initial(ram, item)?,
        1 => {
            if moved_on(ram, item)? {
                flags(ram, item + FLAGS, CULLED, 0)?;
                drop_item(ram, rng, item, drop)?;
            }
        }
        2 | 3 => {
            if moved_on(ram, item)? {
                retire(ram, item)?;
            }
            if phase == 3 {
                return Ok(0);
            }
        }
        7 if played == 0 => {
            hand(ram, item)?;
            return Ok(FUSE_SOUND);
        }
        4..=7 => {
            if moved_on(ram, item)? {
                if matches!(phase, 5 | 7) && ram.read::<u32>(item + FLAGS)? & CONSUMED != 0 {
                    retire(ram, item)?;
                } else {
                    drop_item(ram, rng, item, drop)?;
                    flags(ram, item + FLAGS, CULLED, 0)?;
                    return Ok(0);
                }
            }
            if phase == 4 {
                return Ok(0);
            }
        }
        _ => {}
    }
    if ram.read::<u32>(item + FLAGS)? & CULLED == 0 {
        effect |= DRAW;
    }
    Ok(effect)
}
