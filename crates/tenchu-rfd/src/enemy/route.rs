//! Patrol programs share writable command lists. Resolve immediate
//! switches and jumps before handing the current command to playback.
mod dialogue;
mod investigate;
mod patrol;
mod playback;
use super::target::{Command, nearest_point};
use crate::{
    Pad,
    actors::flags,
    host::{Host, Memory},
    math::wrap,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use tenchu_assets::Result;

const PHASE: u32 = 1276;
const TIMER: u32 = 1280;
const COMBAT: u32 = 1228;
const ALERT: u32 = 1224;
const VISIBLE: u32 = 0x80000000;
const SEARCH_POINT: u32 = 0x100;
const MODEL: u32 = 160;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    map: u32,
    volumes: u32,
    items: u32,
    frame: u32,
    trace: u32,
    stage: u32,
    pal: u32,
    bank: [u32; 2],
    sound: u32,
    layer: u32,
    zones: u32,
    mission: u32,
    player: u32,
    tick: u32,
}

impl<S: tenchu_assets::ReadAt> Host<S> {
    fn idle_profile(
        &self,
        ram: &Memory<'_>,
        actor: u32,
        scene: Scene,
        scripted: bool,
    ) -> Result<Option<u32>> {
        use tenchu_core::ai::profiles::Idle;
        if scene.mission & 9 != 0
            || !self.tools.tweaks.behavior.enabled
            || ram.read::<u16>(actor + ALERT)? != 0
            || ram.read::<u32>(actor + COMBAT)? & 0x30000 != 0
        {
            return Ok(None);
        }
        let Some(role) = self
            .tools
            .guards
            .role(ram, actor, self.tools.tweaks.behavior)?
        else {
            return Ok(None);
        };
        if scripted
            && (!matches!(ram.read::<u16>(actor + ID)?, 0 | 1 | 3..=5 | 8 | 11)
                || ram.read::<u16>(actor + PHASE)? > 1)
        {
            return Ok(None);
        }
        match role.idle {
            Idle::Original => Ok(None),
            Idle::Patrol if scripted => Ok(None),
            Idle::TracePlayer if scene.player != 0 => {
                let interval = if scene.pal == 0 { 120 } else { 100 };
                if scene.tick.wrapping_add(u32::from(role.slot) * 13) % interval >= interval / 3 {
                    return Ok(Some(0));
                }
                let [x, z] = crate::actors::target::delta(ram, scene.player + 32, actor + 32)?;
                Ok(Some(steer(wrap(
                    x.atan2(z) - ram.read::<f32>(actor + HEADING)?,
                ))))
            }
            _ => Ok(Some(0)),
        }
    }
}

fn phase(ram: &mut Memory<'_>, actor: u32, value: u16) -> Result<()> {
    ram.write(actor + PHASE, bytes_of(&value))
}

const SCRIPTS: u32 = 1236;
const INDEX: u32 = 1240;
const TIME: u32 = 1242;
const ID: u32 = 1244;
const SCRIPT: u32 = 1246;
const FLAGS: u32 = 1248;
const ROUTE_HEADING: u32 = 1252;
const COUNTER: u32 = 1320;
const STARTED: u32 = 0x80000000;
const HEADING: u32 = 292;
const ENEMY: u32 = 1232;
const STEP: u32 = 1288;
const POINT: u32 = 696;

pub(super) fn turn_input(mut delta: f32) -> u32 {
    if delta > PI {
        delta -= TAU
    } else if delta < -PI {
        delta += TAU
    }
    if delta < 0. {
        Pad::LEFT.into()
    } else if delta > 0. {
        Pad::RIGHT.into()
    } else {
        0
    }
}

pub(crate) fn steer(delta: f32) -> u32 {
    if delta.abs() > 0.08726647 {
        if turn_input(delta) & 8 != 0 { 8 } else { 4 }
    } else {
        0
    }
}

fn script(ram: &Memory<'_>, actor: u32) -> Result<u32> {
    let scripts = ram.read::<u32>(actor + SCRIPTS)?;
    let index = ram.read::<u16>(actor + SCRIPT)?;
    ram.read(scripts + u32::from(index) * 4)
}

fn current(ram: &Memory<'_>, actor: u32) -> Result<u32> {
    let index = ram.read::<u16>(actor + INDEX)?;
    Ok(script(ram, actor)? + u32::from(index) * size_of::<Command>() as u32)
}

pub(super) fn nearest(ram: &Memory<'_>, actor: u32) -> Result<u16> {
    let commands = (script(ram, actor)?..u32::MAX)
        .step_by(size_of::<Command>())
        .map(|address| ram.read(address));
    Ok(nearest_point(ram.read(actor + 32)?, commands)? as u16)
}

fn next(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let i = ram.read::<u16>(actor + INDEX)?;
    ram.write(actor + INDEX, bytes_of(&i.wrapping_add(1)))
}

fn branch(ram: &mut Memory<'_>, actor: u32, command: Command) -> Result<()> {
    ram.write(actor + SCRIPT, bytes_of(&command.angle))?;
    ram.write(actor + INDEX, bytes_of(&command.option))
}

fn turn(ram: &mut Memory<'_>, actor: u32, command: Command, id: u16) -> Result<()> {
    let yaw = ram.read::<f32>(actor + HEADING)?;
    let (heading, right) = if id == 8 {
        let angle = wrap(f32::from(command.angle) * 0.017453292);
        let right = if command.option == 0 {
            turn_input(angle - yaw) & 8 != 0
        } else {
            command.option & 1 == 0
        };
        (angle, right)
    } else if id == 3 {
        (wrap(yaw + FRAC_PI_2), true)
    } else {
        (wrap(yaw - FRAC_PI_2), false)
    };
    ram.write(actor + ROUTE_HEADING, bytes_of(&heading))?;
    flags(ram, actor + FLAGS, 1, u32::from(right))
}

fn choose(action: u16, roll: i32) -> u16 {
    match action {
        9 if roll < 40 => 3,
        9 if roll < 80 => 4,
        9 if roll < 95 => 6,
        9 => 7,
        10 if roll < 50 => 3,
        10 => 4,
        _ => action,
    }
}

impl<S> Host<S> {
    pub(super) fn start_command(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        signal: u32,
    ) -> Result<()> {
        if ram.read::<u32>(actor + ENEMY)? & 0x400 != 0 {
            let index = nearest(ram, actor)?;
            ram.write(actor + INDEX, bytes_of(&index))?;
            flags(ram, actor + ENEMY, 0x400, 0)?;
        }
        let mut clear_time = false;
        let mut redirected = false;
        let mut seen = std::collections::BTreeSet::new();
        loop {
            let address = current(ram, actor)?;
            let command: Command = ram.read(address)?;
            // Every command consumes a roll, including unconditional jumps.
            let id = choose(command.action, self.rng.below(100));
            ram.write(actor + ID, bytes_of(&id))?;
            if matches!(id, 16 | 18 | 38 | 39) {
                if !seen.insert(address) {
                    return Err("Circular RFD patrol jump".into());
                }
                redirected = true;
                match id {
                    16 => {
                        let bit = 1u32.wrapping_shl(u32::from(command.angle));
                        ram.write(signal, bytes_of(&bit))?;
                        next(ram, actor)?;
                        clear_time = true;
                    }
                    18 => {
                        branch(ram, actor, command)?;
                        flags(ram, actor + ENEMY, 0x200, 0)?;
                    }
                    38 => ram.write(actor + INDEX, bytes_of(&command.angle))?,
                    _ => {
                        let y = ram.read::<f32>(actor + 36)?;
                        let threshold = f32::from(command.frames) * 10.;
                        let skip = if command.angle == 0 {
                            y > threshold
                        } else {
                            y < threshold
                        };
                        if skip {
                            ram.write(actor + INDEX, bytes_of(&command.option))?;
                        } else {
                            next(ram, actor)?;
                        }
                    }
                }
                continue;
            }
            let time = match id {
                0 => None,
                1 | 2 | 6 | 7 | 17 => Some(command.frames),
                3 | 4 | 8 => {
                    turn(ram, actor, command, id)?;
                    Some(command.frames)
                }
                5 | 11 => {
                    if id == 5 {
                        ram.write(actor + STEP, bytes_of(&0i32))?;
                    }
                    ram.write(actor + POINT, bytes_of(&(f32::from(command.x) * 10.)))?;
                    ram.write(actor + POINT + 8, bytes_of(&(f32::from(command.z) * 10.)))?;
                    Some(command.frames)
                }
                12 | 13 | 15 | 19..=22 => Some(0),
                14 => {
                    let ticks = self.rng.below(120) as i16;
                    ram.write(actor + COUNTER, bytes_of(&0i16))?;
                    ram.write(actor + 762, bytes_of(&0i16))?;
                    Some(ticks)
                }
                23 => {
                    ram.write(actor + COUNTER, bytes_of(&0i16))?;
                    Some(command.frames)
                }
                _ if redirected => None,
                _ => return Ok(()),
            };
            // Signal commands clear the duration as the recursive call returns.
            if let Some(time) = if clear_time { Some(0) } else { time } {
                ram.write(actor + TIME, bytes_of(&time))?;
            }
            return flags(ram, actor + FLAGS, 0, STARTED);
        }
    }
}
