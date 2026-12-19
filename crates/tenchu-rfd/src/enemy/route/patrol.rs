//! Free patrol. Civilians share the turn phases with guards, but keep
//! most durations in 60 Hz ticks and can turn after their walk expires.
mod civilian;
use super::*;
use crate::{actors::target, host::op, model::channels, random::Random};
use tenchu_assets::ReadAt;

const INPUT: u32 = 1292;
const CHANGING: u32 = 0x20000;
const FORWARD_BLOCKED: u32 = 0x20000000;
const PLAYER_CONTACT: u32 = 0x1000000;
const OTHER_CONTACT: u32 = 0x2000000;
const HEAD_ON: u32 = 0x4000000;
const UP: u32 = Pad::UP as u32;
const ALERT_INPUT: u32 = Pad::LEFT_THUMB as u32;

struct Movement {
    phase: u16,
    time: i32,
    input: u32,
    pal: bool,
}

fn side(rng: &mut Random) -> u32 {
    u32::from(if rng.next() & 1 != 0 {
        Pad::LEFT
    } else {
        Pad::RIGHT
    })
}

fn channel(ram: &mut Memory<'_>, actor: u32, id: u32) -> Result<()> {
    channels::request(ram, op::PlayChannel, [actor + MODEL, 1, id, 1])?;
    Ok(())
}

impl Movement {
    fn read(ram: &Memory<'_>, actor: u32, pal: bool) -> Result<Self> {
        Ok(Movement {
            phase: ram.read(actor + PHASE)?,
            time: ram.read(actor + TIMER)?,
            input: ram.read(actor + INPUT)?,
            pal,
        })
    }
    fn duration(&self, ticks: i32) -> i32 {
        if self.pal { ticks * 50 / 60 } else { ticks }
    }
    fn tick(&mut self) -> i32 {
        let old = self.time;
        self.time = old.wrapping_sub(1);
        old
    }
    fn turn(&mut self, rng: &mut Random, base: i32, buttons: u32, scale: bool) {
        let ticks = rng.below(23) + base;
        self.time = if scale { self.duration(ticks) } else { ticks };
        self.input = side(rng) | buttons;
        self.phase = 10;
    }
    fn save(&self, ram: &mut Memory<'_>, actor: u32) -> Result<()> {
        phase(ram, actor, self.phase)?;
        ram.write(actor + TIMER, bytes_of(&self.time))?;
        ram.write(actor + INPUT, bytes_of(&self.input))
    }
}

impl<S: ReadAt> Host<S> {
    fn patrol_drop(&mut self, ram: &Memory<'_>, actor: u32) -> Result<f32> {
        Ok(ram.read::<f32>(actor + 36)? - self.ground_ahead(ram, actor, 120.)?[1])
    }
    fn patrol_jump(&mut self, ram: &Memory<'_>, actor: u32) -> Result<bool> {
        Ok(ram.read::<u32>(actor + ENEMY)? & 1 != 0
            && ram.read::<u32>(actor + COMBAT)? & 0x1000 == 0
            && (50.0..=340.).contains(&self.patrol_drop(ram, actor)?))
    }
    fn patrol_start(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        state: &mut Movement,
        civilian: bool,
    ) -> Result<u32> {
        flags(ram, actor + COMBAT, FORWARD_BLOCKED, 0)?;
        if self.forward_path(ram, actor, if civilian { 180. } else { 200. }, 0)? == 0 {
            ram.write(actor + 1278, bytes_of(&0i16))?;
            let gesture = self.rng.below(100);
            if gesture > 75 {
                if civilian {
                    return Ok(0x8000000);
                }
                match gesture & 7 {
                    0 | 3 => {}
                    1 => return Ok(0x10000000),
                    2 => return Ok(0x80000),
                    _ => return Ok(0x8000000),
                }
            }
        }
        if civilian {
            if self.rng.below(100) > 80 {
                state.turn(&mut self.rng, 45, UP, false);
            } else {
                // No phase advance on a civilian's walk roll.
                state.time = self.rng.below(120) + 60;
            }
        } else if ram.read::<u8>(ram.read(actor + 816)?)? != 60
            && (self.rng.below(100) > 80 || self.patrol_drop(ram, actor)? < -100.)
        {
            state.turn(&mut self.rng, 45, 0, true);
        } else {
            state.phase = if self.rng.next() & 1 != 0 { 1 } else { 2 };
            state.time =
                state.duration(self.rng.below(120) + if state.phase == 1 { 300 } else { 120 });
        }
        Ok(0)
    }

    fn patrol_move(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        state: &mut Movement,
        scene: Scene,
        civilian: bool,
    ) -> Result<u32> {
        if ram.read::<u32>(actor + COMBAT)? & 0x10000 != 0 {
            return Ok(0);
        }
        let blocked = ram.read::<u32>(actor + 796)? & 0x8000 != 0;
        match state.phase {
            0 => return self.patrol_start(ram, actor, state, civilian),
            1 => {
                let mut buttons = 0;
                if state.tick() > 0 {
                    if !civilian && ram.read::<u8>(ram.read(actor + 816)?)? != 60 {
                        if ram.read::<u32>(actor + ENEMY)? & 2 == 0 {
                            if self.patrol_drop(ram, actor)? < -100. {
                                state.turn(&mut self.rng, 25, 0, true);
                                return Ok(0);
                            }
                        } else if self.fall_ahead(ram, actor, 120., scene.layer, scene.zones)? {
                            state.time = state.duration(self.rng.below(25) + 25);
                            state.input = Pad::DOWN.into();
                            state.phase = 30;
                            return Ok(0);
                        }
                    }
                    let (mask, distance) = if civilian { (3, 100.) } else { (7, 120.) };
                    if state.time & mask == 0 && self.forward_path(ram, actor, distance, 0)? != 0 {
                        if !civilian && self.patrol_jump(ram, actor)? {
                            return Ok(Pad::A.into());
                        }
                        state.turn(&mut self.rng, 25, 0, !civilian);
                        return Ok(0);
                    }
                    buttons = UP;
                } else {
                    state.phase = 0;
                    if !civilian {
                        return Ok(0);
                    }
                }
                if blocked {
                    if self.patrol_jump(ram, actor)? {
                        return Ok(buttons | u32::from(Pad::A));
                    }
                    state.turn(&mut self.rng, 45, buttons, true);
                }
                return Ok(buttons);
            }
            2 => {
                if state.tick() < 0 {
                    state.phase = 0
                }
            }
            10 | 30 if state.phase == 10 || !civilian => {
                if state.tick() > 0 {
                    if state.phase == 10 && blocked {
                        state.time = state.time.wrapping_add(1)
                    }
                    return Ok(state.input);
                }
                state.phase = 0;
            }
            20 => {
                if state.tick() > 0 {
                    return Ok(0);
                }
                let time = self.rng.below(20) + 45;
                state.time = if civilian { time } else { state.duration(time) };
                channel(ram, actor, 2)?;
                state.phase = 10;
            }
            _ => {}
        }
        Ok(0)
    }

    fn civilian_response(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
        mut buttons: u32,
    ) -> Result<u32> {
        if self.acquired(ram, actor)? {
            flags(ram, actor + COMBAT, 0, 32)?;
            phase(ram, actor, 0)?;
            return Ok(buttons);
        }
        self.patrol_notice(ram, actor, scene.frame, scene.trace)?;
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if combat & CHANGING != 0 {
            return Ok(buttons);
        }
        if combat & PLAYER_CONTACT != 0 {
            target::turn_toward(ram, actor, scene.pal != 0)?;
            ram.write(actor + ALERT, bytes_of(&8u16))?;
            phase(ram, actor, 0)?;
            ram.write(scene.sound, bytes_of(&1u32))?;
            return Ok(ALERT_INPUT);
        }
        if combat & OTHER_CONTACT != 0 {
            self.rng.below(45);
            ram.write(actor + INPUT, bytes_of(&side(&mut self.rng)))?;
            ram.write(actor + TIMER, bytes_of(&(self.rng.below(60) + 120)))?;
            channel(ram, actor, 0)?;
            phase(ram, actor, 20)?;
        }
        if ram.read::<u16>(scene.stage + 0x29a)? == 8 {
            let level = if combat & VISIBLE != 0 { 8u16 } else { 2 };
            ram.write(actor + ALERT, bytes_of(&level))?;
            phase(ram, actor, 0)?;
            ram.write(actor + TIMER, bytes_of(&0i32))?;
            ram.write(scene.sound, bytes_of(&1u32))?;
            buttons = ALERT_INPUT;
        } else if combat & VISIBLE != 0 {
            ram.write(actor + ALERT, bytes_of(&4u16))?;
            phase(ram, actor, 0)?;
        }
        Ok(buttons)
    }

    pub(in crate::enemy) fn free_patrol(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        context: u32,
        civilian: bool,
    ) -> Result<u32> {
        let scene = ram.read::<Scene>(context)?;
        let mut state = Movement::read(ram, actor, scene.pal != 0)?;
        let idle = if civilian {
            None
        } else {
            self.idle_profile(ram, actor, scene, false)?
        };
        let mut buttons = if let Some(input) = idle {
            input
        } else {
            let buttons = self.patrol_move(ram, actor, &mut state, scene, civilian)?;
            state.save(ram, actor)?;
            buttons
        };
        if civilian {
            return self.civilian_response(ram, actor, scene, buttons);
        }
        if self.interrupt(ram, actor, context)? {
            return Ok(buttons);
        }
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if combat & (VISIBLE | PLAYER_CONTACT) != 0 {
            target::turn_toward(ram, actor, state.pal)?;
            let range = if combat & VISIBLE != 0 {
                800f32
            } else {
                flags(ram, actor + COMBAT, 0, 0x80)?;
                500.
            };
            ram.write(actor + 1260, bytes_of(&range))?;
            ram.write(actor + ALERT, bytes_of(&4u16))?;
            phase(ram, actor, 0)?;
            return Ok(buttons);
        }
        if combat & OTHER_CONTACT != 0 {
            // Both collision responses replace the first random duration.
            self.rng.below(45);
            state.input = side(&mut self.rng);
            if combat & HEAD_ON != 0 {
                state.time = state.duration(self.rng.below(20) + 120);
                state.phase = 20;
                buttons = 0x200000;
            } else {
                state.time = state.duration(self.rng.below(45) + 23);
                state.phase = 10;
                state.input |= UP;
            }
            state.save(ram, actor)?;
        }
        if combat & CHANGING == 0
            && ram.read::<u16>(scene.stage + 0x29a)? & 8 != 0
            && ram.read::<f32>(actor + 1264)? < 2000.
        {
            buttons = ALERT_INPUT;
            ram.write(actor + ALERT, bytes_of(&2u16))?;
            ram.write(actor + TIMER, bytes_of(&0i32))?;
            phase(ram, actor, 0)?;
        }
        Ok(buttons)
    }
}
