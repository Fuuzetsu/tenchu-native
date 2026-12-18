use super::{stride::Direction, *};

const DECAY: u32 = 884;
const DRAG: u32 = 892;
const TIME: u32 = 1212;
const RELATIVE: u32 = WORK + 12;

impl Player<'_, '_> {
    pub(super) fn channel(&mut self, slot: u32, index: u32, option: u32) -> Result<()> {
        channels::request(
            self.ram,
            self.expressions,
            op::PlayChannel,
            [self.actor + MODEL, slot, index, option],
        )?;
        Ok(())
    }

    pub(super) fn block(&mut self, resume: u32, success: bool) -> Result<u32> {
        if resume == CLING {
            if !success {
                self.crouch()?;
            }
            return Ok(0);
        }
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.channel(1, 3, 1)?;
            self.write(CAMERA, 0u32)?;
            self.change(FLAGS, 0, 32)?;
            self.write(STATE, 0u32)?;
            self.play(65, 4)?;
            self.phase(1)?;
            phase = 1;
        }
        if phase == 1 {
            if self.has(FLAGS, BLENDING)? {
                if air::steer::dual(self.ram, self.actor, self.scene.skills)? {
                    return Ok(0);
                }
            } else {
                if self.kind::<u8>(0)? == 90 {
                    strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                }
                self.phase(2)?;
            }
        }
        if phase <= 2 && !self.has(HELD, B)? {
            self.rest(6)?;
            self.channel(1, 2, 1)?;
            return Ok(0);
        }
        Ok(if self.has(HELD, LEFT)? { CLING } else { 0 })
    }

    fn sliding(&mut self, clip: u32, speed: f32, drag: f32, next: i16) -> Result<()> {
        self.play(clip, 0)?;
        self.write(DECAY, speed)?;
        self.write(DRAG, drag)?;
        self.phase(next)
    }

    pub(super) fn dash(&mut self, resume: u32, success: bool) -> Result<u32> {
        if resume != PLAY {
            match self.read::<i16>(PHASE)? {
                0 => {
                    actions::behavior(self.ram, self.actor, 0)?;
                    self.write(CAMERA, 2u32)?;
                    self.play(20, 0)?;
                    self.change(MOTION, 1, 0)?;
                    self.phase(1)?;
                    return Ok(0);
                }
                1 => {
                    if self.has(FLAGS, ENDED)? {
                        self.sliding(21, 18., 0.98, 2)?;
                        self.write(TIME, if self.scene.pal != 0 { 25i16 } else { 30 })?;
                    }
                    return Ok(0);
                }
                2 => {
                    let left = self.read::<i16>(TIME)?.wrapping_sub(1);
                    self.write(TIME, left)?;
                    if left < 0 || self.has(RECENT, B)? {
                        self.sliding(22, 13., 0.93, 3)?;
                    } else {
                        target::request(
                            self.ram,
                            self.bodies,
                            op::StickTurn,
                            [self.actor, 0.017453292f32.to_bits(), 0, 0],
                        )?;
                    }
                    return self.events(self.scene.scripts[4]);
                }
                3 => {
                    if resume == STEALTH {
                        if success {
                            return Ok(0);
                        }
                    } else if self.has(RECENT, X)? {
                        return Ok(STEALTH);
                    }
                    if self.has(FLAGS, ENDED)? {
                        self.rest(0)?;
                        return Ok(0);
                    }
                    return self.events(self.scene.scripts[5]);
                }
                _ => {}
            }
        }
        let speed = self.read::<f32>(DECAY)?;
        strikes::movement(self.ram, self.actor, self.read(HEADING)?, speed)?;
        self.write(DECAY, speed * self.read::<f32>(DRAG)?)?;
        Ok(0)
    }

    fn start_dodge(&mut self) -> Result<bool> {
        actions::behavior(self.ram, self.actor, 0)?;
        self.write(CAMERA, 0u32)?;
        self.change(FLAGS, 0, 32)?;
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        self.write(WORK + 8, self.read::<f32>(STICK)?)?;
        if self.read::<u32>(LOCK)? != 0 {
            self.play(8, 4)?;
            self.phase(3)?;
            return Ok(false);
        }
        self.write(LANDING, 0u8)?;
        if air::steer::dual(self.ram, self.actor, self.scene.skills)? {
            self.stop_motion()?;
            return Ok(false);
        }
        self.write(1410, if self.scene.pal != 0 { 8i16 } else { 10 })?;
        self.write(1375, 0u8)?;
        self.phase(1)?;
        Ok(true)
    }

    fn evade_motion(&mut self, resume: u32, success: bool) -> Result<u32> {
        if resume == PLAY {
            if self.has(FLAGS, ENDED)? {
                self.finish(self.read(LANDING)?)?;
            }
            return Ok(0);
        }
        if resume == 0 {
            self.face(0.10471976)?;
        }
        let frame = self.read::<i32>(MODEL + 96)?;
        if frame >= 23 {
            self.change(FLAGS, 32, 0)?;
            if let Some(command) = self.dodge_input(resume, success)? {
                return Ok(command);
            }
        }
        if frame < 25 {
            let axis = wrap(self.read::<f32>(RELATIVE)? + self.read::<f32>(HEADING)?);
            let speed = self.read::<f32>(WORK)?;
            strikes::movement(self.ram, self.actor, axis, speed)?;
            self.write(WORK, speed * 0.96)?;
        }
        if self.read::<u32>(ANIMATION)? == 16 && self.has(RECENT, X)? && self.available(59)? {
            self.action(59)?;
            return Ok(0);
        }
        self.events(self.read(EVENTS)?)
    }

    pub(super) fn evade(&mut self, resume: u32, success: bool) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                if !self.start_dodge()? {
                    return Ok(0);
                }
            }
            1 => {}
            2 => return self.evade_motion(resume, success),
            3 => {
                if self.face(0.41887903)? != 1 {
                    self.phase(1)?;
                }
                return Ok(0);
            }
            _ => return Ok(0),
        }
        let relative = wrap(self.read::<f32>(WORK + 8)? - self.read::<f32>(HEADING)?);
        self.write(RELATIVE, relative)?;
        let (clip, blend, script) = match Direction::from_angle(relative) {
            Direction::Forward => (16, 22u8, 0),
            Direction::Left => (19, 25, 2),
            Direction::Right => (18, 24, 1),
            Direction::Back => (17, 23, 3),
        };
        self.write(WORK, 12f32)?;
        self.write(LANDING, blend)?;
        self.write(EVENTS, self.scene.scripts[script])?;
        self.play(clip, 4)?;
        self.phase(2)?;
        // The first displacement is on the tick that starts the clip.
        self.evade_motion(resume, success)
    }
}
