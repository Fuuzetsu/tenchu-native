//! Acquisition favors the front arc before testing the side and rear.
//! Once locked, releasing the trigger or crossing the wider limit clears it.
use super::*;

const PHASE: u32 = 932;
const TARGET: u32 = 1156;
const TRIGGER: u32 = 0x8000;

fn held(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    Ok(ram.read::<u32>(actor + 824)? & TRIGGER != 0)
}

fn acquire(ram: &Memory<'_>, actor: u32, targets: &Targets<'_>, alert: u32) -> Result<u32> {
    let mut selected = ram.read::<u32>(actor + TARGET)?;
    if alert == 8 || targets.rivals.iter().any(|&p| p != 0) {
        let facing = ram.read::<f32>(actor + 52)?;
        let mut best = [(LIMIT, 0); 3];
        for &candidate in targets.rivals.iter().chain(targets.roster) {
            let Some(d) = nearby(ram, actor, candidate, LIMIT)? else {
                continue;
            };
            let angle = wrap(bearing(ram, actor + 32, candidate + 32)? - facing).abs();
            let arc = if angle <= FRAC_PI_3 {
                0
            } else if angle <= FRAC_PI_3 * 2. {
                1
            } else {
                2
            };
            if d < best[arc].0 {
                best[arc] = (d, candidate);
            }
        }
        selected = best
            .into_iter()
            .map(|(_, id)| id)
            .find(|&id| id != 0)
            .unwrap_or(0);
    }
    if nearby(ram, actor, targets.opponent, LIMIT)?.is_some() {
        selected = targets.opponent;
    }
    Ok(selected)
}

fn update(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    actor: u32,
    stage: u32,
    alert: u32,
) -> Result<()> {
    match ram.read::<u8>(actor + PHASE)? {
        0 if ram.read::<u32>(actor + 800)? & 0x200 != 0 => ram.write(actor + TARGET, &[0; 4])?,
        0 if held(ram, actor)? => {
            let mut targets = Targets::new(ram, bodies, actor, stage)?;
            if !targets.rivals.iter().any(|&p| p != 0) && (10..=15).contains(&stage) {
                targets.opponent =
                    bodies.roster().0[usize::from(ram.read::<u8>(actor + 915)? == 0)];
            }
            let selected = acquire(ram, actor, &targets, alert)?;
            ram.write(actor + TARGET, bytes_of(&selected))?;
            if selected != 0 {
                ram.write(actor + PHASE, &[1])?;
            }
        }
        1 => {
            let selected = ram.read(actor + TARGET)?;
            if !held(ram, actor)? || nearby(ram, actor, selected, 810000.)?.is_none() {
                ram.write(actor + TARGET, &[0; 4])?;
                ram.write(actor + PHASE, &[0])?;
            }
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn face(
    ram: &mut Memory<'_>,
    actor: u32,
    target: u32,
    mut step: f32,
    pal: bool,
) -> Result<u32> {
    if target == 0 {
        return Ok(0);
    }
    if pal {
        step *= 1.2;
    }
    let diff = wrap(bearing(ram, actor + 32, target + 32)? - ram.read::<f32>(actor + 52)?);
    let result = 1 + u32::from(diff.abs() <= step);
    rotate(ram, actor, diff.clamp(-step, step))?;
    Ok(result)
}

pub(super) fn request(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    service: u32,
    [actor, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::UpdateLock => {
            update(ram, bodies, actor, b, c)?;
            Ok(0)
        }
        op::FaceTarget => face(ram, actor, b, f32::from_bits(c), d != 0),
        op::TurnLock | op::WarpAim => {
            if !player(ram, actor)? || !held(ram, actor)? {
                return Ok(0);
            }
            let target = ram.read::<u32>(actor + TARGET)?;
            let limit = f32::from_bits(b);
            if service == op::TurnLock || target == 0 {
                return face(ram, actor, target, limit, c != 0);
            }
            // Warp alignment always takes the full turn, even outside tolerance.
            let old = ram.read::<f32>(c)?;
            let diff = wrap(bearing(ram, d, target + 32)? - old);
            ram.write(c, bytes_of(&wrap(old + diff)))?;
            Ok(1 + u32::from(diff.abs() <= limit))
        }
        _ => unreachable!(),
    }
}
