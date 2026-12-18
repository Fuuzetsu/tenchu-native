//! Jumps from cover use the drop integrator and keep their launch axis
//! even if the view turns back toward a locked target.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

const SPEED: u32 = 1780;
const AXIS: u32 = 1784;
const AIR_STRIKE: u32 = 15;
const CLING: u32 = 16;
const GROUND_STRIKE: u32 = 17;

impl Air<'_, '_> {
    fn leave_cover(&mut self, scene: &Scene, a: u32, direction: usize) -> Result<()> {
        let ram = &mut *self.ram;
        if ram.read::<u32>(a + STATE)? & 8 != 0 {
            let slot = ram.read::<u32>(a + 936)?;
            let camera = ram.read::<u32>(slot)?;
            let yaw = math::wrap(ram.read::<f32>(camera + 20)? + PI);
            ram.write(a + HEADING, bytes_of(&yaw))?;
            flags(ram, a + STATE, 8, 0)?;
        }
        let yaw = ram.read::<f32>(a + HEADING)?;
        let axis = match direction {
            0 => yaw,
            1 => math::wrap(yaw - FRAC_PI_2),
            2 => math::wrap(yaw + FRAC_PI_2),
            _ => math::wrap(yaw - PI),
        };
        ram.write(a + EVENTS, bytes_of(&scene.scripts[13 + direction]))?;
        ram.write(a + AXIS, bytes_of(&axis))?;
        if ram.read::<u32>(a + FLAGS)? & 0x100 != 0 {
            let view = ram.read::<f32>(a + 1188)?;
            ram.write(a + HEADING, bytes_of(&view))?;
            flags(ram, a + FLAGS, 0x100, 0)?;
        }
        flags(ram, a + STATE, 0, 2)?;
        flags(ram, a + FLAGS, 0, 32)?;
        let clip = [142, 144, 145, 143][direction];
        self.play(scene, a, clip, 1)?;
        let ayame = motion::clip(self.ram, a, false, clip)?[2] == 6;
        let (speed, drag) = if ayame {
            (15.5f32, 0.935f32)
        } else {
            (7., 0.99)
        };
        self.ram.write(a + SPEED, bytes_of(&speed))?;
        self.ram.write(a + 880, bytes_of(&[0.2f32, drag, 7.]))?;
        actions::start(self.ram, a)?;
        self.ram.write(a + PHASE, bytes_of(&1i16))
    }

    fn wall_strike(&mut self, scene: &Scene, a: u32, airborne: bool, success: bool) -> Result<()> {
        if !success {
            flags(self.ram, a + STATE, 2, 0)?;
            actions::set(self.ram, a, if airborne { 54 } else { 18 })?;
            if airborne {
                self.ram.write(a + 784, bytes_of(&scene.advance))?;
                self.ram.write(a + 1212, bytes_of(&-1i16))?;
            }
        }
        if !airborne {
            flags(self.ram, a + MOTION, 1, 0)?;
        }
        Ok(())
    }

    pub(super) fn wall_jump(
        &mut self,
        scene: &Scene,
        a: u32,
        kind: u32,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        match resume {
            AIR_STRIKE | GROUND_STRIKE => {
                self.wall_strike(scene, a, resume == AIR_STRIKE, success)?;
                return Ok(0);
            }
            CLING => {
                if !success {
                    actions::set(self.ram, a, 16)?;
                }
                return Ok(0);
            }
            _ => {}
        }
        match self.ram.read::<i16>(a + PHASE)? {
            0 => {
                let direction = match kind {
                    op::WallJump => 0,
                    op::WallJumpLeft => 1,
                    op::WallJumpRight => 2,
                    op::WallJumpBack => 3,
                    _ => unreachable!(),
                };
                self.leave_cover(scene, a, direction)?;
            }
            1 => {
                if resume == 0 {
                    if self.ram.read::<i32>(a + MODEL + 96)? >= 32 {
                        let air = self.ram.read::<u32>(a + STATE)? & 0x200 != 0;
                        let buttons = self.ram.read::<u32>(a + if air { 824 } else { 828 })?;
                        if buttons & 0x400 != 0 {
                            return Ok(if air { AIR_STRIKE } else { GROUND_STRIKE });
                        }
                    }
                    return Ok(PLAY_EVENTS);
                }
                let speed = self.ram.read(a + 888)?;
                match actions::step(self.ram, a, op::JumpDrop, speed, 0.2, scene.pal != 0)? {
                    1 => {
                        actions::finish(self.ram, a)?;
                        self.play(scene, a, 135, 0)?;
                        flags(self.ram, a + MOTION, 1, 0)?;
                        flags(self.ram, a + FLAGS, 0, 0x80)?;
                        if self.ram.read::<u32>(a + 824)? & 0x4000 != 0
                            && self.ram.read::<u32>(a + 808)? != 65
                        {
                            return Ok(CLING);
                        }
                        actions::set(self.ram, a, 16)?;
                        return Ok(0);
                    }
                    2 => {
                        actions::set(self.ram, a, 28)?;
                        return Ok(0);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        let [frame, last] = self.ram.read::<[f32; 2]>(a + MOTION + 4)?;
        if frame > last * 0.5 {
            flags(self.ram, a + FLAGS, 0x80, 0)?;
        }
        let [speed, axis] = self.ram.read::<[f32; 2]>(a + SPEED)?;
        let air = self.ram.read::<u32>(a + STATE)? & 0x200 != 0;
        strikes::movement(self.ram, a, axis, if air { speed * 0.3 } else { speed })?;
        let drag = self.ram.read::<f32>(a + 884)?;
        self.ram.write(a + SPEED, bytes_of(&(speed * drag)))?;
        Ok(0)
    }
}
