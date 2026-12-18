//! A crouched strafe builds speed from the current frame before switching
//! clips. The jump sectors are inclusive at different angles than evasion.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, PI};

const ALIGN_PHASE: u32 = WORK + 4;
const REVERSE: u32 = WORK + 30;
const FRAME: u32 = MODEL + 96;
const WALL: u32 = 8;
const FLIPPED: u32 = 0x400000;

fn jump(delta: f32) -> u32 {
    if (-FRAC_PI_4..=FRAC_PI_4).contains(&delta) {
        64
    } else if delta > FRAC_PI_4 && delta <= 3. * FRAC_PI_4 {
        67
    } else if (-3. * FRAC_PI_4..-FRAC_PI_4).contains(&delta) {
        66
    } else {
        65
    }
}

impl Player<'_, '_> {
    fn approach(&mut self, axis: f32) -> Result<()> {
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, approach) as u32,
            bytes_of(&axis),
        )
    }

    fn strafe_low(&mut self, axis: f32) -> Result<()> {
        let frame = self.read::<i32>(FRAME)?;
        if frame < 50 {
            strikes::movement(self.ram, self.actor, axis, frame as f32 * 0.10471976 * 0.5)?;
        }
        Ok(())
    }

    fn crouch_clip(&mut self, clip: u32) -> Result<u32> {
        if self.read::<u32>(ANIMATION)? != clip {
            self.play(clip, 8)?;
        }
        self.events(self.read(EVENTS)?)
    }

    fn walk_low(&mut self) -> Result<u32> {
        if self.read::<i16>(STICK_SPEED)? == 0 {
            self.crouch()?;
            return Ok(0);
        }
        if self.read::<i16>(PHASE)? == 0 {
            self.write(STATE, 2u32)?;
            self.change(MOTION, 1, 0)?;
            self.phase(1)?;
            self.write(ALIGN_PHASE, 0i16)?;
        }
        if self.face(0.10471976)? == 0 {
            match self.read::<i8>(840)? {
                ..=0 => self.turn(-0.02617994)?,
                7.. => self.turn(0.02617994)?,
                _ => {}
            }
        }
        let yaw = self.read::<f32>(HEADING)?;
        let last = self.read::<f32>(928)?;
        let delta = wrap(last - PI).abs();
        if delta < FRAC_PI_6 {
            self.write(CAMERA, 7u32)?;
            self.write(EVENTS, self.scene.scripts[8])?;
            self.approach(yaw)?;
            strikes::movement(self.ram, self.actor, yaw, 2.2)?;
            if self.scene.display & 4 != 0 {
                strikes::movement(self.ram, self.actor, yaw, 20.)?;
            }
            return Ok(ALIGN);
        }
        let negative = last < 0.;
        if delta < 1.9198623 || (delta < 2.6179938 && self.has(HELD, RIGHT)?) {
            self.write(ALIGN_PHASE, 0i16)?;
            let (clip, script, axis) = if negative {
                (138, 8, wrap(yaw - FRAC_PI_2))
            } else {
                (139, 9, wrap(yaw + FRAC_PI_2))
            };
            self.write(EVENTS, self.scene.scripts[script])?;
            self.approach(axis)?;
            self.write(CAMERA, 7u32)?;
            self.strafe_low(axis)?;
            self.crouch_clip(clip)
        } else {
            if delta < 2.6179938 {
                let turn = if negative { -0.02617994 } else { 0.02617994 };
                self.write(CAMERA, 8u32)?;
                self.write(EVENTS, self.scene.scripts[10])?;
                self.turn(if self.scene.pal != 0 {
                    turn * 6. / 5.
                } else {
                    turn
                })?;
                self.approach(turn)?;
            } else {
                self.write(CAMERA, 7u32)?;
                self.write(EVENTS, self.scene.scripts[9])?;
                strikes::movement(self.ram, self.actor, yaw, -1.5)?;
                self.approach(wrap(yaw - PI))?;
            }
            self.crouch_clip(137)
        }
    }

    fn crouch_facing(&mut self) -> Result<()> {
        if self.read::<u8>(915)? < 2 && self.face(0.41887903)? == 0 {
            let turning = self.scene.camera == 0 && self.manual_turn()?.is_some();
            let clip = if turning { 137 } else { 135 };
            if self.read::<u32>(ANIMATION)? != clip {
                self.play(clip, 8)?;
            }
        }
        Ok(())
    }

    fn crouch_attack(&mut self, success: bool, walking: bool) -> Result<u32> {
        if !success {
            if walking {
                self.change(STATE, 2, 0)?;
            }
            self.action(18)?;
        }
        Ok(0)
    }

    pub(super) fn sneak(&mut self, service: u32, resume: u32, success: bool) -> Result<u32> {
        let walk = service == op::CrouchWalk;
        let enemy = service == op::CrouchGuard;
        match resume {
            0 if walk => return self.walk_low(),
            0 if self.read::<i16>(PHASE)? == 0 => {
                self.write(CAMERA, 6u32)?;
                if enemy {
                    self.change(STATE, 0, 2)?;
                    self.change(FLAGS, 32, 0)?;
                    self.write(ALIGN_PHASE, 0i16)?;
                } else {
                    self.change(MOTION, 1, 0)?;
                    self.write(STATE, 2u32)?;
                    self.change(FLAGS, 0x120, 0)?;
                }
                self.phase(1)?;
            }
            ALIGN => {
                if self.scene.aligned == 2 {
                    self.action(8)?;
                    return Ok(0);
                }
                return self.crouch_clip(136);
            }
            ATTACK => return self.crouch_attack(success, walk),
            DRAG | ITEM if success => return Ok(0),
            RECLING => return Ok(0),
            _ => {}
        }
        if resume <= PLAY {
            if !self.has(HELD, LEFT)? {
                self.rest(4)?;
                return Ok(0);
            }
            if !enemy && self.has(RECENT, B)? {
                return Ok(DRAG);
            }
        }
        if resume != ITEM {
            if walk && self.has(RECENT, A)? {
                let delta = wrap(self.read::<f32>(STICK)? - self.read::<f32>(HEADING)?);
                self.action(jump(delta))?;
                return Ok(0);
            }
            if self.has(RECENT, Y)? {
                if enemy {
                    self.change(STATE, WALL, 0)?;
                }
                return Ok(ITEM);
            }
        }
        if self.has(RECENT, X)? {
            return Ok(ATTACK);
        }
        if enemy {
            return Ok(0);
        }
        if !walk {
            if self.read::<i16>(STICK_SPEED)? > 0 {
                self.action(12)?;
                return Ok(0);
            }
            if self.has(RECENT, A)? {
                self.action(17)?;
                return Ok(0);
            }
        }
        let id = u32::from(self.read::<u8>(915)?);
        if id < 2
            && self.ram.read::<u16>(self.scene.skills + 2 * id)? & 0x400 != 0
            && self.has(HELD, LEFT)?
            && self.has(RECENT, B)?
        {
            self.action(55)?;
        } else if walk {
            if self.scene.aligned == 0 && self.read::<u32>(ANIMATION)? != 137 {
                return Ok(RECLING);
            }
        } else {
            self.crouch_facing()?;
        }
        Ok(0)
    }

    fn step_low(&mut self, direction: u32) -> Result<()> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.change(STATE, 0, 2)?;
                self.play(136 + direction, 8)?;
                self.phase(1)?;
            }
            1 if self.read::<u32>(ANIMATION)? == 135 || !self.has(FLAGS, BLENDING)? => {
                self.phase(2)?
            }
            _ => {}
        }
        if self.has(FLAGS, ENDED)? {
            self.change(STATE, WALL, 0)?;
        }
        if !self.has(HELD, LEFT)? {
            self.rest(4)?;
        } else if self.has(RECENT, A)? {
            self.action(17)?;
        } else if !self.has(HELD, 1 << direction)? {
            self.crouch()?;
        }
        Ok(())
    }

    pub(super) fn low_direction(
        &mut self,
        service: u32,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        let dir = match service {
            op::CrouchForward => 0,
            op::CrouchBack => 1,
            op::CrouchLeft => 2,
            op::CrouchRight => 3,
            _ => unreachable!(),
        };
        match resume {
            ATTACK => return self.crouch_attack(success, false),
            ITEM | RECLING if success => return Ok(0),
            0 if dir < 2 => {
                self.step_low(dir)?;
                if dir == 0 {
                    return Ok(ALIGN);
                }
            }
            ALIGN if self.scene.aligned != 0 => {
                self.change(STATE, WALL, 0)?;
                self.action(8)?;
                return Ok(0);
            }
            _ => {}
        }
        if !matches!(resume, PLAY | RECLING) {
            if resume != ITEM && self.has(RECENT, Y)? {
                self.change(STATE, WALL, 0)?;
                return Ok(ITEM);
            }
            if self.has(RECENT, X)? {
                return Ok(ATTACK);
            }
            if dir != 0 {
                if self.has(HELD, if dir == 1 { 12 } else { 2 })? {
                    self.change(STATE, WALL, 0)?;
                    self.action(11)?;
                    return Ok(0);
                }
                let yaw = self.read::<f32>(HEADING)?;
                let angle = match dir {
                    1 => -PI,
                    2 => -FRAC_PI_2,
                    _ => FRAC_PI_2,
                };
                let axis = wrap(yaw + angle);
                self.approach(axis)?;
                self.scene.approach = axis;
                if dir >= 2 {
                    self.step_low(dir)?;
                }
                if !self.has(FLAGS, BLENDING)? && !self.has(STATE, WALL)? {
                    return Ok(RECLING);
                }
            }
        }
        let phase = self.read::<i16>(PHASE)?;
        if resume != PLAY && phase == 2 {
            return self.events(self.scene.scripts[8 + (dir % 2) as usize]);
        }
        if dir >= 2 {
            self.strafe_low(self.scene.approach)?;
        } else if phase >= 1 {
            strikes::movement(
                self.ram,
                self.actor,
                self.read(HEADING)?,
                if dir == 0 { 1.5 } else { -1.5 },
            )?;
        }
        if self.has(RECENT, A)? {
            self.action(64 + dir)?;
        }
        Ok(0)
    }

    fn begin_flip(&mut self) -> Result<()> {
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        if self.has(FLAGS, FLIPPED)? {
            self.turn(PI)?;
        }
        self.change(STATE, WALL, 0)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.change(FLAGS, 0, 32)?;
        let blend = if !self.has(STATE, 2)? && !self.has(FLAGS, FLIPPED)? {
            4
        } else {
            0
        };
        self.play(140, blend)?;
        self.change(FLAGS, FLIPPED, 0)?;
        self.phase(1)?;
        let ayame = motion::clip(self.ram, self.actor, false, 140)?[2] == 6;
        self.write(ALIGN_PHASE, if ayame { 15i16 } else { 23 })?;
        self.write(REVERSE, if ayame { 23i16 } else { 30 })?;
        self.write(888, 6f32)?;
        self.write(880, 0.2f32)?;
        actions::start(self.ram, self.actor)
    }

    fn finish_flip(&mut self) -> Result<()> {
        self.change(MOTION, 1, 0)?;
        let [x, z] = motion::opposite(
            self.ram,
            self.actor,
            135,
            self.scene.bank[0],
            self.scene.projection,
        )?;
        self.turn(PI)?;
        actions::release(self.ram, self.actor, false)?;
        let mut position = self.read::<[f32; 4]>(MODEL + 112)?;
        position[0] -= x;
        position[2] -= z;
        self.write(MODEL + 112, position)?;
        self.play(135, 0)?;
        self.action(16)?;
        self.change(FLAGS, 0x400100, 0x80)
    }

    pub(super) fn flip(&mut self, resume: u32) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if resume == 0 {
            self.write(CAMERA, 6u32)?;
            if phase == 0 {
                self.begin_flip()?;
            } else if (1..=3).contains(&phase) {
                let frame = self.read::<i32>(FRAME)?;
                if phase == 1 && frame >= i32::from(self.read::<i16>(ALIGN_PHASE)?) {
                    self.change(FLAGS, 0x80, FLIPPED)?;
                    phase = 2;
                    self.phase(phase)?;
                }
                if phase <= 2 && frame >= i32::from(self.read::<i16>(REVERSE)?) {
                    self.write(1188, wrap(self.read::<f32>(HEADING)? + PI))?;
                    self.write(CAMERA, 10u32)?;
                    self.change(FLAGS, 0, 0x100)?;
                    self.phase(phase + 1)?;
                } else {
                    return self.events(self.scene.scripts[11]);
                }
            }
        } else {
            let speed = self.read(888)?;
            match actions::step(
                self.ram,
                self.actor,
                op::JumpDrop,
                speed,
                0.2,
                self.scene.pal != 0,
            )? {
                1 => {
                    self.finish_flip()?;
                    return Ok(0);
                }
                2 => {
                    self.action(28)?;
                    return Ok(0);
                }
                _ => {}
            }
        }
        self.change(FLAGS, 0, 16)?;
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_diagonals_jump_forward_or_sideways() {
        assert_eq!(jump(FRAC_PI_4), 64);
        assert_eq!(jump(-FRAC_PI_4), 64);
        assert_eq!(jump(FRAC_PI_4.next_up()), 67);
        assert_eq!(jump(-FRAC_PI_4.next_up()), 66);
        assert_eq!(jump(3. * FRAC_PI_4), 67);
        assert_eq!(jump(-3. * FRAC_PI_4), 66);
        assert_eq!(jump((3. * FRAC_PI_4).next_up()), 65);
    }
}
