//! Guard pursuit and boss searches share turn input and floor tests.
//! A zero turn still selects left in the directional approach path.
use super::*;
use crate::actors::target;
use std::f32::consts::{PI, TAU};
use tenchu_assets::ReadAt;

const COUNTER: u32 = 1320;
const BLOCKED: u32 = 1330;
const OBSTACLE: u32 = 1284;
const STEP: u32 = 1288;
const INPUT: u32 = 1292;
const UP: u32 = Pad::UP as u32;
const DOWN: u32 = Pad::DOWN as u32;
const LEFT: u32 = Pad::LEFT as u32;
const RIGHT: u32 = Pad::RIGHT as u32;
const JUMP: u32 = Pad::A as u32;
const SPRINT: u32 = 0x1000;
const THUMB: u32 = Pad::LEFT_THUMB as u32;
const VOICE_ZERO: u32 = 2 << 16;

pub(in crate::enemy) fn turn_input(mut delta: f32) -> u32 {
    if delta > PI {
        delta -= TAU
    } else if delta < -PI {
        delta += TAU
    }
    if delta < 0. {
        LEFT
    } else if delta > 0. {
        RIGHT
    } else {
        0
    }
}

pub(super) fn approach(ram: &Memory<'_>, actor: u32, point: u32) -> Result<u32> {
    let [x, z] = target::delta(ram, point, actor + 32)?;
    let turn = turn_input(x.atan2(z) - ram.read::<f32>(actor + 292)?);
    Ok(UP | if turn == RIGHT { RIGHT } else { LEFT })
}

fn increment(ram: &mut Memory<'_>, actor: u32, field: u32) -> Result<i16> {
    let before = ram.read::<i16>(actor + field)?;
    ram.write(actor + field, bytes_of(&before.wrapping_add(1)))?;
    Ok(before)
}

fn countdown(ram: &mut Memory<'_>, at: u32) -> Result<i32> {
    let left = ram.read::<i32>(at)?.wrapping_sub(1);
    ram.write(at, bytes_of(&left))?;
    Ok(left)
}

impl<S: ReadAt> Host<S> {
    fn watch_move(&mut self, ram: &mut Memory<'_>, actor: u32, combat: u32) -> Result<u32> {
        let enemy = ram.read::<u32>(actor + 1232)?;
        let pursue = match (enemy >> 4) & 3 {
            1 => true,
            2 => (increment(ram, actor, COUNTER)? as u32) <= enemy >> 16,
            _ => false,
        };
        let mut buttons = if pursue {
            approach(ram, actor, ram.read::<u32>(actor + 1268)? + 32)?
        } else {
            0
        };
        let y = ram.read::<f32>(actor + 36)?;
        if enemy & 2 == 0 {
            if y - self.ground_ahead(ram, actor, 120.)?[1] < -100. {
                buttons = 0;
            }
        } else if combat & 0x100000 != 0 {
            buttons = 0;
        }
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
        } else if increment(ram, actor, BLOCKED)? > 60 {
            let delta = y - self.ground_ahead(ram, actor, 120.)?[1];
            let can_jump = if enemy & 1 == 0 {
                (50.0..=110.).contains(&delta)
            } else {
                combat & 0x1000 == 0 && (50.0..=340.).contains(&delta)
            };
            if can_jump {
                buttons |= JUMP;
            }
        }
        Ok(buttons)
    }

    pub(super) fn guard_watch(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
    ) -> Result<u32> {
        let mut phase = ram.read::<u16>(actor + PHASE)?;
        let pal = scene.pal != 0;
        let distance = ram.read::<f32>(actor + 1264)?;
        if phase == 0 {
            let time = self.rng.below(20) + 360;
            ram.write(
                actor + TIMER,
                bytes_of(&if pal { time * 50 / 60 } else { time }),
            )?;
            ram.write(actor + COUNTER, bytes_of(&0i16))?;
            phase = 1;
            ram.write(actor + PHASE, bytes_of(&phase))?;
        }
        if phase == 1 && distance < ram.read::<f32>(actor + 1260)? {
            ram.write(actor + TIMER, bytes_of(&if pal { 16i32 } else { 20 }))?;
            flags(ram, actor + COMBAT, 0, VISIBLE)?;
            ram.write(actor + PHASE, bytes_of(&2u16))?;
        } else if matches!(phase, 1 | 2) {
            if phase == 2 {
                flags(ram, actor + COMBAT, 0, VISIBLE)?;
            }
            if countdown(ram, actor + TIMER)? <= 0 {
                let combat = ram.read::<u32>(actor + COMBAT)?;
                if combat & VISIBLE != 0 {
                    self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                    flags(ram, actor + COMBAT, 0x80 | POINT, 0)?;
                    ram.write(actor + PHASE, bytes_of(&0u16))?;
                    if phase == 2 {
                        let target = ram.read::<u32>(actor + 1268)?;
                        let p = ram.read::<[f32; 4]>(target + 32)?;
                        ram.write(actor + 696, bytes_of(&p))?;
                        flags(ram, actor + COMBAT, 0, POINT)?;
                    }
                    return Ok(THUMB | VOICE_ZERO);
                }
                if combat & 0x80 != 0 {
                    target::turn_toward(ram, actor, pal)?;
                    flags(ram, actor + COMBAT, 0x80, 0)?;
                }
            }
        }
        if self.acquired(ram, actor)? {
            flags(ram, actor + COMBAT, 0, 32)?;
            ram.write(actor + PHASE, bytes_of(&0u16))?;
            ram.write(actor + 1224, bytes_of(&0u16))?;
            return Ok(0);
        }
        let combat = ram.read::<u32>(actor + COMBAT)?;
        let mut buttons = if combat & VISIBLE != 0 {
            self.watch_move(ram, actor, combat)?
        } else {
            0
        };
        if ram.read::<u16>(scene.stage + 0x29a)? == 8 && distance < 2000. {
            if combat & MOVING == 0 {
                buttons = THUMB;
                ram.write(actor + PHASE, bytes_of(&0u16))?;
                if combat & VISIBLE != 0 {
                    self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
                    flags(ram, actor + COMBAT, POINT, 0)?;
                } else {
                    ram.write(actor + 1224, bytes_of(&2u16))?;
                }
                ram.write(actor + TIMER, bytes_of(&0i32))?;
            }
        } else if combat & (VISIBLE | 0x80) != 0 {
            target::turn_toward(ram, actor, pal)?;
        } else {
            ram.write(actor + 1224, bytes_of(&0u16))?;
            ram.write(actor + PHASE, bytes_of(&0u16))?;
            buttons = 0;
        }
        Ok(buttons)
    }

    fn search_step(&mut self, ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<u32> {
        let n = ram.read::<i32>(actor + STEP)?;
        ram.write(actor + STEP, bytes_of(&n.wrapping_sub(1)))?;
        if n > 0 {
            return ram.read(actor + INPUT);
        }
        let (buttons, time) = match self.rng.below(5) {
            1 => (SPRINT | UP, self.rng.below(180) + 180),
            2 => (SPRINT | DOWN, self.rng.below(90) + 90),
            _ => (0, self.rng.below(60) + 10),
        };
        ram.write(actor + INPUT, bytes_of(&buttons))?;
        ram.write(
            actor + STEP,
            bytes_of(&if pal { time * 50 / 60 } else { time }),
        )?;
        // The selected movement begins on the next tick.
        Ok(0)
    }

    pub(super) fn boss_search(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
    ) -> Result<u32> {
        let pal = scene.pal != 0;
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if combat & 0x10000 != 0 {
            return Ok(0);
        }
        match ram.read::<u16>(actor + PHASE)? {
            0 => {
                let time = self.rng.below(120) + 600;
                ram.write(
                    actor + TIMER,
                    bytes_of(&if pal { time * 50 / 60 } else { time }),
                )?;
                ram.write(actor + OBSTACLE, bytes_of(&[0i32; 3]))?;
                ram.write(actor + PHASE, bytes_of(&1u16))?;
            }
            1 => {}
            2 => return Ok(0),
            5 if countdown(ram, actor + OBSTACLE)? >= 0 => return ram.read(actor + INPUT),
            _ => {
                ram.write(actor + PHASE, bytes_of(&0u16))?;
                return Ok(0);
            }
        }
        target::turn_toward(ram, actor, pal)?;
        if combat & (VISIBLE | PLAYER_CONTACT) != 0 && focus::rank(ram, actor, scene.stage + 512)? {
            self.set_alert(ram, actor, 8, scene.mission, scene.spotted)?;
            flags(ram, actor + COMBAT, POINT, 0)?;
            ram.write(actor + PHASE, bytes_of(&0u16))?;
            return Ok(VOICE);
        }
        let mut buttons = if combat & POINT != 0 {
            approach(ram, actor, actor + 696)?
        } else {
            self.search_step(ram, actor, pal)?
        };
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + OBSTACLE, bytes_of(&0i32))?;
        } else if !focus::glancing(ram, actor)? {
            let n = ram.read::<i32>(actor + OBSTACLE)?.wrapping_add(1);
            ram.write(actor + OBSTACLE, bytes_of(&n))?;
            if n > 90 {
                flags(ram, actor + COMBAT, POINT, 0)?;
                if combat & 0x1000 == 0 {
                    let delta =
                        ram.read::<f32>(actor + 36)? - self.ground_ahead(ram, actor, 120.)?[1];
                    if (50.0..=340.).contains(&delta) {
                        if buttons & DOWN == 0 {
                            buttons |= JUMP;
                        }
                        return Ok(buttons);
                    }
                }
                if self.rng.next() & 1 != 0 {
                    let side = if self.rng.next() & 1 != 0 {
                        LEFT
                    } else {
                        RIGHT
                    };
                    ram.write(actor + INPUT, bytes_of(&side))?;
                } else {
                    let side = if self.rng.next() & 1 != 0 {
                        0x80000u32
                    } else {
                        0x40000
                    };
                    ram.write(actor + 1196, bytes_of(&side))?;
                }
                ram.write(actor + PHASE, bytes_of(&5u16))?;
                ram.write(actor + OBSTACLE, bytes_of(&if pal { 50i32 } else { 60 }))?;
            }
        }
        Ok(buttons)
    }
}
