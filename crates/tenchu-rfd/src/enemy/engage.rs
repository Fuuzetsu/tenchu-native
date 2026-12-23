//! Patrol interruptions and the tests before dispatching a combat script.
use super::{focus, target::acquired};
use crate::{
    Pad,
    actors::{flags, target},
    host::{Host, Memory, op},
    items::manager,
    lighting,
    math::wrap,
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

const COMBAT: u32 = 1228;
const TARGET: u32 = 1268;
const DISTANCE: u32 = 1264;
const PHASE: u32 = 1276;
const TIMER: u32 = 1280;
const VISIBLE: u32 = 0x80000000;
const ROUTE: u32 = 696;
const TRY_ITEM: u32 = 2;

pub(super) fn behavior(
    ram: &mut Memory<'_>,
    actor: u32,
    mut id: u16,
    training: bool,
) -> Result<()> {
    if training {
        let kind = ram.read::<u32>(actor + 816)?;
        id = if ram.read::<u8>(kind)? == 55 { 32 } else { 33 };
    }
    ram.write(actor + 1222, bytes_of(&id))
}

fn jump(ram: &mut Memory<'_>, actor: u32, training: bool) -> Result<u32> {
    if ram.read::<u32>(actor + COMBAT)? & 0x10000 != 0 {
        return Ok(0);
    }
    match ram.read::<u16>(actor + PHASE)? {
        0 => {
            let target = ram.read::<u32>(actor + TARGET)?;
            let [x, z] = target::delta(ram, target + 32, actor + 32)?;
            ram.write(actor + 292, bytes_of(&wrap(x.atan2(z))))?;
            let button = u32::from(Pad::A);
            ram.write(actor + 1292, bytes_of(&button))?;
            ram.write(actor + 824, bytes_of(&button))?;
            ram.write(actor + PHASE, bytes_of(&1u16))?;
            return Ok(button);
        }
        1 => {
            let kind = ram.read::<u32>(actor + 816)?;
            let next = match ram.read::<u8>(kind)? {
                57 => Some(34),
                58 => Some(35),
                61 => Some(37),
                _ => None,
            };
            if let Some(next) = next {
                behavior(ram, actor, next, training)?;
            }
            ram.write(actor + PHASE, bytes_of(&0u16))?;
        }
        _ => {}
    }
    Ok(0)
}

fn ranged_item(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<bool> {
    // An empty eligible slot still prevents using any later slot.
    for i in 0..7 {
        let slot = actor + 1864 + 4 * i;
        let item = ram.read::<i16>(slot)?;
        match item {
            3 if f64::from(ram.read::<f32>(actor + 72)?)
                <= f64::from(ram.read::<f32>(actor + 80)?) * 0.3 => {}
            5 | 6 => {}
            _ => continue,
        }
        if ram.read::<f32>(actor + DISTANCE)? >= 500.
            && ram.read::<u8>(slot + 2)? != 0
            && target::turn_to_face(ram, actor, pal, 0.08726647)?
        {
            ram.write(actor + 934, bytes_of(&(10000 + item)))?;
            return Ok(true);
        }
        break;
    }
    Ok(false)
}

pub(super) fn hold(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<u32> {
    let mode = (ram.read::<u32>(actor + 1232)? >> 2) & 3;
    let stay = match mode {
        0 => true,
        1 => false,
        _ => {
            let target = ram.read::<u32>(actor + TARGET)?;
            let [x, z] = target::delta(ram, target + 32, actor + 712)?;
            x * x + z * z > ram.read::<f32>(actor + 1256)?
        }
    };
    if !stay {
        return Ok(0);
    }
    target::turn_toward(ram, actor, pal)?;
    Ok(1 | if ranged_item(ram, actor, pal)? {
        TRY_ITEM
    } else {
        0
    })
}

fn search(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    ram.write(actor + PHASE, bytes_of(&0u16))?;
    ram.write(actor + 1224, bytes_of(&2u16))?;
    ram.write(actor + TIMER, bytes_of(&0i32))
}

fn engage(
    ram: &mut Memory<'_>,
    actor: u32,
    pal: bool,
    teams: u32,
    independent: bool,
) -> Result<u32> {
    if teams != 0 {
        if !focus::rank(ram, actor, teams, independent)? {
            search(ram, actor)?;
            return Ok(0);
        }
        let special = ram.read::<u8>(actor + 156)? != 0;
        if !focus::restricted(ram, actor, pal)? {
            let target = ram.read::<u32>(actor + TARGET)?;
            if target != 0 {
                if matches!(ram.read::<u32>(target + 808)?, 38 | 40 | 42 | 44 | 46)
                    || ram.read::<u32>(target + 800)? & 0x8080 != 0
                {
                    return Ok(0);
                }
                if special {
                    let range = if ram.read::<u16>(actor + 376)? == 71 {
                        900.
                    } else {
                        800.
                    };
                    if crate::arena::is_player(ram.read::<u8>(target + 915)?)
                        || ram.read::<f32>(actor + DISTANCE)? >= range
                    {
                        return Ok(0);
                    }
                }
            }
            return Ok(1);
        }
        if ram.read::<u32>(actor + COMBAT)? & VISIBLE == 0 {
            search(ram, actor)?;
        }
        if !special && ranged_item(ram, actor, pal)? {
            return Ok(TRY_ITEM);
        }
    }
    if ram.read::<i32>(actor + TIMER)? > 60 {
        ram.write(actor + TIMER, bytes_of(&0i32))?;
    }
    Ok(0)
}

impl<S: ReadAt> Host<S> {
    pub(super) fn acquired(&self, ram: &Memory<'_>, actor: u32) -> Result<bool> {
        let target = ram.read::<u32>(actor + TARGET)?;
        let kind = ram.read::<u32>(actor + 816)?;
        Ok(target != 0
            && acquired(
                ram.read(target + 800)?,
                ram.read(actor + DISTANCE)?,
                self.tools.sight_range(
                    ram.read(kind + 80)?,
                    u32::from(ram.read::<u8>(target + 915)?),
                ),
                ram.read(actor + COMBAT)?,
            ))
    }

    pub(super) fn enemy_light(
        &self,
        ram: &mut Memory<'_>,
        actor: u32,
        stage: u32,
        active: u32,
    ) -> Result<bool> {
        let Some(volumes) = self
            .files
            .lights
            .get(stage as usize)
            .and_then(|s| s.volumes.as_deref())
        else {
            return Ok(false);
        };
        let p = ram.read(actor + 32)?;
        let seen = lighting::active(p, volumes, active);
        if seen {
            flags(ram, actor + COMBAT, 0, 4)?;
            ram.write(actor + PHASE, bytes_of(&0u16))?;
        }
        flags(
            ram,
            actor + COMBAT,
            0x200,
            if self.lights.inside(p) { 0x200 } else { 0 },
        )?;
        Ok(seen)
    }

    pub(super) fn interrupt(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        context: u32,
    ) -> Result<bool> {
        let [stage, active, items, frame, trace] = ram.read::<[u32; 5]>(context)?;
        if self.acquired(ram, actor)? {
            flags(ram, actor + COMBAT, 0, 32)?;
            ram.write(actor + PHASE, bytes_of(&0u16))?;
            return Ok(true);
        }
        if self.enemy_light(ram, actor, stage, active)? {
            return Ok(true);
        }
        if manager::effect_active(ram, items)?
            && !matches!(ram.read::<u16>(actor+376)?,41|47..=50|55..=58)
        {
            flags(ram, actor + COMBAT, 0, 16)?;
            ram.write(actor + PHASE, bytes_of(&0u16))?;
            return Ok(true);
        }
        self.patrol_notice(ram, actor, frame, trace)?;
        Ok(false)
    }

    pub(super) fn patrol_notice(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        frame: u32,
        trace: u32,
    ) -> Result<()> {
        let tick = frame.wrapping_add(u32::from(ram.read::<u16>(actor + 1220)?));
        let found = match tick & 63 {
            32 if self.notice_item(ram, actor, actor + ROUTE, trace)? != 0 => 0x800000,
            0 if self.notice_fallen(ram, actor, actor + ROUTE, trace)? != 0 => 0x400000,
            _ => return Ok(()),
        };
        flags(ram, actor + COMBAT, 0, found)?;
        ram.write(actor + PHASE, bytes_of(&0u16))
    }

    pub(super) fn engage_service(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [actor, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::EnemySwitch => {
                let [types, stage, layout] = ram.read::<[u32; 3]>(d)?;
                if b != u32::MAX {
                    let kind = ram.read::<u32>(types + b * 4)?;
                    ram.write(actor + 816, bytes_of(&kind))?;
                }
                if c != u32::MAX {
                    behavior(ram, actor, c as u16, stage == 30 && layout == 0)?;
                }
                Ok(0)
            }
            op::EnemyJumpCombat => jump(ram, actor, b == 30 && c == 0),
            op::EnemyFace => Ok(u32::from(target::turn_to_face(
                ram,
                actor,
                b != 0,
                f32::from_bits(c),
            )?)),
            op::EnemyInterrupt => Ok(u32::from(self.interrupt(ram, actor, b)?)),
            op::EnemyRangedItem => Ok(if ranged_item(ram, actor, b != 0)? {
                TRY_ITEM
            } else {
                0
            }),
            op::EnemyHold => hold(ram, actor, b != 0),
            op::EnemyEngage => engage(ram, actor, b != 0, c, self.tools.tweaks.independent_attacks),
            _ => unreachable!(),
        }
    }
}
