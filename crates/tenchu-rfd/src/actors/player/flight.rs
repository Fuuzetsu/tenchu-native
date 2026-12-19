//! Model 43's flight lets the actor fire without interrupting thrust.
//! Fuel stays at 400 until the first use and drains even while coasting.
use super::*;
use std::f32::consts::FRAC_PI_6;

pub(super) const SHOTS: u32 = 159;
const THRUST: u32 = 160;
const FUEL: u32 = 924;
const SPEED: u32 = 888;
const ACCELERATION: u32 = 880;
const FIRE: u32 = 1808;
const DELAY: u32 = 1212;
const TURN: f32 = 0.05235988;

impl Player<'_, '_> {
    pub(super) fn em08_idle(&mut self, resume: u32, success: bool) -> Result<u32> {
        if resume == 0 && self.read::<i16>(PHASE)? == 0 {
            actions::behavior(self.ram, self.actor, 0)?;
            self.write(STATE, 0u32)?;
            self.reset()?;
            self.phase(1)?;
        }
        let event = self.moving_input(self.has(HELD, RIGHT)?, true, resume, success)?;
        if event > 1 {
            return Ok(event);
        }
        if self.read::<i16>(STICK_SPEED)? > 0 && !self.has(HELD, WHITE)? {
            self.action(5)?;
        } else if self.face(0.41887903)? == 0 {
            let current = self.read::<u32>(ANIMATION)?;
            let mut clip = u32::from(current == 1);
            if self.has(HELD, RIGHT)? && self.scene.camera == 0 {
                match self.read::<i8>(840)? {
                    ..=0 => {
                        self.turn(-0.02617994)?;
                        clip = 3;
                    }
                    7.. => {
                        self.turn(0.02617994)?;
                        clip = 4;
                    }
                    _ => {}
                }
            }
            if clip != current {
                self.play(clip, 8)?;
            }
        }
        Ok(0)
    }

    fn air_burst(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i32>(FIRE)? {
            0 if self.has(832, X)? => {
                self.play(118, 8)?;
                self.write(FIRE, 1i32)?;
            }
            1 => {
                if resume == 0 {
                    return self.motion_events(11);
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(119, 0)?;
                    self.write(DELAY, 0i16)?;
                    self.write(FIRE, 2i32)?;
                }
            }
            2 => {
                if resume == 0 {
                    let timer = self.read::<i16>(DELAY)?;
                    self.write(DELAY, timer.wrapping_add(1))?;
                    if timer % 10 == 0 {
                        return Ok(SHOTS);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(120, 0)?;
                    self.write(FIRE, 3i32)?;
                }
            }
            3 if self.has(FLAGS, ENDED)? => {
                self.play(0, 0)?;
                self.write(FIRE, 0i32)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn thrust(&mut self) -> Result<bool> {
        let speed = self.read::<f32>(SPEED)?;
        self.write(636, -speed)?;
        self.change(FLAGS, 0x40000, if -speed > 0. { 0x40000 } else { 0 })?;
        let fuel = self.read::<f32>(FUEL)?;
        if self.has(HELD, A)? && fuel > 0. {
            self.write(SPEED, (speed + 2.).min(2.))?;
            self.write(FUEL, fuel - 2.)?;
            return Ok(true);
        }
        self.write(SPEED, speed - self.read::<f32>(ACCELERATION)?)?;
        if (0.0..400.).contains(&fuel) {
            self.write(FUEL, fuel - 1.)?;
        }
        Ok(false)
    }

    pub(super) fn em08_flight(&mut self, resume: u32) -> Result<u32> {
        if resume != THRUST {
            match self.read::<i16>(PHASE)? {
                0 => {
                    self.write(STATE, 0x200u32)?;
                    self.write(CAMERA, 14i32)?;
                    self.change(FLAGS, 0, 0x80)?;
                    self.change(MOTION, 0, 1)?;
                    self.write(FUEL, 400f32)?;
                    self.write(SPEED, 2f32)?;
                    self.write(ACCELERATION, 0.585f32)?;
                    self.play(0, 0)?;
                    self.write(MODEL + 128, FRAC_PI_6)?;
                    self.write(FIRE, 0i32)?;
                    self.phase(1)?;
                    return Ok(0);
                }
                1 if self.has(FLAGS, 0x20000)? => {
                    self.stop_motion()?;
                    self.change(FLAGS, 0x60000, 0)?;
                    self.change(STATE, 0x200, 0)?;
                    self.write(MODEL + 128, 0f32)?;
                    self.play(70, 0)?;
                    self.phase(2)?;
                    return Ok(0);
                }
                1 => {
                    let event = self.air_burst(resume)?;
                    if event != 0 {
                        return Ok(event);
                    }
                }
                2 => {
                    if resume == 0 {
                        return self.events(self.scene.args[0]);
                    }
                    if self.has(FLAGS, ENDED)? {
                        self.rest(4)?;
                    }
                    return Ok(0);
                }
                _ => {}
            }
            if self.thrust()? {
                return Ok(THRUST);
            }
        }
        self.face(TURN)?;
        if self.read::<i16>(STICK_SPEED)? > 0 {
            let angle = wrap(self.read::<f32>(STICK)? - self.read::<f32>(HEADING)?);
            if !self.has(HELD, RIGHT)? {
                self.turn(angle.clamp(-TURN, TURN))?;
            }
            let direction = wrap(angle + self.read::<f32>(HEADING)?);
            strikes::movement(self.ram, self.actor, direction, 3.)?;
        }
        Ok(0)
    }
}
