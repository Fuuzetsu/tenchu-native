use super::*;
use std::f32::consts::PI;

const VOICE: u32 = 27;
const CEILING: u32 = 99;
const FIRST: u32 = 100;
const SECOND: u32 = 101;
const CENTER: u32 = 102;
const POSITIVE: u32 = 103;
const NEGATIVE: u32 = 104;
const DELAYED: u32 = 105;
const ANGLE: f32 = std::f32::consts::FRAC_PI_8;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn seal_cast(
        &mut self,
        resume: u32,
        delayed: bool,
    ) -> Result<u32> {
        match resume {
            0 => {
                let phase = self.read::<i16>(PHASE)?;
                if phase == 0 {
                    self.change(STATE, 0, 0x100)?;
                    self.change(FLAGS, 0, 0x20)?;
                    self.change(COMBAT, 0, 0x10000)?;
                    self.write(WORK + 52, [0i16; 2])?;
                    self.write(FRAMES, 0i16)?;
                    if !delayed {
                        self.unanchor()?;
                    }
                    self.play(122, 8)?;
                } else if !matches!(phase, 1 | 2) {
                    return Ok(0);
                }
                self.phase(2)?;
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                let index = if delayed { 11 } else { 10 };
                return self.events(actions::handler(self.ram, self.actor, 32, index)?);
            }
            PLAY if self.read::<i32>(FRAME)? == 50 => {
                let yaw = self.read::<f32>(HEADING)?;
                return self.call_out(if delayed { DELAYED } else { CENTER }, yaw.to_bits());
            }
            CENTER => {
                return self.call_out(POSITIVE, wrap(self.read::<f32>(HEADING)? + ANGLE).to_bits());
            }
            POSITIVE => {
                return self.call_out(NEGATIVE, wrap(self.read::<f32>(HEADING)? - ANGLE).to_bits());
            }
            _ => {}
        }
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, 0x100, 0)?;
            self.change(FLAGS, 0x20, 0)?;
            self.change(COMBAT, 0x10000, 0)?;
            self.finish(52)?;
        }
        Ok(0)
    }

    fn dive(&mut self, event: u32, air: bool) -> Result<u32> {
        let yaw = self.read::<f32>(HEADING)?;
        let dir = [-yaw.sin(), if air { 1. } else { -1. }, -yaw.cos(), 0.];
        let (angle, range, height) = if air {
            (yaw, 50., 120.)
        } else if event == FIRST {
            (wrap(yaw + 0.2617994), 100., 70.)
        } else {
            (wrap(yaw - 0.2617994), 100., 110.)
        };
        let mut origin = self.read::<Point>(STAGE_POSITION)?;
        origin[0] -= angle.sin() * range;
        origin[2] -= angle.cos() * range;
        origin[1] -= height;
        self.ram.write(self.scene.args[1], bytes_of(&dir))?;
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&origin),
        )?;
        Ok(event)
    }

    pub(in crate::actors::player) fn seal_special(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                let hooks = self.seal_hooks()?;
                actions::behavior(self.ram, self.actor, 0)?;
                self.change(STATE, 0, 0x100)?;
                self.unanchor()?;
                target::request(
                    self.ram,
                    self.bodies,
                    op::AttackTarget,
                    [self.actor, self.scene.stage, hooks.negative, hooks.positive],
                )?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(141, 4)?;
                self.phase(1)?;
            }
            1 if self.read::<i32>(FRAME)? > 28 => match resume {
                VOICE => return self.dive(FIRST, false),
                FIRST => return self.dive(SECOND, false),
                SECOND => return self.call_out(SOUND, 52),
                SOUND => self.phase(2)?,
                _ => return self.call_out(VOICE, 15),
            },
            2 if self.has(FLAGS, ENDED)? => {
                self.write(STATE, 2u32)?;
                actions::release(self.ram, self.actor, false)?;
                let blends = self.kind::<u32>(16)?;
                let i = u32::from(self.read::<u8>(LANDING)?);
                let frames = self.ram.read::<u16>(blends + i * 4 + 2)?;
                self.play(135, frames.into())?;
                self.action(16)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn seal_landing(&mut self) -> Result<()> {
        if !self.has(FLAGS, 0x20000)? {
            return Ok(());
        }
        self.change(STATE, 0x200, 0)?;
        self.change(FLAGS, 0x60100, 0)?;
        self.write(POSITION + 4, self.read::<f32>(684)?)?;
        self.play(106, 5)?;
        self.phase(3)?;
        self.change(MOTION, 1, 0)?;
        self.stop_motion()?;
        let hooks = self.seal_hooks()?;
        if self.read::<f32>(668)? - self.read::<f32>(POSITION + 4)? < -180. {
            self.write(CAMERA, 45i32)?;
            self.write(EVENTS, hooks.fall)
        } else {
            self.write(EVENTS, hooks.landing)
        }
    }

    pub(in crate::actors::player) fn seal_air(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                if resume != CEILING {
                    if self.has(FLAGS, 0x400000)? {
                        self.write(HEADING, wrap(self.read::<f32>(HEADING)? + PI))?;
                    }
                    self.change(STATE, 0, 0x100)?;
                    self.change(FLAGS, 0x20100, 0x140080)?;
                    self.play(105, 0)?;
                    self.change(MOTION, 0, 1)?;
                    self.write(POSITION, self.read::<[f32; 3]>(STAGE_POSITION)?)?;
                    return Ok(CEILING);
                }
                self.phase(1)?;
            }
            1 | 2 => {
                if self.read::<i16>(PHASE)? == 1 && self.read::<f32>(MOTION_FRAME)? >= 8. {
                    match resume {
                        FIRST => return self.call_out(SOUND, 52),
                        SOUND => {
                            self.phase(2)?;
                            return self.call_out(VOICE, 16);
                        }
                        _ => return self.dive(FIRST, true),
                    }
                }
                self.seal_landing()?;
            }
            3 => {
                if resume == 0 {
                    return self.events(self.read(EVENTS)?);
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(FLAGS, 0x80, 0)?;
                    self.finish(8)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
