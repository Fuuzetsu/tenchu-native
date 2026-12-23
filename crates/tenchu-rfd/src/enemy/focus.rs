//! Targeting, nearby attackers and escape decisions share the current
//! heading. The floor probe for a blocked escape uses the new heading.
use super::area;
use crate::{
    Pad,
    actors::target,
    host::{Host, Memory, op},
    math::wrap,
};
use bytemuck::bytes_of;
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{ReadAt, Result};

const TARGET: u32 = 1268;
const DISTANCE: u32 = 1264;
const HEADING: u32 = 292;
const COMBAT: u32 = 1228;
const BLOCKED: u32 = 1330;
const RETREAT_FRAME: u32 = 1372;
const RETREAT_STATE: u32 = 1374;

pub(super) fn glancing(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    let [x, _, z] = ram.read::<[f32; 3]>(actor + 744)?;
    Ok(PI - wrap((-x).atan2(-z) - ram.read::<f32>(actor + HEADING)?).abs() > 0.5)
}

fn forward(mut point: [f32; 3], heading: f32, distance: f32) -> [f32; 3] {
    point[0] -= heading.sin() * distance;
    point[2] -= heading.cos() * distance;
    point
}

pub(super) fn attack_mask(ram: &Memory<'_>, actor: u32) -> Result<u32> {
    let target = ram.read::<u32>(actor + TARGET)?;
    if target == 0 {
        return Ok(0);
    }
    let render = ram.read::<u32>(target + 372)?;
    Ok(if render & 0x400000 != 0 {
        render & 0xf0000
    } else {
        0
    })
}

pub(super) fn restricted(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<bool> {
    let combat = ram.read::<u32>(actor + COMBAT)?;
    if combat & 0x100000 == 0 {
        return Ok(false);
    }
    if combat & 0x80000000 != 0 {
        if ram.read::<f32>(actor + DISTANCE)? <= 300. {
            return Ok(false);
        }
        target::turn_toward(ram, actor, pal)?;
    }
    Ok(true)
}

pub(super) fn rank(
    ram: &mut Memory<'_>,
    mut actor: u32,
    teams: u32,
    independent: bool,
) -> Result<bool> {
    if ram.read::<u8>(actor + 156)? != 0 {
        return Ok(true);
    }
    let target = ram.read::<u32>(actor + TARGET)?;
    if target == 0 {
        return Ok(false);
    }
    let side = ram.read::<u8>(target + 915)?;
    if !crate::arena::is_player(side) {
        return Ok(false);
    }
    if independent {
        return Ok(true);
    }
    let row = if side < 2 {
        teams + u32::from(side) * 12
    } else {
        crate::runtime::arena_attackers(side.into())
    };
    let mut slots = ram.read::<[u32; 3]>(row)?;
    let index = ram.read::<u16>(actor + 1220)?;
    for other in slots {
        if other != 0 && index == ram.read::<u16>(other + 1220)? {
            return Ok(true);
        }
    }
    // Each displacement carries its own distance into the next comparison.
    let mut active = false;
    for entry in &mut slots {
        if *entry == 0 {
            *entry = actor;
            active = true;
            break;
        }
        let mut distance = ram.read::<f32>(*entry + DISTANCE)?;
        if distance < 0. {
            distance = 100000.;
            ram.write(*entry + DISTANCE, bytes_of(&distance))?;
        }
        if distance > ram.read::<f32>(actor + DISTANCE)? {
            std::mem::swap(entry, &mut actor);
            active = true;
        }
    }
    if active {
        ram.write(row, bytes_of(&slots))?
    }
    Ok(active)
}

impl<S: ReadAt> Host<S> {
    pub(super) fn ground_ahead(
        &mut self,
        ram: &Memory<'_>,
        actor: u32,
        distance: f32,
    ) -> Result<[f32; 3]> {
        let mut ahead = forward(ram.read(actor + 32)?, ram.read(actor + HEADING)?, distance);
        let origin = Vec3::from(ahead) - Vec3::Y * 330.;
        ahead[1] = self
            .collision
            .enemy_floor(origin)
            .unwrap_or_else(|| self.terrain.height(origin, false).0);
        Ok(ahead)
    }

    pub(super) fn fall_ahead(
        &mut self,
        ram: &Memory<'_>,
        actor: u32,
        distance: f32,
        map: u32,
        zones: u32,
    ) -> Result<bool> {
        let p = self.ground_ahead(ram, actor, distance)?;
        let layer = area::layer(map, p, ram.read(actor + 1348)?, |m| self.terrain.area(p, m));
        Ok(self
            .terrain
            .in_fall_zone(&self.files.regions, zones, p, layer))
    }
    pub(super) fn retreat(&mut self, ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<u32> {
        target::turn_away(ram, actor, pal)?;
        let mut buttons = Pad::UP;
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
        } else if !glancing(ram, actor)? && ram.read::<u32>(actor + COMBAT)? & 0x1000 == 0 {
            let time = ram.read::<i16>(actor + BLOCKED)?;
            if time > 5 {
                ram.write(actor + BLOCKED, bytes_of(&0i16))?;
                let height = ram.read::<f32>(actor + 36)? - self.ground_ahead(ram, actor, 120.)?[1];
                if (50.0..=340.).contains(&height) {
                    buttons |= Pad::A
                }
                buttons |= if self.rng.next() & 1 != 0 {
                    Pad::RIGHT
                } else {
                    Pad::LEFT
                };
            } else {
                ram.write(actor + BLOCKED, bytes_of(&time.wrapping_add(1)))?;
            }
        }
        Ok(u32::from(buttons))
    }

    pub(super) fn low_health(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        pal: bool,
        mission: u32,
    ) -> Result<u32> {
        if mission & 2 != 0 {
            return Ok(0);
        }
        let state = ram.read::<i8>(actor + RETREAT_STATE)?;
        if state == 0 && ram.read::<f32>(actor + 72)? < ram.read::<f32>(actor + 80)? * 0.3 {
            if self.rng.below(100) < 20 {
                let other = ram.read::<u32>(actor + TARGET)?;
                if other != 0 && ram.read::<f32>(other + 72)? > ram.read::<f32>(other + 80)? * 0.4 {
                    ram.write(actor + RETREAT_FRAME, bytes_of(&0i16))?;
                    ram.write(actor + RETREAT_STATE, &[1])?;
                    let sound = if self.rng.next() & 1 != 0 { 3749 } else { 3763 };
                    return Ok(sound << 16);
                }
            } else {
                ram.write(actor + RETREAT_STATE, bytes_of(&-1i8))?;
            }
        } else if state > 0 {
            let frame = ram.read::<i16>(actor + RETREAT_FRAME)?.wrapping_add(1);
            ram.write(actor + RETREAT_FRAME, bytes_of(&frame))?;
            if frame < if pal { 500 } else { 600 } {
                return self.retreat(ram, actor, pal);
            }
            ram.write(actor + RETREAT_STATE, bytes_of(&-1i8))?;
        }
        Ok(0)
    }

    pub(super) fn focus(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::EnemyContact => Ok(u32::from(target::hit_player_body(ram, a)?)),
            op::EnemyMask => attack_mask(ram, a),
            op::EnemyWait => Ok(u32::from(restricted(ram, a, b != 0)?)),
            op::EnemyTurnAway => {
                target::turn_away(ram, a, b != 0)?;
                Ok(0)
            }
            op::EnemyGlance => Ok(u32::from(glancing(ram, a)?)),
            op::EnemyRank => Ok(u32::from(rank(
                ram,
                a,
                b,
                self.tools.tweaks.independent_attacks,
            )?)),
            op::EnemyHeight => Ok(self.ground_ahead(ram, a, f32::from_bits(b))?[1].to_bits()),
            op::EnemyPit => Ok(u32::from(self.fall_ahead(
                ram,
                a,
                f32::from_bits(b),
                c,
                d,
            )?)),
            op::EnemyRetreat if c != 0 => self.low_health(ram, a, b != 0, d),
            op::EnemyRetreat => self.retreat(ram, a, b != 0),
            _ => unreachable!(),
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn displaced_attacker_goes_behind_an_equal_distance_and_stays_on_its_side() -> Result<()> {
    let mut ram = Memory(&mut [0; 8192]);
    let teams = 32;
    let player = 64u32;
    ram.write(player + 915, &[1])?;
    let [first, second, third, arriving] = [1152u32, 2688, 4224, 5760];
    for (i, id) in [first, second, third, arriving].into_iter().enumerate() {
        ram.write(id + 1220, bytes_of(&(i as u16)))?;
        ram.write(id + DISTANCE, bytes_of(&[75f32, 75., -1., 50.][i]))?;
        ram.write(id + TARGET, bytes_of(&player))?;
    }
    ram.write(teams, bytes_of(&[first, 0, 0, first, second, third]))?;
    assert!(rank(&mut ram, arriving, teams, false)?);
    assert_eq!(
        ram.read::<[u32; 6]>(teams)?,
        [first, 0, 0, arriving, second, first]
    );
    assert_eq!(ram.read::<f32>(third + DISTANCE)?, 100000.);
    assert!(!rank(&mut ram, third, teams, false)?);
    assert!(rank(&mut ram, third, teams, true)?);
    assert_eq!(ram.read::<[u32; 3]>(teams + 12)?, [arriving, second, first]);
    ram.write(player + 915, &[2])?;
    assert!(!rank(&mut ram, third, teams, true)?);
    ram.write(player + 915, &[1])?;
    ram.write(third + 1220, bytes_of(&1u16))?;
    assert!(rank(&mut ram, third, teams, false)?);
    assert_eq!(ram.read::<[u32; 3]>(teams + 12)?, [arriving, second, first]);
    Ok(())
}
