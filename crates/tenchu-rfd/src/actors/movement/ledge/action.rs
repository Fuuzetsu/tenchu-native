//! Hanging accepts stick input during the transition to idle. Grabbing
//! and climbing both dispatch events before checking the final state.
use super::*;
use crate::{
    actors::{actions, strikes},
    math::wrap,
    model::motion,
};
use std::f32::consts::{FRAC_PI_2, PI};

const PHASE: u32 = 762;
const YAW: u32 = 292;
const EVENTS: u32 = 1216;
const ENDED: u32 = 8;
const HANGING: u32 = 0x2000000;
const GRAB_SOUND: u32 = 1;
const SLIDE_SOUND: u32 = 2;
const GRAB_EVENTS: u32 = 3;
const CLIMB_EVENTS: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    resume: u32,
    projection: u32,
    level: u32,
    advance: u32,
    grab: u32,
    climb: u32,
}

impl Ledge {
    fn turn(&mut self, ram: &mut Memory<'_>, a: u32) -> Result<()> {
        let yaw = ram.read::<f32>(a + YAW)?;
        if yaw != self.target_heading {
            let delta = wrap(self.target_heading - yaw);
            self.heading = wrap(yaw + delta.clamp(-0.05235988, 0.05235988));
            ram.write(a + YAW, bytes_of(&self.heading))?;
        }
        Ok(())
    }

    fn begin(&mut self, ram: &mut Memory<'_>, a: u32) -> Result<()> {
        let mut p = self.position;
        let yaw = ram.read::<f32>(a + YAW)?;
        if ram.read::<u32>(a + FLAGS)? & 64 != 0 {
            let offset = ram.read::<f32>(a + 848)?;
            p[0] += yaw.sin() * offset;
            p[2] += yaw.cos() * offset;
        }
        ram.write(a + MODEL, &bytes_of(&p)[..12])?;
        self.turn_total = wrap(self.heading + -yaw);
        self.turned = 0.;
        self.turn_step = self.turn_total / 6.;
        Ok(())
    }

    fn align(&mut self, ram: &mut Memory<'_>, a: u32) -> Result<()> {
        if self.aligned != 0 {
            return Ok(());
        }
        let p = ram.read::<[f32; 4]>(a + MODEL)?;
        let delta: [f32; 4] = std::array::from_fn(|i| self.position[i] - p[i]);
        ram.write(a + MOTION, bytes_of(&delta))?;
        let done = if self.turn_total < 0. {
            self.turn_total >= self.turned
        } else {
            self.turned >= self.turn_total
        };
        let yaw = if done {
            self.aligned = 1;
            self.heading
        } else {
            let yaw = wrap(ram.read::<f32>(a + YAW)? + self.turn_step);
            self.turned += self.turn_step;
            yaw
        };
        ram.write(a + YAW, bytes_of(&yaw))
    }
}

impl Movement<'_, '_> {
    fn phase(&mut self, phase: i16) -> Result<()> {
        self.ram.write(self.actor + PHASE, bytes_of(&phase))
    }
    fn play(&mut self, clip: u32, frames: u32) -> Result<()> {
        motion::play_action(
            self.ram,
            self.rig,
            self.check.bank,
            self.actor,
            clip,
            frames,
        )
    }

    fn begin_hang(&mut self, ledge: &mut Ledge, hooks: &Hooks) -> Result<()> {
        let a = self.actor;
        let mask = self.ram.read::<u32>(a + FLAGS)?;
        let backward = mask & 0x400000 != 0;
        if backward {
            let yaw = wrap(self.ram.read::<f32>(a + YAW)? + PI);
            self.ram.write(a + YAW, bytes_of(&yaw))?;
        }
        self.ram.write(a + 768, bytes_of(&18u32))?;
        flags(self.ram, a + FLAGS, 0, 32)?;
        flags(self.ram, a + 240, 1, 0)?;
        if mask & 16 != 0 {
            actions::release(self.ram, a, false)?;
        }
        flags(self.ram, a + 1228, 0, 8)?;
        let pitch = self.ram.read::<f32>(a + 288)?;
        if pitch != 0. {
            self.ram.write(a + 860, bytes_of(&[pitch, 0.34906587]))?;
            self.ram.write(a + 776, bytes_of(&hooks.level))?;
        }
        let kind = self.ram.read::<u32>(a + 816)?;
        let inset = -self.ram.read::<f32>(kind + 48)?;
        fall::start(self.ram, a, inset, inset)?;
        self.ram.write(a + 784, bytes_of(&hooks.advance))?;
        ledge.begin(self.ram, a)?;
        actions::anchor(self.ram, a, hooks.projection)?;
        if mask & 0x200000 != 0 {
            self.play(61, 6)?;
            flags(self.ram, a + FLAGS, 0x200000, 0)?;
            self.phase(1)?;
        } else {
            self.play(62, if backward { 0 } else { 4 })?;
            self.phase(2)?;
        }
        self.ram.write(a + STATE, bytes_of(&0x204u32))?;
        flags(self.ram, a + FLAGS, 0x562000, HANGING)?;
        ledge.aligned = 0;
        ledge.release_delay = 22;
        ledge.can_release = i32::from(self.ram.read::<u8>(a + 915)? > 1);
        self.ram.write(a + EVENTS, bytes_of(&hooks.grab))
    }

    fn hang_input(&mut self, ledge: &mut Ledge, buttons: u32) -> Result<()> {
        let a = self.actor;
        if ledge.can_release != 0 && buttons & 1 != 0 {
            if self.can_climb()? {
                self.phase(10)?;
            }
        } else if ledge.can_release != 0 && buttons & 2 != 0 {
            actions::set(self.ram, a, 27)?;
        } else if buttons & 12 != 0 {
            let right = buttons & 4 == 0;
            flags(self.ram, a + FLAGS, 0, 0x80010)?;
            self.ram
                .write(a + 768, bytes_of(&(19 + u32::from(right))))?;
            self.ram
                .write(a + PHASE, bytes_of(&[7i16, i16::from(right)]))?;
            ledge.blocked &= if right { !1 } else { !2 };
        }
        Ok(())
    }

    fn climb_ledge(&mut self, ledge: &Ledge, buttons: u32) -> Result<bool> {
        let a = self.actor;
        let [frame, mut last] = self.ram.read::<[f32; 2]>(a + 244)?;
        let yaw = self.ram.read::<f32>(a + YAW)?;
        if ledge.terrain == 1 && frame >= last * 0.5 {
            if last != 0. {
                strikes::movement(self.ram, a, yaw, 2. * self.check.spacing / last)?;
            } else {
                last = 1.;
                self.ram.write(a + 248, bytes_of(&last))?;
            }
        }
        let y = self.ram.read::<f32>(a + MOTION + 4)? - height_offset(self.ram, a)? / last;
        self.ram.write(a + MOTION + 4, bytes_of(&y))?;
        if frame > last * 0.91 && buttons & 0x4000 != 0 {
            self.release_ledge()?;
            strikes::movement(self.ram, a, yaw, 5.)?;
            self.play(135, 10)?;
            actions::set(self.ram, a, 16)?;
            return Ok(false);
        }
        Ok(true)
    }

    fn release_ledge(&mut self) -> Result<()> {
        let a = self.actor;
        flags(self.ram, a + FLAGS, 0x60, 0)?;
        flags(self.ram, a + STATE, 0x204, 0)?;
        actions::release(self.ram, a, false)
    }

    fn hang_phase(&mut self, ledge: &mut Ledge, hooks: &Hooks) -> Result<u32> {
        let a = self.actor;
        let [phase, side] = self.ram.read::<[i16; 2]>(a + PHASE)?;
        let buttons = self.ram.read::<u32>(a + 824)?;
        let ended = self.ram.read::<u32>(a + FLAGS)? & ENDED != 0;
        let direction = if side == 0 { 4 } else { 8 };
        if hooks.resume == 0 && phase >= 1 && self.ram.read::<u32>(a + 776)? == self.check.idle {
            ledge.turn(self.ram, a)?;
        }
        match (hooks.resume, phase) {
            (0, 0) => {
                actions::behavior(self.ram, a, 3)?;
                flags(self.ram, a + FLAGS, 0x100, 0)?;
                return Ok(GRAB_SOUND);
            }
            (GRAB_SOUND, _) => self.begin_hang(ledge, hooks)?,
            (0, 1) => {
                ledge.align(self.ram, a)?;
                if ended {
                    self.play(62, 0)?;
                    self.phase(2)?;
                }
            }
            (0, 2 | 3) => {
                let time = if phase == 2 {
                    flags(self.ram, a + FLAGS, 0x80000, 0)?;
                    self.phase(3)?;
                    8
                } else {
                    self.ram.read::<i16>(a + 1212)?
                };
                ledge.align(self.ram, a)?;
                let time = time.wrapping_sub(1);
                self.ram.write(a + 1212, bytes_of(&time))?;
                if time < 0 {
                    self.ram.write(a + YAW, bytes_of(&ledge.heading))?;
                    ledge.aligned = 1;
                    self.ram.write(a + EVENTS, &[0; 4])?;
                    self.phase(4)?;
                }
                if self.ram.read::<u32>(a + EVENTS)? != 0 {
                    return Ok(GRAB_EVENTS);
                }
            }
            (0, 4..=6) => {
                if phase == 4 && ended {
                    self.play(57, 0)?;
                    self.phase(5)?;
                }
                self.hang_input(ledge, buttons)?;
            }
            (0, 7) => {
                self.play(if side == 0 { 58 } else { 59 }, 8)?;
                self.phase(8)?;
            }
            (0, 8 | 9) | (SLIDE_SOUND, _) => {
                if hooks.resume == SLIDE_SOUND {
                    self.phase(9)?;
                } else if phase == 8 && self.ram.read::<i32>(a + 256)? >= 23 {
                    return Ok(SLIDE_SOUND);
                }
                if buttons & direction == 0 {
                    self.play(62, 8)?;
                    self.ram.write(a + 768, bytes_of(&18u32))?;
                    self.phase(2)?;
                    ledge.can_release = 1;
                    return Ok(0);
                }
                if i16::from(ledge.blocked) != side + 1 {
                    let angle = if side == 0 { -FRAC_PI_2 } else { FRAC_PI_2 };
                    ledge.slide_heading = wrap(self.ram.read::<f32>(a + YAW)? + angle);
                    strikes::movement(self.ram, a, ledge.slide_heading, 0.85)?;
                }
                if ended {
                    flags(self.ram, a + FLAGS, ENDED, 0)?;
                    self.phase(8)?;
                }
            }
            (0, 10) => {
                self.ram.write(a + 768, &[0; 4])?;
                flags(self.ram, a + STATE, 0, 0x200)?;
                flags(self.ram, a + FLAGS, HANGING, 0)?;
                actions::anchor(self.ram, a, hooks.projection)?;
                self.play(60, 0)?;
                self.phase(11)?;
            }
            (0, 11 | 12) => {
                if phase == 11 {
                    self.phase(12)?;
                }
                if self.climb_ledge(ledge, buttons)? {
                    return Ok(CLIMB_EVENTS);
                }
            }
            (CLIMB_EVENTS, _) if ended => {
                self.release_ledge()?;
                let [clip, frames, action] = actions::rest_blend(self.ram, a, Some(9))?;
                self.play(clip, frames)?;
                actions::set(self.ram, a, action)?;
            }
            (0, 13 | 14) => {
                if phase == 13 && ended {
                    self.play(57, 0)?;
                    self.phase(14)?;
                }
                if buttons & direction == 0 {
                    self.phase(2)?;
                    return Ok(0);
                }
            }
            _ => {}
        }
        if self.ram.read::<u32>(a + FLAGS)? & HANGING != 0 {
            let view = self.ram.read::<f32>(a + MODEL + 4)? + 220.;
            self.ram.write(a + 872, bytes_of(&view))?;
        }
        if ledge.can_release == 0 {
            ledge.release_delay = ledge.release_delay.wrapping_sub(1);
            if ledge.release_delay < 0 {
                ledge.can_release = 1;
            }
        }
        Ok(0)
    }

    pub(in crate::actors::movement) fn hang(&mut self, address: u32) -> Result<u32> {
        let mut ledge = self.ram.read(self.actor + LEDGE)?;
        let result = self.hang_phase(&mut ledge, &self.ram.read(address)?)?;
        self.ram.write(self.actor + LEDGE, bytes_of(&ledge))?;
        Ok(result)
    }

    pub(in crate::actors::movement) fn drop_ledge(&mut self, reverse: u32) -> Result<()> {
        let a = self.actor;
        match self.ram.read::<i16>(a + PHASE)? {
            0 => {
                fall::start(self.ram, a, 0., -2.)?;
                self.ram.write(a + 776, bytes_of(&reverse))?;
                let y = self.ram.read::<f32>(a + MODEL + 4)? + 180.;
                self.ram.write(a + MODEL + 4, bytes_of(&y))?;
                flags(self.ram, a + FLAGS, HANGING, 0x80)?;
                self.ram.write(a + 1748, &[0; 4])?;
                self.ram.write(a + 288, &[0; 4])?;
                self.ram.write(a + LEDGE + 36, &[0; 4])?;
            }
            1 if self.ram.read::<i16>(a + LEDGE + 36)? == 0 => {
                let time = self.ram.read::<i16>(a + LEDGE + 38)?;
                self.ram
                    .write(a + LEDGE + 38, bytes_of(&time.wrapping_add(1)))?;
                if time > 3 {
                    flags(self.ram, a + FLAGS, 0x80, 0)?;
                    self.ram.write(a + LEDGE + 36, bytes_of(&1i16))?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
