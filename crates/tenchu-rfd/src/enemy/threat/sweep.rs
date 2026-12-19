//! Local searches and searches toward a remembered point share the turn
//! and pause phases. Save which path to resume before changing direction.
use super::track::{approach, increment};
use super::*;
use crate::{actors::set_action, items::manager, model::motion};
use tenchu_assets::ReadAt;

const OBSTACLE: u32 = 1284;
const STEP: u32 = 1288;
const INPUT: u32 = 1292;
const BLOCKED: u32 = 1330;
const RESUME: u32 = 1278;
const UP: u32 = Pad::UP as u32;
const DOWN: u32 = Pad::DOWN as u32;
const LEFT: u32 = Pad::LEFT as u32;
const RIGHT: u32 = Pad::RIGHT as u32;
const JUMP: u32 = Pad::A as u32;
const SPRINT: u32 = 0x1000;
const THUMB: u32 = Pad::LEFT_THUMB as u32;

fn end(ram: &mut Memory<'_>, actor: u32, scene: Scene, voice: i32) -> Result<u32> {
    scene.say(ram, voice)?;
    ram.write(actor + 1224, bytes_of(&0u16))?;
    ram.write(actor + PHASE, bytes_of(&0u16))?;
    ram.write(actor + TIMER, bytes_of(&0i32))?;
    flags(ram, actor + 1248, 0x80000000, 0)?;
    flags(ram, actor + COMBAT, 0x80000 | POINT, 0)?;
    Ok(THUMB)
}

fn pause(ram: &mut Memory<'_>, actor: u32, resume: u16, duration: i32, turn: bool) -> Result<()> {
    if turn {
        ram.write(actor + INPUT, bytes_of(&RIGHT))?;
    }
    ram.write(actor + OBSTACLE, bytes_of(&duration))?;
    ram.write(
        actor + PHASE,
        bytes_of(&[if turn { 151u16 } else { 150 }, resume]),
    )
}

fn horizontal(ram: &Memory<'_>, from: u32, to: u32) -> Result<f32> {
    let [x, z] = target::delta(ram, from, to)?;
    Ok(x * x + z * z)
}

fn walk_to_noise(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<Option<u32>> {
    let mode = ram.read::<u32>(actor + 1232)? >> 2 & 3;
    if mode == 0
        || mode > 1 && horizontal(ram, actor + 32, actor + 712)? > ram.read::<f32>(actor + 1256)?
    {
        target::turn_toward(ram, actor, pal)?;
        return Ok(None);
    }
    let mut buttons = UP;
    if ram.read::<i32>(actor + STEP)? == 0 {
        if horizontal(ram, actor + 696, actor + 32)? < 1600. {
            ram.write(actor + STEP, bytes_of(&1i32))?;
        } else {
            buttons = approach(ram, actor, actor + 696)?;
        }
    } else {
        target::turn_toward(ram, actor, pal)?;
    }
    let target = ram.read::<u32>(actor + 1268)?;
    if target != 0 && horizontal(ram, target + 32, actor + 32)? <= 10000. {
        ram.write(actor + PHASE, bytes_of(&1u16))?;
        return Ok(None);
    }
    Ok(Some(buttons))
}

fn decrement(ram: &mut Memory<'_>, at: u32) -> Result<i32> {
    let previous = ram.read::<i32>(at)?;
    ram.write(at, bytes_of(&previous.wrapping_sub(1)))?;
    Ok(previous)
}

impl<S: ReadAt> Host<S> {
    fn search_obstacle(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        phase: u16,
        pal: bool,
    ) -> Result<Option<u32>> {
        let local = phase == 1;
        let duration = if pal { 50 } else { 60 };
        let combat = ram.read::<u32>(actor + COMBAT)?;
        let restricted = combat & 0x100000 != 0 && ram.read::<f32>(actor + 1264)? >= 200.;
        if !local && restricted {
            pause(ram, actor, phase, duration, false)?;
            return Ok(Some(0));
        }
        let backward = local && ram.read::<u32>(actor + INPUT)? & DOWN != 0;
        let distance = if backward { -120. } else { 120. };
        let delta = ram.read::<f32>(actor + 36)? - self.ground_ahead(ram, actor, distance)?[1];
        if restricted {
            pause(ram, actor, phase, duration, false)?;
            return Ok(Some(0));
        }
        let enemy = ram.read::<u32>(actor + 1232)?;
        if enemy & 2 == 0 && delta < -100. {
            pause(ram, actor, phase, duration / 2, true)?;
            return Ok(Some(0));
        }
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
        } else if !focus::glancing(ram, actor)? && increment(ram, actor, BLOCKED)? > 60 {
            if can_jump(enemy, combat, delta) {
                return Ok(Some(JUMP));
            }
            pause(ram, actor, phase, duration, true)?;
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
            return Ok(Some(0));
        }
        Ok(None)
    }

    fn wander(&mut self, ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<u32> {
        if decrement(ram, actor + STEP)? <= 0 {
            let buttons = match self.rng.below(6) {
                1 => SPRINT | UP,
                2 => SPRINT | DOWN,
                3 => SPRINT | UP | RIGHT,
                4 => SPRINT | UP | LEFT,
                5 => {
                    ram.write(actor + PHASE, bytes_of(&152u16))?;
                    0x8000000
                }
                _ => 0,
            };
            ram.write(actor + INPUT, bytes_of(&buttons))?;
            let time = self.rng.below(90) + 60;
            ram.write(
                actor + STEP,
                bytes_of(&if pal { time * 50 / 60 } else { time }),
            )?;
        }
        ram.read(actor + INPUT)
    }

    fn search_interrupt(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
        alarm: bool,
    ) -> Result<Option<u32>> {
        let combat = ram.read::<u32>(actor + COMBAT)?;
        let moving = combat & MOVING != 0;
        if combat & 0x8000000 != 0 {
            return Ok(Some(if moving {
                0
            } else {
                end(ram, actor, scene, 3)?
            }));
        }
        if combat & (VISIBLE | PLAYER_CONTACT) != 0 {
            if focus::rank(
                ram,
                actor,
                scene.stage + 512,
                self.tools.tweaks.independent_attacks,
            )? {
                scene.say(ram, 1)?;
                self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                ram.write(actor + PHASE, bytes_of(&0u16))?;
                ram.write(actor + TIMER, bytes_of(&0i32))?;
                flags(ram, actor + COMBAT, POINT, VISIBLE)?;
            } else {
                target::turn_toward(ram, actor, scene.pal != 0)?;
            }
            return Ok(Some(0));
        }
        if scene.mission & 2 == 0
            && ram.read::<u16>(scene.stage + 0x29a)? != 8
            && decrement(ram, actor + TIMER)? <= 0
        {
            return Ok(Some(if moving {
                0
            } else {
                end(ram, actor, scene, if alarm { 7 } else { 3 })?
            }));
        }
        Ok(None)
    }

    pub(super) fn guard_search(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
    ) -> Result<u32> {
        let alarm = manager::alert_active(ram, scene.manager)?;
        if alarm {
            ram.write(actor + TIMER, bytes_of(&0i32))?;
        }
        if ram.read::<u32>(actor + COMBAT)? & 0x10000 != 0 {
            return Ok(0);
        }
        let pal = scene.pal != 0;
        let mut phase = ram.read::<u16>(actor + PHASE)?;
        if !matches!(phase, 0 | 50 | 100)
            && phase < 200
            && let Some(buttons) = self.search_interrupt(ram, actor, scene, alarm)?
        {
            return Ok(buttons);
        }
        if phase == 0 || phase == 50 {
            if ram.read::<i32>(actor + TIMER)? <= 0 {
                let time = self.rng.below(120) + 480;
                ram.write(
                    actor + TIMER,
                    bytes_of(&if pal { time * 50 / 60 } else { time }),
                )?;
            }
            if phase == 0 {
                ram.write(actor + BLOCKED, bytes_of(&0i16))?;
                ram.write(actor + OBSTACLE, bytes_of(&0i32))?;
            }
            ram.write(actor + STEP, bytes_of(&0i32))?;
            phase += 1;
            ram.write(actor + PHASE, bytes_of(&phase))?;
        }
        let ended = ram.read::<u32>(actor + 796)? & 8 != 0;
        match phase {
            1 => {
                if let Some(input) = self.search_obstacle(ram, actor, phase, pal)? {
                    return Ok(input);
                }
                return self.wander(ram, actor, pal);
            }
            2 => ram.write(actor + PHASE, bytes_of(&1u16))?,
            51 => {
                let Some(input) = walk_to_noise(ram, actor, pal)? else {
                    return Ok(0);
                };
                return Ok(input | self.search_obstacle(ram, actor, phase, pal)?.unwrap_or(0));
            }
            100 => ram.write(actor + PHASE, bytes_of(&50u16))?,
            150 => {
                if decrement(ram, actor + OBSTACLE)? < 0 {
                    let next = ram.read::<u16>(actor + RESUME)?;
                    ram.write(actor + PHASE, bytes_of(&next))?;
                }
            }
            151 => {
                if decrement(ram, actor + OBSTACLE)? >= 0 {
                    return ram.read(actor + INPUT);
                }
                ram.write(actor + OBSTACLE, bytes_of(&if pal { 50i32 } else { 60 }))?;
                ram.write(actor + PHASE, bytes_of(&150u16))?;
            }
            152 if ended => ram.write(actor + PHASE, bytes_of(&1u16))?,
            200 => {
                motion::play_action(ram, &self.files.rig, scene.bank, actor, 195, 0)?;
                ram.write(actor + PHASE, bytes_of(&201u16))?;
            }
            201 => {
                if ram.read::<i32>(actor + 256)? == 90 {
                    visibility(ram, actor + 160, true, false)?;
                }
                if ended {
                    motion::play_action(ram, &self.files.rig, scene.bank, actor, 0, 10)?;
                    set_action(ram, actor, 0)?;
                    flags(ram, actor + COMBAT, 0, 0x30000)?;
                    ram.write(actor + PHASE, bytes_of(&202u16))?;
                }
            }
            202 if ended => {
                ram.write(actor + PHASE, bytes_of(&0u16))?;
                ram.write(actor + 762, bytes_of(&0i16))?;
            }
            _ => {}
        }
        Ok(0)
    }
}
