//! Ranged aim, melee and recovery use the same collision roster but
//! differ in angular tests, the handling of ties and versus priority.
mod lock;
mod melee;
use super::{actions, stealth::attempt::equipment};
use crate::{
    bodies::Contacts,
    host::{Memory, op},
    math::wrap,
};
use bytemuck::bytes_of;
pub(super) use melee::Assist;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};
use tenchu_assets::Result;

const HEADING: u32 = 292;
const POST: u32 = 784;
const LIMIT: f32 = 360000.;

fn angle(x: f32, z: f32) -> f32 {
    if z < 0. {
        (x / z).atan()
    } else if z > 0. {
        (x / z).atan() + PI
    } else if x < 0. {
        FRAC_PI_2
    } else {
        -FRAC_PI_2
    }
}

pub(crate) fn relative(x: f32, z: f32, heading: f32) -> f32 {
    wrap(angle(x, z) - heading)
}

pub(super) fn heading(x: f32, z: f32) -> f32 {
    wrap(angle(x, z) + 0.)
}

pub(crate) fn delta(ram: &Memory<'_>, from: u32, to: u32) -> Result<[f32; 2]> {
    let [x, _, z] = ram.read::<[f32; 3]>(from)?;
    let [tx, _, tz] = ram.read::<[f32; 3]>(to)?;
    Ok([tx - x, tz - z])
}

pub(super) fn bearing(ram: &Memory<'_>, from: u32, to: u32) -> Result<f32> {
    let [x, z] = delta(ram, from, to)?;
    Ok(heading(x, z))
}

pub(crate) fn character(ram: &Memory<'_>, actor: u32) -> Result<u8> {
    ram.read(ram.read::<u32>(actor + 816)?)
}

pub(crate) fn player(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    Ok(crate::arena::is_player(ram.read::<u8>(actor + 915)?))
}

fn nearby(ram: &Memory<'_>, actor: u32, target: u32, limit: f32) -> Result<Option<f32>> {
    if target == 0
        || !matches!(ram.read::<i16>(target + 132)?, 1..=9 | 1000..=9999)
        || character(ram, target)? == 10
        || ram.read::<f32>(target + 72)? < 1.
        || ram.read::<u32>(target + 1228)? & 0x4000 != 0
        || (ram.read::<f32>(target + 36)? - ram.read::<f32>(actor + 36)?).abs() > 300.
    {
        return Ok(None);
    }
    let [x, z] = delta(ram, actor + 32, target + 32)?;
    let d = x * x + z * z;
    Ok(if d > limit { None } else { Some(d) })
}

pub(super) struct Targets<'a> {
    roster: &'a [u32],
    opponent: u32,
    rivals: [u32; crate::arena::SLOTS],
}

impl<'a> Targets<'a> {
    pub(super) fn new(
        ram: &Memory<'_>,
        bodies: &'a Contacts,
        actor: u32,
        stage: u32,
    ) -> Result<Self> {
        let (players, roster) = bodies.roster();
        let expanded = players[3..].iter().any(|&p| p != 0);
        let opponent = if (10..=15).contains(&stage) && !expanded {
            players[usize::from(ram.read::<u8>(actor + 915)? != 1)]
        } else {
            0
        };
        let rivals = if expanded && (10..=15).contains(&stage) {
            players.map(|p| if p == actor { 0 } else { p })
        } else {
            [0; crate::arena::SLOTS]
        };
        Ok(Self {
            roster,
            opponent,
            rivals,
        })
    }

    pub(super) fn wall(&self, ram: &Memory<'_>, actor: u32, normal: f32) -> Result<u32> {
        for target in std::iter::once(self.opponent)
            .chain(self.rivals)
            .chain(self.roster.iter().copied())
        {
            if nearby(ram, actor, target, LIMIT)?.is_some()
                && wrap(bearing(ram, actor + 32, target + 32)? - normal).abs() > 1.9198623
            {
                return Ok(target);
            }
        }
        Ok(0)
    }

    fn recovery(&self, ram: &Memory<'_>, actor: u32) -> Result<u32> {
        if nearby(ram, actor, self.opponent, LIMIT)?.is_some_and(|d| d < LIMIT) {
            return Ok(self.opponent);
        }
        let mut found = 0;
        let mut best = LIMIT;
        for &target in self.rivals.iter().chain(self.roster) {
            if let Some(distance) = nearby(ram, actor, target, LIMIT)? {
                // A farther eligible body clears the match but keeps the best distance.
                found = if distance < best {
                    best = distance;
                    target
                } else {
                    0
                };
            }
        }
        Ok(found)
    }
}

pub(super) fn start_aim(
    ram: &mut Memory<'_>,
    actor: u32,
    heading: f32,
    [left, right]: [u32; 2],
) -> Result<bool> {
    let goal = wrap(heading - ram.read::<f32>(actor + HEADING)?);
    let negative = goal < 0.;
    let step = if negative { -0.34906587 } else { 0.34906587 };
    ram.write(actor + 860, bytes_of(&[goal, step, 0.]))?;
    ram.write(actor + POST, bytes_of(&if negative { left } else { right }))?;
    Ok(!negative)
}

fn turn_aim(ram: &mut Memory<'_>, actor: u32, positive: bool, idle: u32) -> Result<()> {
    let [goal, step, turned] = ram.read::<[f32; 3]>(actor + 860)?;
    let turned = turned + step;
    let step = if (positive && goal <= turned) || (!positive && goal >= turned) {
        ram.write(actor + POST, bytes_of(&idle))?;
        goal - turned + step
    } else {
        step
    };
    rotate(ram, actor, step)?;
    ram.write(actor + 864, bytes_of(&[step * 0.8, turned]))
}

pub(super) fn rotate(ram: &mut Memory<'_>, actor: u32, amount: f32) -> Result<()> {
    let next = wrap(ram.read::<f32>(actor + HEADING)? + amount);
    ram.write(actor + HEADING, bytes_of(&next))
}

pub(crate) fn turn_toward(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<()> {
    turn_to_face(ram, actor, pal, 0.).map(|_| ())
}

pub(crate) fn turn_to_face(
    ram: &mut Memory<'_>,
    actor: u32,
    pal: bool,
    limit: f32,
) -> Result<bool> {
    let difference = track(ram, actor, if pal { 0.1 * 1.2 } else { 0.1 }, false)?;
    Ok(difference.is_some_and(|angle| angle.abs() < limit))
}

pub(crate) fn hit_player_body(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    if ram.read::<u32>(actor + 800)? & 0x100 == 0 {
        return Ok(false);
    }
    let body = ram.read::<u32>(actor + 140)?;
    Ok(body != 0 && (1..=4).contains(&ram.read::<i16>(body + 132)?))
}

pub(crate) fn turn_at_speed(ram: &mut Memory<'_>, actor: u32, speed: f32, pal: bool) -> Result<()> {
    turn_at_rate(ram, actor, if pal { speed * 6. / 5. } else { speed })
}

pub(crate) fn turn_away(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<()> {
    track(ram, actor, if pal { 0.1 * 1.2 } else { 0.1 }, true).map(|_| ())
}

pub(super) fn turn_at_rate(ram: &mut Memory<'_>, actor: u32, rate: f32) -> Result<()> {
    track(ram, actor, rate, false).map(|_| ())
}

fn track(ram: &mut Memory<'_>, actor: u32, rate: f32, away: bool) -> Result<Option<f32>> {
    let target = ram.read::<u32>(actor + 1268)?;
    if target == 0 {
        return Ok(None);
    }
    let [x, z] = if away {
        delta(ram, actor + 32, target + 32)?
    } else {
        delta(ram, target + 32, actor + 32)?
    };
    let yaw = ram.read::<f32>(actor + HEADING)?;
    let mut difference = wrap(x.atan2(z)) - yaw;
    if difference > PI {
        difference -= 2. * PI;
    } else if difference < -PI {
        difference += 2. * PI;
    }
    ram.write(actor + HEADING, bytes_of(&(difference * rate + yaw)))?;
    Ok(Some(difference))
}

pub(super) fn face_recovery(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    actor: u32,
    stage: u32,
    pal: bool,
) -> Result<()> {
    let target = Targets::new(ram, bodies, actor, stage)?.recovery(ram, actor)?;
    if target != 0 {
        lock::face(ram, actor, target, 0.10471976, pal)?;
    }
    Ok(())
}

pub(crate) fn approach(
    ram: &mut Memory<'_>,
    actor: u32,
    target: u32,
    limit: f32,
    pal: bool,
) -> Result<()> {
    if target == 0 {
        return Ok(());
    }
    let [x, z] = delta(ram, target + 32, actor + 32)?;
    let diff = wrap(x.atan2(z)) - ram.read::<f32>(actor + HEADING)?;
    // Check the unwrapped difference first, including at the seam.
    if diff.abs() < limit {
        rotate(ram, actor, wrap(diff) * if pal { 0.1 * 1.2 } else { 0.1 })?;
    }
    Ok(())
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [actor, b, c, d] = args;
    match service {
        op::OffsetHeading => return Ok(heading(f32::from_bits(actor), f32::from_bits(b)).to_bits()),
        op::StartAim => {
            let goal = ram.read(actor + 860)?;
            return Ok(start_aim(ram, actor, goal, [b, c])?.into());
        }
        op::StepAim => turn_aim(ram, actor, b != 0, c)?,
        op::AimEnemy => approach(ram, actor, b, f32::from_bits(c), d != 0)?,
        op::GetUpTarget => return Targets::new(ram, bodies, actor, b)?.recovery(ram, actor),
        op::AirAttack => {
            // Only the three heroes supply paired takedown clips. Apply the
            // Versus gate to a borrowed player moveset before selecting a victim.
            if ((d != 0 || player(ram, actor)?) && character(ram, actor)? > 2)
                || (b != 22 && c == 0)
            {
                return Ok(0);
            }
            return Ok(u32::from(!matches!(equipment(ram, actor)?, 17 | 21)));
        }
        op::UpdateLock..=op::WarpAim => return lock::request(ram, bodies, service, args),
        _ => return melee::request(ram, bodies, service, args),
    }
    Ok(0)
}

pub(super) fn idle(ram: &mut Memory<'_>, actor: u32, callback: u32) -> Result<()> {
    ram.write(actor + 776, bytes_of(&callback))?;
    ram.write(actor + POST, bytes_of(&callback))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn body(ram: &mut Memory<'_>, id: u32, z: f32) -> Result<()> {
        ram.write(id + 40, bytes_of(&z))?;
        ram.write(id + 64, bytes_of(&30f32))?;
        ram.write(id + 72, bytes_of(&1f32))?;
        ram.write(id + 132, bytes_of(&1000i16))?;
        ram.write(id + 800, bytes_of(&0x400u32))
    }

    #[test]
    fn unrestricted_enemy_turn_crosses_pi_without_wrapping() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let actor = 64;
        let target = 1600u32;
        ram.write(actor + 1268, bytes_of(&target))?;
        ram.write(target + 32, bytes_of(&[1f32, 0., 1.]))?;
        ram.write(actor + HEADING, bytes_of(&3.12f32))?;
        approach(&mut ram, actor, target, 3.0543263, false)?;
        assert_eq!(ram.read::<f32>(actor + HEADING)?, 3.12);
        turn_toward(&mut ram, actor, false)?;
        assert!(ram.read::<f32>(actor + HEADING)? > PI);
        Ok(())
    }

    #[test]
    fn later_targets_can_clear_recovery_without_resetting_the_range() -> Result<()> {
        let mut ram = Memory(&mut [0; 8192]);
        let (a, b, c) = (2048, 4096, 6144);
        body(&mut ram, a, 120.)?;
        body(&mut ram, b, 300.)?;
        body(&mut ram, c, 150.)?;
        let mut targets = Targets {
            rivals: [0; crate::arena::SLOTS],
            roster: &[a, b, c],
            opponent: 0,
        };
        assert_eq!(targets.recovery(&ram, 64)?, 0);
        body(&mut ram, c, 95.)?;
        assert_eq!(targets.recovery(&ram, 64)?, c);
        targets.opponent = b;
        assert_eq!(targets.recovery(&ram, 64)?, b);
        Ok(())
    }

    #[test]
    fn wall_kick_accepts_the_boundary_that_get_up_excludes() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        body(&mut ram, 2048, 600.)?;
        ram.write(2048 + 36, bytes_of(&-300f32))?;
        let targets = Targets {
            rivals: [0; crate::arena::SLOTS],
            roster: &[2048],
            opponent: 0,
        };
        assert_eq!(targets.wall(&ram, 64, 0.)?, 2048);
        assert_eq!(targets.recovery(&ram, 64)?, 0);
        ram.write(2048 + 36, bytes_of(&-301f32))?;
        assert_eq!(targets.wall(&ram, 64, 0.)?, 0);
        Ok(())
    }

    #[test]
    fn prone_attack_stops_at_a_nearby_body_behind_the_player() -> Result<()> {
        let mut ram = Memory(&mut [0; 6144]);
        body(&mut ram, 2048, 50.)?;
        body(&mut ram, 4096, -50.)?;
        assert!(!melee::prone(&ram, 64, &[2048, 4096], false)?);
        assert!(melee::prone(&ram, 64, &[4096, 2048], false)?);
        body(&mut ram, 2048, 66.)?;
        assert!(melee::prone(&ram, 64, &[2048, 4096], false)?);
        Ok(())
    }
}
