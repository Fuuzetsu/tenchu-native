//! A separate action takes over both input callbacks. The queued-command
//! reader checks different bits and has its own priority order.
use crate::{
    Pad,
    host::{Memory, op},
    math::wrap,
};
use bytemuck::bytes_of;
use std::f32::consts::PI;
use tenchu_assets::Result;

const COMMAND: u8 = 2;
const MOVEMENT: u8 = 3;
const BOTH: u8 = 4;
pub(super) const REVERSE: f32 = 2.3561945;

pub(super) fn beyond(ram: &Memory<'_>, actor: u32, angle: f32) -> Result<bool> {
    if ram.read::<i16>(actor + 844)? <= 1 {
        return Ok(false);
    }
    let slot = ram.read::<u32>(actor + 936)?;
    let camera = ram.read::<u32>(slot)?;
    let heading = wrap(ram.read::<f32>(actor + 292)? - ram.read::<f32>(camera + 20)? - PI);
    let delta = wrap(PI - ram.read::<f32>(actor + 928)? - heading);
    Ok(delta.abs() > angle)
}

pub(super) fn directional(ram: &Memory<'_>, actor: u32, japanese: bool) -> Result<bool> {
    beyond(ram, actor, if japanese { REVERSE } else { 0.2617994 })
}

fn queued(input: u32) -> Option<u8> {
    if input & 2 != 0 {
        Some(COMMAND)
    } else if input & 4 != 0 {
        Some(BOTH)
    } else if input & 0xf0000 != 0 {
        Some(MOVEMENT)
    } else {
        None
    }
}

fn choice(service: u32, queued_input: u32, moving: bool, recent: u32) -> Option<u8> {
    let both = u32::from(Pad::A | Pad::B);
    if service == op::ChainQueued {
        queued(queued_input)
    } else if matches!(
        service,
        op::ChainAction | op::ChainButtons | op::ReadQueuedChain | op::ReadChainButtons
    ) && queued_input & 3 != 0
    {
        Some(COMMAND)
    } else if matches!(
        service,
        op::ChainMovement | op::ChainAction | op::ChainButtons
    ) && moving
    {
        Some(MOVEMENT)
    } else if matches!(service, op::ChainButtons | op::ReadChainButtons) && recent & both == both {
        Some(BOTH)
    } else {
        None
    }
}

pub(super) fn accept(ram: &mut Memory<'_>, actor: u32, service: u32, idle: u32) -> Result<bool> {
    let moving =
        ram.read::<i16>(actor + 844)? > 0 && ram.read::<u32>(actor + 824)? & u32::from(Pad::A) != 0;
    let Some(next) = choice(
        service,
        ram.read(actor + 1196)?,
        moving,
        ram.read(actor + 828)?,
    ) else {
        return Ok(false);
    };
    ram.write(actor + 1805, &[next])?;
    ram.write(actor + 1760, bytes_of(&[idle, idle]))?;
    Ok(true)
}

// The selector only runs once per action. BS01 has no default
// callback for attack 58 and leaves the selector installed in that case.
fn select(
    ram: &mut Memory<'_>,
    actor: u32,
    choices: u32,
    japanese: bool,
    stick_first: bool,
) -> Result<bool> {
    let [normal, alternate, fifth, stick] = ram.read::<[u32; 4]>(choices)?;
    let use_stick = || -> Result<bool> {
        Ok(stick != 0
            && ram.read::<u32>(actor + 824)? & u32::from(Pad::RIGHT_TRIGGER) != 0
            && directional(ram, actor, japanese)?)
    };
    let chosen = if stick_first && use_stick()? {
        stick
    } else {
        match super::stealth::attempt::equipment(ram, actor)? {
            17 | 21 => alternate,
            5 if fifth != 0 => fifth,
            _ if !stick_first && use_stick()? => stick,
            _ => normal,
        }
    };
    if chosen == 0 {
        return Ok(false);
    }
    ram.write(actor + 780, bytes_of(&chosen))?;
    Ok(true)
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    service: u32,
    [actor, b, c, d]: [u32; 4],
) -> Result<u32> {
    let accepted = match service {
        op::PlayerChainAction => {
            super::target::player(ram, actor)? && accept(ram, actor, op::ChainAction, b)?
        }
        op::SelectStrike => select(ram, actor, b, c != 0, d != 0)?,
        op::AttackStick => beyond(ram, actor, f32::from_bits(b))?,
        op::DirectionalAttack => directional(ram, actor, b != 0)?,
        op::ReverseAttack => beyond(ram, actor, REVERSE)?,
        _ => accept(ram, actor, service, b)?,
    };
    Ok(u32::from(accepted))
}

#[test]
fn the_same_input_can_win_different_chain_windows() {
    let both = u32::from(Pad::A | Pad::B);
    assert_eq!(choice(op::ChainButtons, 4, true, both), Some(MOVEMENT));
    assert_eq!(choice(op::ChainQueued, 4, true, both), Some(BOTH));
    assert_eq!(choice(op::ChainButtons, 1, true, both), Some(COMMAND));
    assert_eq!(choice(op::ChainQueued, 1, true, both), None);
    assert_eq!(choice(op::ReadQueuedChain, 4, true, both), None);
}
