//! Actor action and behavior transitions, attachment and animation-driven drops.
use super::strikes::{anchors, flags};
use crate::{
    host::{Memory, op},
    math, model,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const PHASE: u32 = 762;
const RELEASE: u32 = 766;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const SPEED: u32 = 888;
const ACTION_CODE: u32 = 1360;
const DETACHED: u32 = 0x4000;
const LANDED: u32 = 0x20000;
const IN_AIR: u32 = 0x200;
const ENDED: u32 = 8;

pub(super) fn highlight(ram: &mut Memory<'_>, attachment: u32, active: bool) -> Result<()> {
    let value = u32::from(active);
    ram.write(attachment + 224, bytes_of(&value))?;
    let second = ram.read::<u32>(attachment + 0x250)?;
    if second != 0 {
        ram.write(second + 224, bytes_of(&value))?;
    }
    Ok(())
}

pub(super) fn handler(ram: &Memory<'_>, actor: u32, table: u32, index: u32) -> Result<u32> {
    let kind = ram.read::<u32>(actor + 816)?;
    let list = ram.read::<u32>(kind + table)?;
    ram.read(list.wrapping_add(index.wrapping_mul(4)))
}

pub(crate) fn available(ram: &Memory<'_>, actor: u32, index: u32, standby: u32) -> Result<bool> {
    Ok(handler(ram, actor, 20, index)? != standby)
}

pub(crate) fn resume_low(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    set(ram, actor, 8)?;
    ram.write(actor + 768, bytes_of(&9i32))?;
    ram.write(actor + STATE, bytes_of(&0x20000000u32))?;
    ram.write(actor + PHASE, bytes_of(&13i16))
}

pub(crate) fn set(ram: &mut Memory<'_>, actor: u32, index: u32) -> Result<()> {
    let action = handler(ram, actor, 20, index)?;
    let previous = ram.read::<u32>(actor + 808)?;
    ram.write(actor + 780, bytes_of(&action))?;
    ram.write(actor + 808, bytes_of(&[index, previous]))?;
    ram.write(actor + PHASE, &[0; 4])
}

pub(crate) fn behavior(ram: &mut Memory<'_>, actor: u32, index: u32) -> Result<()> {
    let callback = handler(ram, actor, 24, index)?;
    if ram.read::<u32>(actor + 788)? != callback {
        let previous = ram.read::<u8>(actor + 1367)?;
        ram.write(actor + 788, bytes_of(&callback))?;
        ram.write(actor + 1367, &[index as u8, previous])?;
        ram.write(actor + 1276, &[0; 4])?;
    }
    Ok(())
}

pub(super) fn try_revival(ram: &mut Memory<'_>, actor: u32) -> Result<bool> {
    if !crate::arena::is_player(ram.read::<u8>(actor + 915)?)
        || ram.read::<u32>(actor + 1228)? & 0x10000000 != 0
        || !crate::items::take_item(ram, actor + 1840, 22)?
    {
        return Ok(false);
    }
    set(ram, actor, 78)?;
    Ok(true)
}

fn item_slot(code: i32) -> Option<u32> {
    const SLOTS: [Option<u32>; 60] = include!(concat!(env!("OUT_DIR"), "/item_actions.rs"));
    let id = code.checked_sub(crate::items::BASE)?;
    SLOTS.get(id as usize).copied().flatten()
}

fn dispatch_item(ram: &mut Memory<'_>, actor: u32, handlers: u32) -> Result<()> {
    let code = i32::from(ram.read::<u16>(actor + ACTION_CODE)?);
    let slot = item_slot(code).ok_or_else(|| format!("Invalid RFD item action {code}"))?;
    let callback: u32 = ram.read(handlers + 4 * slot)?;
    ram.write(actor + 780, bytes_of(&callback))
}

pub(crate) fn start_item(ram: &mut Memory<'_>, actor: u32, code: i32) -> Result<u32> {
    const BLEND: u32 = 1810;
    const MOTION_CODE: u32 = 1834;
    ram.write(actor + ACTION_CODE, bytes_of(&(code as u16)))?;
    let action = match code {
        // Revival has a callback but is started by the defeat sequence.
        10022 => return Ok(0),
        _ if item_slot(code).is_some() => 90,
        10032..=10040 | 10047 => 84,
        10044 => return Ok(44),
        _ => return Ok(0),
    };
    let state = ram.read::<u32>(actor + STATE)?;
    let blend = if state & 10 == 2 {
        ram.write(actor + STATE, bytes_of(&(state & !2)))?;
        10i16
    } else {
        0
    };
    ram.write(actor + BLEND, bytes_of(&blend))?;
    ram.write(actor + MOTION_CODE, bytes_of(&(code as i16)))?;
    behavior(ram, actor, 6)?;
    set(ram, actor, action)?;
    Ok(action)
}

pub(crate) fn attach(ram: &mut Memory<'_>, actor: u32, attached: bool) -> Result<u32> {
    let old = ram.read::<u32>(actor + FLAGS)?;
    if (old & DETACHED == 0) == attached {
        return Ok(0);
    }
    ram.write(actor + 136, &[if attached { 2 } else { 0 }, 0])?;
    ram.write(actor + FLAGS, bytes_of(&(old ^ DETACHED)))?;
    Ok(if crate::arena::is_player(ram.read::<u8>(actor + 915)?) {
        1
    } else {
        2
    })
}

pub(crate) fn anchor(ram: &mut Memory<'_>, actor: u32, projection: u32) -> Result<()> {
    if ram.read::<i16>(actor + 132)? != 5100 {
        return anchors(ram, actor);
    }
    let model = actor + 160;
    let b: [f32; 4] = ram.read(model + 112)?;
    let rotation = math::multiply(math::IDENTITY, math::rotation_y(ram.read(model + 132)?));
    ram.write(projection, bytes_of(&rotation))?;
    let mut a = math::transform(&rotation, ram.read(actor + 728)?);
    for i in 0..4 {
        a[i] += b[i];
    }
    ram.write(actor + 648, bytes_of(&[a, b]))?;
    flags(ram, actor + FLAGS, 0, 0x10)
}

pub(super) fn release(ram: &mut Memory<'_>, actor: u32, horizontal: bool) -> Result<()> {
    let model = actor + 160;
    let mut position: [f32; 4] = ram.read(model + 112)?;
    if ram.read::<i16>(actor + 132)? == 5100 {
        let [a, b]: [[f32; 4]; 2] = ram.read(actor + 648)?;
        let joint = model::joint_point(ram, model, 1)?;
        for i in [0, 2] {
            position[i] = b[i] + (joint[i] - a[i]);
        }
    } else {
        let stage: [f32; 4] = ram.read(actor + 600)?;
        position[0] = stage[0];
        position[2] = stage[2];
        if !horizontal {
            position[1] = stage[1];
        }
    }
    ram.write(model + 112, bytes_of(&position))?;
    flags(ram, model + 80, 0, 16)?;
    flags(ram, actor + FLAGS, 0x10, 0)
}

pub(super) fn start(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    flags(ram, actor + FLAGS, LANDED, 0x404a0)?;
    flags(ram, actor + 160 + 80, 0, 1)?;
    ram.write(actor + RELEASE, &[0; 2])
}

pub(super) fn finish(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if ram.read::<u32>(actor + FLAGS)? & 0x400 != 0 {
        flags(ram, actor + FLAGS, 0x60400, 0)?;
        flags(ram, actor + STATE, IN_AIR, 0)?;
    }
    Ok(())
}

pub(super) fn step(
    ram: &mut Memory<'_>,
    actor: u32,
    kind: u32,
    speed: f32,
    gravity: f32,
    pal: bool,
) -> Result<u32> {
    if ram.read::<i16>(actor + RELEASE)? == 0 {
        ram.write(actor + SPEED, bytes_of(&speed))?;
        if kind != op::ActorDrop {
            ram.write(actor + 880, bytes_of(&gravity))?;
        }
        ram.write(actor + RELEASE, bytes_of(&1i16))?;
    }
    let status = ram.read::<u32>(actor + FLAGS)?;
    let ended = status & ENDED != 0;
    if ram.read::<u32>(actor + STATE)? & IN_AIR != 0 {
        if status & LANDED != 0 {
            let floor = ram.read::<f32>(actor + 684)?;
            let delta = floor - ram.read::<f32>(actor + 604)?;
            let y = ram.read::<f32>(actor + 160 + 116)? + delta;
            ram.write(actor + 160 + 116, bytes_of(&y))?;
            ram.write(actor + 604, bytes_of(&floor))?;
            flags(ram, actor + FLAGS, LANDED, 0)?;
            flags(ram, actor + STATE, IN_AIR, 0)?;
            ram.write(actor + SPEED, bytes_of(&speed))?;
        } else {
            let mut velocity = ram.read::<f32>(actor + SPEED)?;
            let limit = if pal { -35. } else { -45. };
            if velocity < limit {
                velocity = limit;
            }
            let movement = ram.read::<f32>(actor + 636)? + velocity;
            velocity += if pal { gravity * 6. / 5. } else { gravity };
            ram.write(actor + 636, bytes_of(&movement))?;
            ram.write(actor + SPEED, bytes_of(&velocity))?;
            return Ok(match kind {
                op::AirAnimation if ended => 1,
                op::JumpDrop if ended => 2,
                _ => 0,
            });
        }
    }
    Ok(u32::from(ended))
}

pub(super) fn rest_blend(ram: &Memory<'_>, actor: u32, blend: Option<u8>) -> Result<[u32; 3]> {
    let [normal, alternate] = if let Some(index) = blend {
        let table = ram.read::<u32>(actor + 1176)?;
        ram.read::<[u16; 2]>(table + 4 * u32::from(index))?
    } else {
        [0; 2]
    };
    rest(ram, actor, normal.into(), alternate.into())
}

pub(crate) fn rest(ram: &Memory<'_>, actor: u32, rate: u32, alt: u32) -> Result<[u32; 3]> {
    Ok(if ram.read::<u32>(actor + 1228)? & 0x8000 != 0 {
        [0, alt, 0]
    } else {
        [12, rate, 3]
    })
}

pub(super) fn request(
    ram: &mut Memory<'_>,
    service: u32,
    [actor, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::SetAction => set(ram, actor, b)?,
        op::BindItemAction => dispatch_item(ram, actor, b)?,
        op::SetBehavior => behavior(ram, actor, b)?,
        op::ClearHighlight => highlight(ram, actor, false)?,
        op::ActorAttached => return attach(ram, actor, b != 0),
        op::RestAction => {
            let next = rest(ram, actor, b, c)?;
            ram.write(d, bytes_of(&next))?;
        }
        op::SetAnchors => anchor(ram, actor, b)?,
        op::ReleaseAnchors => release(ram, actor, b != 0)?,
        op::StartDrop => start(ram, actor)?,
        op::FinishDrop => finish(ram, actor)?,
        op::ActorDrop | op::JumpDrop | op::AirAnimation => {
            return step(
                ram,
                actor,
                service,
                f32::from_bits(b),
                f32::from_bits(c),
                d != 0,
            );
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    const ACTOR: u32 = 24;
    #[test]
    fn midair_end_advances_jump_and_air_but_waits_on_normal_fall() -> Result<()> {
        for (mode, outcome) in [(op::ActorDrop, 0), (op::JumpDrop, 2), (op::AirAnimation, 1)] {
            let mut ram = Memory(&mut [0; 2048]);
            ram.write(ACTOR + FLAGS, bytes_of(&ENDED))?;
            ram.write(ACTOR + STATE, bytes_of(&IN_AIR))?;
            ram.write(ACTOR + 880, bytes_of(&7.5f32))?;
            start(&mut ram, ACTOR)?;
            assert_eq!(step(&mut ram, ACTOR, mode, -51., 0.25, true)?, outcome);
            assert_eq!(ram.read::<f32>(ACTOR + 636)?, -35.);
            assert_eq!(ram.read::<f32>(ACTOR + SPEED)?, -34.7);
            assert_eq!(
                ram.read::<f32>(ACTOR + 880)?,
                if mode == op::ActorDrop { 7.5 } else { 0.25 }
            );
            flags(&mut ram, ACTOR + FLAGS, 0, LANDED)?;
            ram.write(ACTOR + 604, bytes_of(&20f32))?;
            ram.write(ACTOR + 684, bytes_of(&24f32))?;
            ram.write(ACTOR + 276, bytes_of(&(-2f32)))?;
            assert_eq!(step(&mut ram, ACTOR, mode, 5., 0.25, true)?, 1);
            assert_eq!(ram.read::<f32>(ACTOR + 276)?, 2.);
            assert_eq!(ram.read::<f32>(ACTOR + 604)?, 24.);
            assert_eq!(ram.read::<f32>(ACTOR + SPEED)?, 5.);
            assert_eq!(ram.read::<u32>(ACTOR + STATE)? & IN_AIR, 0);
        }
        Ok(())
    }

    #[test]
    fn repeated_detach_keeps_the_edited_shape_and_does_not_unregister_twice() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        ram.write(ACTOR + 915, &[255])?;
        assert_eq!(attach(&mut ram, ACTOR, false)?, 2);
        ram.write(ACTOR + 137, &[4])?;
        assert_eq!(attach(&mut ram, ACTOR, false)?, 0);
        assert_eq!(ram.read::<u8>(ACTOR + 137)?, 4);
        assert_eq!(attach(&mut ram, ACTOR, true)?, 2);
        assert_eq!(ram.read::<[u8; 2]>(ACTOR + 136)?, [2, 0]);
        assert_eq!(attach(&mut ram, ACTOR, true)?, 0);
        Ok(())
    }
}
