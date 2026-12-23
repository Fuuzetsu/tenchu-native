//! Idle and running check attacks and jumps in different orders. A failed
//! grab can still start a block, and a failed item use can still attack.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Idle,
    Versus,
    Moving,
    Flying,
}

impl Player<'_, '_> {
    fn grab(&mut self, resume: u32, success: bool) -> Result<Option<u32>> {
        if resume <= PLAY && self.has(RECENT, B)? && self.available(76)? {
            let forced = self.kind::<u8>(0)? == 87 && self.has(1196, 0x30000)?;
            return Ok(Some(if forced { COMMAND_GRAB } else { GRAB }));
        }
        if matches!(resume, GRAB | COMMAND_GRAB) && success {
            if resume == COMMAND_GRAB
                && self.read::<u32>(1164)? == self.actor
                && equipment(self.ram, self.actor)? != 17
            {
                let other = self.read::<u32>(1160)?;
                let first = actions::handler(self.ram, self.actor, 20, 52)?;
                let second = actions::handler(self.ram, self.actor, 20, 53)?;
                self.write(UPDATE, first)?;
                self.ram.write(other + UPDATE, bytes_of(&second))?;
            }
            return Ok(Some(1));
        }
        Ok(None)
    }

    fn feign(&mut self) -> Result<bool> {
        let id = u32::from(self.read::<u8>(915)?);
        if crate::arena::is_player(id as u8)
            && self.ram.read::<u16>(self.scene.skills + id * 2)? & 2 != 0
            && self.has(RECENT, LEFT)?
            && self.has(1196, 0x30000)?
        {
            self.action(21)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn crouch(&mut self) -> Result<()> {
        self.play(135, 4)?;
        self.action(16)
    }

    pub(super) fn back_attack(&self) -> Result<bool> {
        use crate::actors::chain;
        Ok(self.back_special
            && target::player(self.ram, self.actor)?
            && !self.has(HELD, LEFT | WHITE | B)?
            && !self.has(STATE, 0x200)?
            && self.kind::<u8>(0)? <= 2
            && !matches!(equipment(self.ram, self.actor)?, 5 | 17 | 21)
            && chain::beyond(self.ram, self.actor, chain::REVERSE)?)
    }

    fn stick_turn(&mut self) -> Result<()> {
        if self.read::<i16>(STICK_SPEED)? > 0 {
            self.write(HEADING, self.read::<f32>(STICK)?)?;
        }
        Ok(())
    }

    fn common_input(&mut self, mode: Mode, resume: u32, success: bool) -> Result<Option<u32>> {
        match resume {
            CLING => {
                if !success {
                    self.crouch()?;
                }
                return Ok(Some(1));
            }
            ITEM => return Ok(success.then_some(1)),
            ATTACK => return Ok(None),
            _ => {}
        }
        if let Some(command) = self.grab(resume, success)? {
            return Ok(Some(command));
        }
        if self.has(HELD, B)? && (mode == Mode::Flying || self.available(1)?) {
            self.action(1)?;
            return Ok(Some(1));
        }
        if mode == Mode::Flying {
            return Ok(None);
        }
        if mode != Mode::Versus && self.feign()? {
            return Ok(Some(1));
        }
        if self.has(HELD, LEFT)? {
            if mode == Mode::Moving {
                if self.has(FLAGS, 64)? {
                    fall::offset(self.ram, self.actor, self.actor + MODEL + 112)?;
                    self.change(FLAGS, 64, 0)?;
                }
                if self.has(RECENT, X)? {
                    return Ok(Some(ATTACK));
                }
            }
            return Ok(Some(CLING));
        }
        if mode != Mode::Moving && self.read::<i16>(STICK_SPEED)? > 0 && !self.has(HELD, WHITE)? {
            self.action(5)?;
            return Ok(Some(1));
        }
        Ok(self.has(RECENT, Y)?.then_some(ITEM))
    }

    pub(super) fn moving_input(
        &mut self,
        locked: bool,
        flight: bool,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        let mode = if flight { Mode::Flying } else { Mode::Moving };
        if let Some(command) = self.common_input(mode, resume, success)? {
            return Ok(command);
        }
        if resume == ATTACK {
            if !success {
                if !flight && self.has(HELD, LEFT)? {
                    self.action(18)?;
                } else {
                    if !locked && (flight || !self.back_attack()?) {
                        self.stick_turn()?;
                    }
                    self.action(60)?;
                }
            }
            return Ok(1);
        }
        if self.has(RECENT, X)? {
            return Ok(ATTACK);
        }
        if self.has(RECENT, A)? {
            if !locked {
                self.stick_turn()?;
            }
            self.action(if flight {
                30
            } else if locked {
                19
            } else {
                31
            })?;
            return Ok(1);
        }
        Ok(0)
    }

    pub(super) fn idle_input(&mut self, short: bool, resume: u32, success: bool) -> Result<u32> {
        let mode = if short { Mode::Versus } else { Mode::Idle };
        if let Some(command) = self.common_input(mode, resume, success)? {
            return Ok(command);
        }
        if resume == ATTACK {
            if !success {
                self.stick_turn()?;
                self.action(60)?;
            }
            return Ok(0);
        }
        let speed = self.read::<i16>(STICK_SPEED)?;
        let locked = self.has(HELD, RIGHT)?;
        if locked {
            if speed > 0 && !self.has(HELD, WHITE)? {
                if self.has(HELD, A)? {
                    self.action(19)?;
                    return Ok(0);
                }
            } else if self.has(RECENT, A)? {
                self.action(36)?;
                return Ok(0);
            }
        } else if self.has(RECENT, A)? {
            if speed == 0 || self.has(HELD, WHITE)? {
                self.action(30)?;
            } else {
                self.write(HEADING, self.read::<f32>(STICK)?)?;
                self.action(31)?;
            }
            return Ok(0);
        }
        if self.has(RECENT, X)? {
            if !short {
                return Ok(ATTACK);
            }
            self.action(60)?;
            return Ok(0);
        }
        if self.face(0.41887903)? == 0 {
            let old = self.read::<u32>(ANIMATION)?;
            let mut clip = u32::from(old == 1);
            if locked && self.scene.camera == 0 {
                clip = self.manual_turn()?.unwrap_or(clip);
            }
            if old != clip {
                self.play(clip, 8)?;
            }
        }
        Ok(0)
    }

    pub(super) fn dodge_input(&mut self, resume: u32, success: bool) -> Result<Option<u32>> {
        if resume == ATTACK {
            if !success {
                self.action(60)?;
            }
            return Ok(Some(0));
        }
        if let Some(command) = self.grab(resume, success)? {
            return Ok(Some(command));
        }
        if self.has(HELD, LEFT)? {
            self.crouch()?;
        } else if self.has(RECENT, X)? {
            return Ok(Some(ATTACK));
        } else if !air::steer::jump_input(self.ram, self.actor, self.scene.skills)? {
            return Ok(None);
        }
        Ok(Some(0))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn jump_before_attack_at_rest_but_attack_first_on_the_move() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let actor = 64;
        ram.write(actor + 816, bytes_of(&2048u32))?;
        ram.write(2048 + 20, bytes_of(&2100u32))?;
        ram.write(actor + RECENT, bytes_of(&(A | X)))?;
        let mut player = Player {
            assist: None,
            ram: &mut ram,
            actor,
            world: 3000,
            custom_gait: None,
            stride_percent: 100,
            back_special: false,
            fists: false,
            rig: &Rig::default(),
            views: &Default::default(),
            rng: &mut crate::random::Random(0),
            backward: &Default::default(),
            bodies: &Contacts::default(),
            scene: Scene::zeroed(),
        };
        player.idle_input(false, 0, false)?;
        assert_eq!(player.read::<u32>(808)?, 30);
        player.write(STICK_SPEED, 2i16)?;
        player.write(STICK, 1.25f32)?;
        assert_eq!(player.moving_input(false, false, 0, false)?, ATTACK);
        assert_eq!(player.read::<f32>(HEADING)?, 0.);
        player.moving_input(false, false, ATTACK, false)?;
        assert_eq!(player.read::<u32>(808)?, 60);
        assert_eq!(player.read::<f32>(HEADING)?, 1.25);
        Ok(())
    }
}
