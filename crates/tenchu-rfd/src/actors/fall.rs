//! Positive Y is down. Only upward speed is limited, and the timing
//! conversion applies to the displacement after acceleration.
use super::{flags, strikes};
use crate::{
    collision::Stage,
    host::{Memory, op},
    model,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const OFFSET: u32 = 848;
const PITCH: u32 = 288;
const HEADING: u32 = PITCH + 4;
const FLAGS: u32 = 796;
const DELAY: u32 = 1212;

pub(super) fn start(ram: &mut Memory<'_>, actor: u32, distance: f32, step: f32) -> Result<()> {
    flags(ram, actor + FLAGS, 0, 0x40)?;
    ram.write(actor + OFFSET, bytes_of(&[distance, 0., step]))
}

pub(super) fn offset(ram: &mut Memory<'_>, actor: u32, point: u32) -> Result<()> {
    let mut position = ram.read(point)?;
    offset_point(ram, actor, &mut position)?;
    ram.write(point, bytes_of(&position))
}

pub(crate) fn offset_point(ram: &Memory<'_>, actor: u32, point: &mut [f32; 4]) -> Result<()> {
    let heading = ram.read::<f32>(actor + HEADING)?;
    let distance = ram.read::<f32>(actor + OFFSET + 4)?;
    strikes::shift(point, heading, distance);
    Ok(())
}

fn advance(ram: &mut Memory<'_>, actor: u32, reverse: bool, idle: u32) -> Result<()> {
    let [goal, old, step] = ram.read::<[f32; 3]>(actor + OFFSET)?;
    let distance = if reverse { old - step } else { old + step };
    let (high, low) = if step > 0. {
        (distance, goal)
    } else {
        (goal, distance)
    };
    let done = if reverse { low >= high } else { high >= low };
    if done {
        if reverse {
            ram.write(actor + 776, bytes_of(&idle))?;
            flags(ram, actor + FLAGS, 0x40, 0)?;
        } else {
            ram.write(actor + 784, bytes_of(&idle))?;
        }
    }
    ram.write(
        actor + OFFSET + 4,
        bytes_of(&if done { goal } else { distance }),
    )
}

fn reach(ram: &mut Memory<'_>, actor: u32, height: f32, out: u32) -> Result<()> {
    let mut joint = model::joint_point(ram, actor + 160, 4)?;
    joint[1] = if joint[1] > height {
        height - 60.
    } else {
        joint[1] - 60.
    };
    let angle = ram.read::<f32>(actor + HEADING)?;
    let (sin, cos) = (angle.sin(), angle.cos());
    joint[0] += sin * 40.;
    joint[2] += cos * 40.;
    let delta = [-sin * 120., 90., -cos * 120., 1.];
    ram.write(actor + 32, bytes_of(&joint))?;
    ram.write(out, bytes_of(&delta))
}

fn motion(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<()> {
    let mut speed = ram.read::<f32>(actor + 888)? + ram.read::<f32>(actor + 880)?;
    let limit = if pal { -35. } else { -45. };
    if speed < limit {
        speed = limit;
    }
    let y = ram.read::<f32>(actor + 636)? + if pal { speed * 6. / 5. } else { speed };
    ram.write(actor + 888, bytes_of(&speed))?;
    ram.write(actor + 636, bytes_of(&y))?;
    if y >= 0. {
        flags(ram, actor + FLAGS, 0, 0x40000)?;
    }
    if ram.read::<i16>(actor + 844)? > 0 {
        strikes::movement(ram, actor, ram.read(actor + 836)?, 3.6)?;
    }
    Ok(())
}

pub(crate) fn movement(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    service: u32,
    [actor, b, c, d]: [u32; 4],
) -> Result<()> {
    match service {
        op::StartOffset => start(ram, actor, f32::from_bits(b), f32::from_bits(c)),
        op::ForwardOffset => offset(ram, actor, b),
        op::StepOffset => advance(ram, actor, b != 0, c),
        op::GrappleReach => reach(ram, actor, f32::from_bits(b), c),
        op::FallMotion => {
            if b != 0 {
                let remaining = ram.read::<i16>(actor + DELAY)?.wrapping_sub(1);
                ram.write(actor + DELAY, bytes_of(&remaining))?;
                if remaining >= 0 {
                    let kind = ram.read::<u32>(actor + 816)?;
                    let distance = ram.read::<f32>(kind + 40)? * 0.5 - 10.;
                    return stage.fall_ceiling(ram, actor, distance, d);
                }
            }
            motion(ram, actor, c != 0)
        }
        _ => unreachable!(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn rising_speed_is_capped_before_timing_conversion_and_falling_is_unbounded() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let actor = 64;
        ram.write(actor + 880, bytes_of(&2f32))?;
        ram.write(actor + 888, bytes_of(&-49f32))?;
        ram.write(actor + 636, bytes_of(&3f32))?;
        motion(&mut ram, actor, true)?;
        assert_eq!(ram.read::<f32>(actor + 888)?, -35.);
        assert_eq!(ram.read::<f32>(actor + 636)?, -39.);
        assert_eq!(ram.read::<u32>(actor + FLAGS)? & 0x40000, 0);
        ram.write(actor + 888, bytes_of(&55f32))?;
        motion(&mut ram, actor, false)?;
        assert_eq!(ram.read::<f32>(actor + 636)?, 18.);
        assert_ne!(ram.read::<u32>(actor + FLAGS)? & 0x40000, 0);
        Ok(())
    }

    #[test]
    fn a_reverse_offset_stops_only_the_pre_action_and_clears_the_model_shift() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let actor = 64;
        ram.write(actor + 776, bytes_of(&[11u32, 12, 13]))?;
        ram.write(actor + FLAGS, bytes_of(&0xc0u32))?;
        ram.write(actor + OFFSET, bytes_of(&[0f32, -5., -3.]))?;
        advance(&mut ram, actor, true, 99)?;
        assert_eq!(ram.read::<f32>(actor + OFFSET + 4)?, -2.);
        advance(&mut ram, actor, true, 99)?;
        assert_eq!(ram.read::<f32>(actor + OFFSET + 4)?, 0.);
        assert_eq!(ram.read::<u32>(actor + FLAGS)?, 0x80);
        assert_eq!(ram.read::<[u32; 3]>(actor + 776)?, [99, 12, 13]);
        Ok(())
    }
}
