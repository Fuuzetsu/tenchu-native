//! Attack turns use model facing. The first hit candidate stays selected
//! until it becomes invalid, including when another contact is closer.
mod assist;
use super::*;
pub(in crate::actors) use assist::Assist;

const TARGET: u32 = 1744;
const TURN: u32 = TARGET + 4;

fn valid_category(ram: &Memory<'_>, target: u32, allow_enemy: bool) -> Result<bool> {
    let kind = ram.read::<i16>(target + 132)?;
    Ok((1..=4).contains(&kind) || allow_enemy && (1000..10000).contains(&kind))
}

fn hit_angle(ram: &Memory<'_>, actor: u32, x: f32, z: f32) -> Result<f32> {
    Ok(relative(x, z, ram.read(actor + HEADING)?))
}

fn contact_turn(ram: &Memory<'_>, actor: u32, target: u32) -> Result<Option<f32>> {
    if target == 0 || ram.read::<f32>(target + 72)? < 1. {
        return Ok(None);
    }
    let [x, z] = delta(ram, actor + 32, target + 32)?;
    let turn = hit_angle(ram, actor, x, z)?;
    Ok((-PI..=PI).contains(&turn).then_some(turn))
}

fn contact(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if ram.read::<u32>(actor + 800)? & 0x100 == 0 || ram.read::<u32>(actor + 796)? & 0x200 == 0 {
        return Ok(());
    }
    let other = ram.read::<u32>(actor + 140)?;
    if other == 0
        || !valid_category(ram, other, player(ram, actor)?)?
        || character(ram, other)? == 10
    {
        return Ok(());
    }
    let current = ram.read::<u32>(actor + TARGET)?;
    if let Some(turn) = contact_turn(ram, actor, current)? {
        ram.write(actor + TURN, bytes_of(&turn))
    } else if let Some(turn) = contact_turn(ram, actor, other)? {
        ram.write(actor + TARGET, bytes_of(&[other, turn.to_bits()]))
    } else {
        ram.write(actor + TARGET, &[0; 4])
    }
}

fn scan(ram: &mut Memory<'_>, actor: u32, roster: &[u32]) -> Result<u32> {
    ram.write(actor + TARGET, &[0; 4])?;
    let reach = ram.read::<f32>(actor + 64)? + 240.;
    let mut found = 0;
    let mut best = 0.;
    for &target in roster {
        if target == 0 || !valid_category(ram, target, true)? {
            continue;
        }
        if character(ram, target)? == 10 {
            return Ok(0);
        }
        if (ram.read::<f32>(actor + 36)? - ram.read::<f32>(target + 36)?).abs() >= 200.
            || ram.read::<u32>(target + 800)? & 0x8480 != 0
        {
            continue;
        }
        let [x, z] = delta(ram, actor + 32, target + 32)?;
        let dist = x * x + z * z;
        let range = reach + ram.read::<f32>(target + 64)?;
        if dist > range * range || found != 0 && dist >= best {
            continue;
        }
        let turn = hit_angle(ram, actor, x, z)?;
        if (-FRAC_PI_3..=FRAC_PI_3).contains(&turn) {
            found = target;
            best = dist;
            ram.write(actor + TARGET, bytes_of(&[target, turn.to_bits()]))?;
        }
    }
    Ok(found)
}

pub(super) fn prone(ram: &Memory<'_>, actor: u32, roster: &[u32], players: bool) -> Result<bool> {
    let reach = ram.read::<f32>(actor + 64)? + 35.;
    for &target in roster {
        if target == 0
            || !((players && matches!(ram.read::<i16>(target + 132)?, 1..=4))
                || (1000..10000).contains(&ram.read::<i16>(target + 132)?))
            || ram.read::<u32>(target + 800)? & 0x400 == 0
            || ram.read::<f32>(target + 72)? < 1.
            || ram.read::<u32>(target + 1228)? & 0x4000 != 0
        {
            continue;
        }
        let y = ram.read::<f32>(target + 36)? - ram.read::<f32>(actor + 36)?;
        #[allow(
            clippy::manual_range_contains,
            reason = "Unordered heights pass both original rejection tests"
        )]
        if y < -90. || y > 50. {
            continue;
        }
        let [x, z] = delta(ram, actor + 32, target + 32)?;
        let range = reach + ram.read::<f32>(target + 64)?;
        if x * x + z * z > range * range {
            continue;
        }
        return Ok((-FRAC_PI_3..=FRAC_PI_3).contains(&hit_angle(ram, actor, x, z)?));
    }
    Ok(false)
}

fn turn_rate(pal: bool) -> f32 {
    if pal { 0.25132743 } else { 0.20943952 }
}

fn step(ram: &mut Memory<'_>, actor: u32, positive: bool, pal: bool, idle: u32) -> Result<()> {
    if ram.read::<u32>(actor + 800)? & 0x100 != 0 {
        let rate = turn_rate(pal);
        let step = if positive { rate } else { -rate };
        let left = ram.read::<f32>(actor + TURN)? - step;
        ram.write(actor + TURN, bytes_of(&left))?;
        if !(positive && left <= 0. || !positive && left >= 0.) {
            return rotate(ram, actor, step);
        }
    }
    ram.write(actor + POST, bytes_of(&idle))
}

pub(super) fn request(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    service: u32,
    [actor, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::AttackContact => contact(ram, actor)?,
        op::AttackTarget => {
            if c != 0 && !player(ram, actor)? {
                return Ok(0);
            }
            let (players, roster) = bodies.roster();
            let mut found = scan(ram, actor, roster)?;
            if found == 0 && (10..=15).contains(&b) {
                if players[3..].iter().any(|&p| p != 0) {
                    found = scan(ram, actor, &players.map(|p| if p == actor { 0 } else { p }))?;
                } else {
                    let other = players[usize::from(ram.read::<u8>(actor + 915)? == 0)];
                    found = scan(ram, actor, &[other])?;
                }
            }
            if c != 0 && found != 0 {
                let callback = if ram.read::<f32>(actor + TURN)? < 0. {
                    c
                } else {
                    d
                };
                ram.write(actor + POST, bytes_of(&callback))?;
            }
            return Ok(found);
        }
        op::ProneAttack => {
            let (players, roster) = bodies.roster();
            let ahead = prone(ram, actor, roster, false)?
                || players[3..].iter().any(|&p| p != 0)
                    && prone(
                        ram,
                        actor,
                        &players.map(|p| if p == actor { 0 } else { p }),
                        true,
                    )?;
            if ahead && b != 0 {
                actions::set(ram, actor, 61)?;
            }
            return Ok(u32::from(ahead));
        }
        op::TurnAttack => step(ram, actor, b != 0, c != 0, d)?,
        op::StickTurn => {
            let diff = wrap(ram.read::<f32>(actor + 836)? - ram.read::<f32>(actor + HEADING)?);
            if diff.abs() <= 3. * std::f32::consts::FRAC_PI_4 {
                let limit = f32::from_bits(b);
                rotate(ram, actor, diff.clamp(-limit, limit))?;
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}
