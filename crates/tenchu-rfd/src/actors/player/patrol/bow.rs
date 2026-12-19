//! A guard nocks the first arrow on the same tick as the draw.
//! A follow-up aims below the target's origin instead of at joint 1.
use super::*;
use crate::actors::player::standing::SOUND;
use crate::{enemy, host::Host, model};
use std::f32::consts::FRAC_PI_3;

const FRAME: u32 = MODEL + 96;
const RENDER: u32 = MODEL + 212;
const VARIANT: u32 = 766;
const TARGET: u32 = 1268;
const HOLD_TIME: u32 = 1806;

pub(in crate::actors::player) struct Shot(Option<[f32; 4]>);

impl Shot {
    pub(in crate::actors::player) fn nock<S>(
        self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        actor: u32,
        scene: Scene,
    ) -> Result<()> {
        let arrow = model::weapons::guard_arrow(
            host,
            ram,
            scene.args[0],
            actor,
            scene.bank[0],
            scene.args[1],
        )?;
        if arrow != 0
            && let Some(point) = self.0
        {
            ram.write(arrow + 620, bytes_of(&point))?;
            flags(ram, arrow + 588, 0, 2)?;
        }
        Ok(())
    }
}

impl Player<'_, '_> {
    fn end_guard_bow(&mut self) -> Result<()> {
        self.finish(69)?;
        self.change(COMBAT, INHIBIT, 0)?;
        self.change(FLAGS, 16, 0)
    }

    fn guard_shot(&mut self, first: bool) -> Result<Shot> {
        let aimed = enemy::facing(self.ram, self.actor, FRAC_PI_3)?;
        if !aimed {
            return Ok(Shot(None));
        }
        let target = self.read::<u32>(TARGET)?;
        let point = if first {
            model::joint_point(self.ram, target + MODEL, 1)?
        } else {
            let mut p = self.ram.read::<[f32; 4]>(target + 32)?;
            p[1] -= 80.;
            p
        };
        Ok(Shot(Some(point)))
    }

    pub(in crate::actors::player) fn guard_bow(
        &mut self,
        resume: u32,
    ) -> Result<(u32, Option<Shot>)> {
        let phase = self.read::<i16>(PHASE)?;
        if resume == SOUND {
            self.phase(if phase == 52 { 53 } else { 4 })?;
            return Ok((0, None));
        }
        if resume == PLAY {
            if self.has(FLAGS, ENDED)? {
                self.end_guard_bow()?;
            }
            return Ok((0, None));
        }
        if phase < 10 {
            target::approach(
                self.ram,
                self.actor,
                self.read(TARGET)?,
                FRAC_PI_3,
                self.scene.pal != 0,
            )?;
        }
        let mut shot = None;
        let mut event = 0;
        match phase {
            0 => {
                self.face_enemy()?;
                self.change(COMBAT, 0, INHIBIT | CHANGING)?;
                let mut next = self.read::<i16>(VARIANT)?;
                if next == 0 {
                    let height = self.ram.read::<f32>(self.read::<u32>(TARGET)? + 36)?
                        - self.read::<f32>(36)?;
                    next = if height.abs() >= 200. { 50 } else { 1 };
                }
                self.phase(next)?;
            }
            1 | 2 => {
                if phase == 1 {
                    self.write(FRAMES, 0i16)?;
                    self.play(120, 0)?;
                    self.phase(2)?;
                }
                shot = Some(self.guard_shot(true)?);
                self.phase(3)?;
            }
            3 if self.has(FLAGS, ENDED)? => {
                self.play(121, 0)?;
                event = self.call_out(SOUND, 3003)?;
            }
            4 if self.read::<i32>(FRAME)? >= 30 => {
                self.change(RENDER, 0, 0x20000000)?;
                self.phase(5)?;
            }
            5 if self.has(FLAGS, ENDED)? => {
                let count = self.read::<i16>(FRAMES)?;
                self.write(FRAMES, count.wrapping_add(1))?;
                if count < 3 && self.rng.below(5) < 3 {
                    self.phase(6)?;
                } else {
                    self.end_guard_bow()?;
                }
            }
            6 => {
                shot = Some(self.guard_shot(false)?);
                self.play(121, 0)?;
                event = self.call_out(SOUND, 3003)?;
            }
            50 => {
                self.face_enemy()?;
                let delta =
                    self.read::<f32>(36)? - self.ram.read::<f32>(self.read::<u32>(TARGET)? + 36)?;
                let clip = if delta < -200. {
                    118
                } else if delta > 150. {
                    117
                } else {
                    116
                };
                self.play(clip, 10)?;
                self.phase(51)?;
            }
            51 => {
                let arrow = self.guard_shot(false)?;
                if self.read::<i32>(FRAME)? >= 13 {
                    shot = Some(arrow);
                    self.phase(52)?;
                }
            }
            52 if self.read::<i32>(FRAME)? >= 44 => event = self.call_out(SOUND, 3003)?,
            53 if self.read::<i32>(FRAME)? >= 84 => {
                self.change(RENDER, 0, 0x20000000)?;
                self.phase(1000)?;
            }
            100 => {
                self.face_enemy()?;
                self.write(HOLD_TIME, 0i16)?;
                self.change(MOTION, 0, 1)?;
                self.change(FLAGS, 0, 16)?;
                self.play(119, 10)?;
                self.phase(999)?;
            }
            999 => event = self.motion_events(8)?,
            1000 if self.has(FLAGS, ENDED)? => self.end_guard_bow()?,
            _ => {}
        }
        Ok((event, shot))
    }
}
