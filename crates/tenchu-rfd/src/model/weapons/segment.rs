//! A hit covers the box enclosing both endpoints on two successive
//! ticks. Paired weapons can alternate which hand publishes that box.
use super::OWNER;
use crate::{host::Memory, model};
use bytemuck::bytes_of;
use tenchu_assets::Result;

type Point = [f32; 4];
type Segment = [Point; 2];

const PARENT: u32 = 580;
const MODE: u32 = 586;
const SECONDARY: u32 = 592;
const SWEEP: u32 = 596;
const TRAIL: u32 = 664;
const RESET: u32 = 0x1000000;

fn joints(mask: u32) -> Option<(u32, u32, f32)> {
    Some(match mask {
        2 => (15, 4, 1.5),
        10 => (19, 6, 1.5),
        3 => (13, 14, 1.8),
        11 => (17, 18, 1.8),
        4 => (23, 24, 1.2),
        12 => (28, 29, 1.2),
        5 => (9, 11, 1.5),
        6 => (20, 11, 1.),
        _ => return None,
    })
}

fn endpoints(
    ram: &Memory<'_>,
    item: u32,
    owner: u32,
    parent: u32,
    mask: u32,
    twin: bool,
) -> Result<Segment> {
    if mask == 7 {
        let center: Point = ram.read(owner + 32)?;
        let [radius, height] = ram.read::<[f32; 2]>(owner + 64)?;
        let mut a = center;
        let mut b = center;
        a[0] -= radius;
        a[1] += height;
        a[2] -= radius;
        b[0] += radius;
        b[2] += radius;
        return Ok([a, b]);
    }
    if !twin && let Some((a, b, reach)) = joints(mask) {
        let start = model::joint_point(ram, parent, a)?;
        let mut end = model::joint_point(ram, parent, b)?;
        for i in 0..3 {
            end[i] = (end[i] - start[i]) * reach + start[i];
        }
        end[3] = start[3];
        return Ok([start, end]);
    }
    let index = ram.read::<i16>(item + 166)?;
    ram.read((item + TRAIL).wrapping_add_signed(i32::from(index) * 32))
}

// Equal components take the second operand, including signed zero.
fn ordered([a, b]: Segment) -> Segment {
    [
        std::array::from_fn(|i| if b[i] > a[i] { a[i] } else { b[i] }),
        std::array::from_fn(|i| if a[i] > b[i] { a[i] } else { b[i] }),
    ]
}

fn swept(current: Segment, previous: Segment) -> Segment {
    let [lo, hi] = ordered(current);
    let [old_lo, old_hi] = ordered(previous);
    [ordered([lo, old_lo])[0], ordered([hi, old_hi])[1]]
}

fn publish(twin: bool, paired: bool, mask: u32, mode: u16, odd: bool) -> bool {
    let primary = matches!(mode, 4 | 5);
    if twin {
        match mask {
            1 => primary,
            9 => matches!(mode, 6 | 7),
            10 => primary == odd,
            _ => true,
        }
    } else {
        !paired || primary == odd
    }
}

pub(super) fn update(ram: &mut Memory<'_>, item: u32, frame: u32, twin: bool) -> Result<()> {
    let owner = ram.read::<u32>(item + OWNER)?;
    let parent = ram.read::<u32>(item + PARENT)?;
    let id = ram.read::<u16>(item + 164)?;
    let odd = frame & 1 != 0;
    let mut flags = ram.read::<u32>(parent + 212)?;
    let mut mask = (flags >> 16) & 15;
    if !twin {
        if mask == 8 {
            mask = if odd { 2 } else { 10 };
            flags |= RESET;
        }
        if matches!(id, 0 | 3) && matches!(mask, 1 | 9) {
            mask = 7;
        }
    }
    ram.write(owner + 137, &[if !twin && mask == 6 { 2 } else { 1 }])?;
    let current = endpoints(ram, item, owner, parent, mask, twin)?;
    ram.write(item + SWEEP, bytes_of(&current))?;
    let paired = if twin {
        matches!(id, 34 | 35)
    } else {
        matches!(id, 2 | 6 | 7 | 19 | 20 | 28)
    };
    if flags & RESET != 0 {
        if !paired || ram.read::<u32>(item + SECONDARY)? != 0 {
            flags &= !RESET;
        }
        ram.write(parent + 212, bytes_of(&flags))?;
        ram.write(item + SWEEP + 32, bytes_of(&current))?;
    }
    if publish(twin, paired, mask, ram.read(item + MODE)?, odd) {
        let previous = ram.read(item + SWEEP + 32)?;
        ram.write(owner + 96, bytes_of(&swept(current, previous)))?;
    }
    if ram.read::<f32>(owner + 76)? <= 0. {
        ram.write(owner + 76, bytes_of(&5f32))?;
        ram.write(owner + 148, &[0; 4])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previous_end_can_cross_the_current_origin() {
        let [min, max] = swept(
            [[-5., 8., 2., 0.], [3., -2., 3., 0.]],
            [[4., 3., -7., 0.], [-12., 6., 2., -0.]],
        );
        assert_eq!(min, [-12., -2., -7., -0.]);
        assert_eq!(max, [4., 8., 3., -0.]);
        assert!(min[3].is_sign_negative() && max[3].is_sign_negative());
    }
}
