//! Standing grabs stop at the first eligible opponent. Dragging scans
//! the whole fallen list and keeps both the winner and last candidate.
use super::{actions, actor_damage_category, guard, health, strikes, target};
use crate::{
    host::{Host, Memory, op},
    math,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::FRAC_PI_3;
use tenchu_assets::Result;

const POSITION: u32 = 32;
const RADIUS: u32 = 64;
const HEALTH: u32 = 72;
const CATEGORY: u32 = 132;
const MODEL: u32 = 160;
const YAW: u32 = 292;
const RENDER: u32 = 372;
const MODEL_ID: u32 = 376;
const PHASE: u32 = 762;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const ACTION: u32 = 808;
const PLAYER: u32 = 915;
const SUBJECT: u32 = 1160;
const TARGET: u32 = 1164;
const COMBAT: u32 = 1228;
const PARTNER: u32 = 1760;
const OUTSIDE: u32 = 0x4000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    health: health::Queue,
    players: u32,
    bodies: u32,
    player: u32,
    count: i32,
    fallen: u32,
    distances: u32,
    standby: u32,
    index: u32,
    phase: i32,
    alert: i32,
    split: u32,
}

fn ungrabbable(id: u16) -> bool {
    matches!(
        id,
        13 | 14 | 18 | 19 | 27 | 41 | 43 | 47..=50 | 55 | 56 | 58 | 66
    )
}

fn player(ram: &Memory<'_>, actor: u32) -> Result<bool> {
    Ok(crate::arena::is_player(ram.read::<u8>(actor + PLAYER)?))
}

fn cannot_grab(ram: &Memory<'_>, body: u32, phase: i32) -> Result<bool> {
    Ok(ram.read::<f32>(body + HEALTH)? < 1.
        || (phase == 4 && player(ram, body)?)
        || ram.read::<u32>(body + STATE)? & 0x24689ac4 != 0
        || ram.read::<u32>(body + FLAGS)? & 0x13000 != 0
        || ram.read::<i16>(body + 1410)? > 0
        || ram.read::<u32>(body + COMBAT)? & OUTSIDE != 0)
}

fn reveal(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if ram.read::<u16>(actor + MODEL_ID)? != 15 {
        strikes::visibility(ram, actor + MODEL, true, false)?;
    }
    Ok(())
}

fn pair(ram: &mut Memory<'_>, holder: u32, held: u32, last: u32, drag: bool) -> Result<()> {
    let action = if drag { 100 } else { 76 };
    actions::behavior(ram, holder, 6)?;
    actions::set(ram, holder, action)?;
    ram.write(holder + PARTNER, bytes_of(&held))?;
    strikes::flags(ram, holder + COMBAT, 0, 64)?;
    ram.write(holder + STATE, bytes_of(&0x4000000u32))?;
    strikes::flags(ram, holder + FLAGS, 0x440, 0)?;
    strikes::end(ram, holder)?;
    if !drag {
        reveal(ram, holder)?;
    }
    let callback = actions::handler(ram, holder, 20, action + 1)?;
    ram.write(held + 780, bytes_of(&callback))?;
    if drag {
        let previous = ram.read::<u32>(held + ACTION)?;
        ram.write(held + 812, bytes_of(&previous))?;
    }
    ram.write(held + ACTION, bytes_of(&(action + 1)))?;
    ram.write(held + PHASE, &[0; 4])?;
    let animations = ram.read::<u32>(holder + 1172)?;
    ram.write(held + 820, bytes_of(&animations))?;
    ram.write(held + PARTNER, bytes_of(&holder))?;
    ram.write(held + TARGET, bytes_of(&[holder, holder]))?;
    if !drag {
        ram.write(held + STATE, bytes_of(&0x4000000u32))?;
        strikes::flags(ram, held + COMBAT, 0, 64)?;
        strikes::flags(ram, held + FLAGS, 64, 0x2400)?;
        reveal(ram, held)?;
    }
    actions::behavior(ram, held, 6)?;
    // In a drag the second camera write uses the final candidate, even
    // if a later filter rejected it and a different body is being dragged.
    for actor in [holder, if drag { last } else { held }] {
        ram.write(actor + SUBJECT, bytes_of(&[held, holder]))?;
    }
    if !drag && player(ram, held)? {
        ram.write(held + 1244, &[0; 2])?;
    }
    Ok(())
}

impl Scene {
    fn standing<S>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        actor: u32,
        list: u32,
        count: i32,
    ) -> Result<bool> {
        let kind = ram.read::<u32>(actor + 816)?;
        let reach = ram.read::<f32>(actor + RADIUS)? + ram.read::<f32>(kind + 96)?;
        let mode = if matches!(ram.read::<u8>(kind + 1)?, 5 | 6) {
            5
        } else {
            1
        };
        let [x, y, z] = ram.read::<[f32; 3]>(actor + POSITION)?;
        let yaw = ram.read::<f32>(actor + YAW)?;
        for i in 0..count {
            let body = ram.read::<u32>(list + 4 * i as u32)?;
            if body == 0
                || (host.tools.arena.is_some() && body == actor)
                || !actor_damage_category(ram.read(body + CATEGORY)?)
            {
                continue;
            }
            let id = ram.read::<u16>(body + MODEL_ID)?;
            if ungrabbable(id) {
                continue;
            }
            let reversible =
                !matches!(id, 21 | 69 | 70 | 78 | 79) && guard::reversible(ram, actor)?;
            if cannot_grab(ram, body, self.phase)? {
                continue;
            }
            let [bx, by, bz] = ram.read::<[f32; 3]>(body + POSITION)?;
            if (y - by).abs() > 20. {
                continue;
            }
            let (dx, dz) = (bx - x, bz - z);
            let limit = reach + ram.read::<f32>(body + RADIUS)?;
            if dx * dx + dz * dz > limit * limit {
                continue;
            }
            let angle = math::wrap(ram.read::<f32>(body + YAW)? - yaw);
            if !(angle <= -2. * FRAC_PI_3 || angle >= 2. * FRAC_PI_3)
                || !(-FRAC_PI_3..=FRAC_PI_3).contains(&target::relative(dx, dz, yaw))
                || host
                    .collision
                    .actor_sight(ram, actor, body, mode, self.index)?
            {
                continue;
            }
            let reverse = if player(ram, actor)? {
                // An ordinary enemy consumes the draw even if it can't reverse the grab.
                (if host.tools.arena.is_some() {
                    !player(ram, body)?
                } else {
                    !ram.read::<[u32; 2]>(self.players)?.contains(&body)
                }) && host.rng.below(100) >= 70
                    && reversible
            } else {
                let current = ram.read::<f32>(actor + HEALTH)?;
                ram.write(actor + 84, bytes_of(&current))?;
                let effect = ram.read::<u8>(actor + 1366)? & 3 != 0;
                self.health
                    .display(ram, actor, body, true, u32::from(effect))?;
                false
            };
            let (holder, held) = if reverse {
                (body, actor)
            } else {
                (actor, body)
            };
            pair(ram, holder, held, body, false)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn drag<S>(&self, host: &mut Host<S>, ram: &mut Memory<'_>, actor: u32) -> Result<bool> {
        if !actions::available(ram, actor, 100, self.standby)? {
            return Ok(false);
        }
        let count = host.fallen.nearby(
            ram,
            [
                self.fallen,
                self.distances,
                actor + POSITION,
                3600f32.to_bits(),
            ],
        )? as i32;
        let center = Vec3::from_array(ram.read(actor + POSITION)?);
        let mut last = 0;
        let mut held = 0;
        for i in 0..count {
            let offset = 4 * i as u32;
            let body = ram.read::<u32>(self.fallen + offset)?;
            if body == 0
                || (host.tools.arena.is_some() && body == actor)
                || !actor_damage_category(ram.read(body + CATEGORY)?)
            {
                continue;
            }
            last = body;
            if ungrabbable(ram.read(body + MODEL_ID)?)
                || ram.read::<u32>(body + COMBAT)? & OUTSIDE != 0
                || ram.read::<u32>(body + STATE)? & 0x8000 == 0
                || ram.read::<i16>(body + 764)? != 100
                || ram.read::<u32>(body + RENDER)? & 0x800 != 0
                || (center.y - ram.read::<f32>(body + POSITION + 4)?).abs() > 20.
            {
                continue;
            }
            let (_, normal, hit, _) = host.collision.effect_ground(&host.terrain, center);
            if let Some(hit) = hit {
                ram.write(self.index, bytes_of(&hit))?;
            }
            if normal.y < 0.99
                || host
                    .collision
                    .actor_sight(ram, actor, body, 1, self.index)?
            {
                continue;
            }
            if ram.read::<f32>(self.distances + offset)? < 10000. {
                held = body;
            }
        }
        if held != 0 {
            pair(ram, actor, held, last, true)?;
        }
        Ok(held != 0)
    }
}

pub(crate) fn attempt<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, mode, force, address]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(address)?;
    match mode {
        0 if !actions::available(ram, actor, 76, scene.standby)? => return Ok(0),
        1 if force == 0 => {
            if ram.read::<i16>(actor + 844)? < 2
                || math::wrap(ram.read::<f32>(actor + 836)? - ram.read::<f32>(actor + YAW)?).abs()
                    > 0.34906587
            {
                return Ok(0);
            }
        }
        2 => return Ok(u32::from(scene.drag(host, ram, actor)?)),
        _ => {}
    }
    let index = ram.read::<u8>(actor + PLAYER)?;
    let split = scene.split != 0;
    if !crate::arena::is_player(index) {
        return Ok(u32::from(scene.standing(
            host,
            ram,
            actor,
            scene.player,
            if split { 2 } else { 1 },
        )?));
    }
    if (mode == 0 || scene.alert == 8)
        && scene.standing(host, ram, actor, scene.bodies, scene.count)?
    {
        return Ok(1);
    }
    if host.tools.arena.is_some() {
        return Ok(u32::from(scene.standing(
            host,
            ram,
            actor,
            scene.player,
            crate::arena::SLOTS as i32,
        )?));
    }
    let other = scene.player + if index == 0 { 4 } else { 0 };
    Ok(u32::from(
        split && scene.standing(host, ram, actor, other, 1)?,
    ))
}

pub(crate) fn released(ram: &mut Memory<'_>, op: u32, actor: u32, partner: u32) -> Result<u32> {
    let action = ram.read::<u32>(partner + ACTION)?;
    if op == op::GrabTargetReleased {
        return Ok(u32::from(action != 77));
    }
    if action == 76 {
        return Ok(0);
    }
    release_pose(ram, actor)?;
    Ok(1)
}

pub(super) fn release_pose(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    ram.write(actor + 1812, bytes_of(&[27i32, 28, 41, 42]))?;
    ram.write(actor + 1788, &[0; 12])
}

pub(crate) fn select_armed_hold(
    ram: &mut Memory<'_>,
    actor: u32,
    special: u32,
    standard: u32,
) -> Result<()> {
    let holder = ram.read::<u32>(actor + TARGET)?;
    let blade = ram.read::<u32>(holder + 876)?;
    let action = if matches!(ram.read::<u16>(blade + 164)?, 17 | 21) {
        standard
    } else {
        special
    };
    ram.write(actor + 780, bytes_of(&action))
}
