use super::*;
use crate::math;
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) const ATTACKS: [[u32; 6]; 3] = [
    [0x4cdcc8, 0x4cdd04, 0x4cdd28, 0x4cdd64, 0x4cdda0, 0x4cddb8],
    [0x4d1ee4, 0x4d1f08, 0x4d1f2c, 0x4d1f50, 0x4d1f74, 0x4d1f98],
    [0x4d3b00, 0x4d3ab8, 0x4d3b28, 0x4d3b88, 0x4d3bb8, 0x4d3be8],
];

const FRONT: usize = 0;
const REAR: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;
pub(super) const ABOVE: usize = 4;

pub(super) fn hero(ram: &Memory<'_>, actor: u32) -> Result<usize> {
    let kind = ram.read::<u32>(actor + 816)?;
    Ok(match ram.read::<u8>(kind)? {
        1 => 1,
        2 => 2,
        _ => 0,
    })
}

impl Scripts {
    pub fn begin(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, direction, base, idle]: [u32; 4],
    ) -> Result<u32> {
        let side = direction as usize;
        if side > ABOVE {
            return Err("Invalid RFD stealth direction".into());
        }
        let phase = ram.read::<i16>(actor + PHASE)?;
        if phase != 0 {
            let active = if side == ABOVE {
                matches!(phase, 3..=5)
            } else {
                matches!(phase, 1 | 2)
            };
            return Ok(if active && ram.read::<u32>(actor + 1216)? != 0 {
                2
            } else {
                0
            });
        }
        self.bind(ram, base)?;
        let hero = hero(ram, actor)?;
        let clip = [85u32, 87, 89, 91, 93][side];
        let shot = [0u32, 1, 3, 2, 4][side];
        let blend = [13, 12, 14, 15, 16][side];
        ram.write(actor + 1768, bytes_of(&clip))?;
        ram.write(actor + 1776, bytes_of(&u32::from(side != FRONT)))?;
        ram.write(actor + 772, bytes_of(&shot))?;
        ram.write(actor + 913, &[blend])?;
        if side >= LEFT {
            ram.write(actor + 764, &[0; 2])?;
        }
        if side == ABOVE {
            flags(ram, actor + FLAGS, 0x460000, 0)?;
            flags(ram, actor + 160 + 80, 1, 0)?;
            ram.write(actor + 776, bytes_of(&idle))?;
            ram.write(actor + 784, bytes_of(&idle))?;
            ram.write(actor + 1772, bytes_of(&94u32))?;
        }
        if hero == 2 && side == ABOVE {
            ram.write(actor + 1216, &[0; 4])?;
            return Ok(0);
        }
        let events = base + (((VICTIMS.len() + hero) * CLIPS.len() + side) * STRIDE) as u32;
        ram.write(actor + 1216, bytes_of(&events))?;
        let turn = if hero == 1 {
            [
                -PI / 5.,
                2.670_354,
                -std::f32::consts::FRAC_PI_3,
                0.9948377,
                2.443_461,
            ][side]
        } else {
            0.
        };
        ram.write(actor + 1788, bytes_of(&turn))?;
        if side != ABOVE {
            let victim = ram.read(actor + OTHER)?;
            face(ram, actor, victim, side)?;
        }
        Ok(u32::from(side == FRONT && hero == 2))
    }
}

pub(super) fn face(ram: &mut Memory<'_>, actor: u32, victim: u32, side: usize) -> Result<()> {
    let (a, b) = if side == REAR {
        (victim, actor)
    } else {
        (actor, victim)
    };
    let a: [f32; 3] = ram.read(a + 600)?;
    let b: [f32; 3] = ram.read(b + 600)?;
    let mut heading = math::wrap((a[0] - b[0]).atan2(a[2] - b[2]));
    heading = match side {
        LEFT => math::wrap(heading - FRAC_PI_2),
        RIGHT => math::wrap(heading + FRAC_PI_2),
        _ => heading,
    };
    let view = match side {
        REAR => math::wrap(heading + PI),
        LEFT => math::wrap(heading + FRAC_PI_2),
        RIGHT => math::wrap(heading - FRAC_PI_2),
        _ => heading,
    };
    ram.write(victim + HEADING, bytes_of(&heading))?;
    ram.write(actor + HEADING, bytes_of(&heading))?;
    ram.write(actor + VIEW, bytes_of(&view))?;
    if matches!(side, LEFT | RIGHT | REAR) {
        flags(
            ram,
            actor + FLAGS,
            0,
            if side == REAR { 0x400100 } else { 0x100 },
        )?;
    }
    Ok(())
}
