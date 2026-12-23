//! Directional controls use button edges even when an AI routine supplies
//! the input. Backing up tests a different attack and item path from running.
use super::*;
use std::f32::consts::FRAC_PI_2;

impl Player<'_, '_> {
    pub(super) fn directional_input(
        &mut self,
        low: bool,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        match resume {
            ATTACK => {
                if !success {
                    self.action(if low || self.has(HELD, LEFT)? { 18 } else { 60 })?;
                }
                if !low {
                    self.change(FLAGS, 64, 0)?;
                }
                return Ok(1);
            }
            TAKE if success => return Ok(1),
            0 if !self.has(HELD, WHITE)? && self.has(RECENT, X)? => return Ok(ATTACK),
            0 if !low && self.has(RECENT, B)? => return Ok(TAKE),
            _ => {}
        }
        if self.has(RECENT, A)? {
            if low {
                self.action(17)?;
            } else {
                if self.has(HELD, LEFT)? {
                    self.change(STATE, 2, 0)?;
                    self.action(17)?;
                } else {
                    self.action(if self.has(FLAGS, BLENDING)? { 30 } else { 31 })?;
                }
                self.change(FLAGS, 64, 0)?;
            }
            return Ok(1);
        }
        Ok(0)
    }

    pub(super) fn run(&mut self, resume: u32, success: bool, guard: bool) -> Result<u32> {
        let item = if guard { ENEMY_ITEM } else { ITEM };
        if resume != item && resume != PLAY {
            let input = self.directional_input(false, resume, success)?;
            if input != 0 {
                return Ok(input);
            }
            if !guard && self.has(HELD, LEFT)? {
                if self.has(FLAGS, 64)? {
                    fall::offset(self.ram, self.actor, self.actor + MODEL + 112)?;
                    self.change(FLAGS, 64, 0)?;
                }
                self.crouch()?;
                return Ok(0);
            }
            if self.has(RECENT, Y)? {
                return Ok(item);
            }
        } else if resume == item && success {
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                let goal = self.kind::<f32>(44)?;
                fall::start(self.ram, self.actor, goal, 2.)?;
                self.write(784, self.scene.advance)?;
                self.change(FLAGS, 16, 0)?;
                self.write(CAMERA, 2u32)?;
                let clip = if !guard {
                    6
                } else if !self.has(1228, 0x8000)? {
                    7
                } else if self.read::<i8>(1374)? == 1 {
                    199
                } else {
                    6
                };
                self.play(clip, 8)?;
                self.phase(1)?;
                self.write(FRAMES, 0i16)?;
            }
            1 => {
                if resume != PLAY {
                    return self.motion_events(if guard && !self.has(1228, 0x8000)? {
                        17
                    } else {
                        1
                    });
                }
                if !self.has(HELD, 1)? {
                    self.finish(29)?;
                    fall::offset(self.ram, self.actor, self.actor + 632)?;
                    self.change(FLAGS, 64, 0)?;
                } else {
                    strikes::movement(self.ram, self.actor, self.read(HEADING)?, self.kind(64)?)?;
                    self.patrol_steer(self.kind(72)?, true)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn held_direction(&mut self, [clip, button, blend]: [u32; 3]) -> Result<()> {
        match self.read::<i16>(PHASE)? {
            0 if self.has(FLAGS, BLENDING)? => {}
            0 | 1 => {
                self.phase(1)?;
                self.play(clip, blend)?;
                self.phase(2)?;
            }
            2 if !self.has(HELD, button)? => self.finish(self.read(LANDING)?)?,
            _ => {}
        }
        Ok(())
    }

    pub(super) fn retreat(&mut self, resume: u32, success: bool, standard: bool) -> Result<u32> {
        if resume == 0 {
            self.write(CAMERA, 3u32)?;
            self.write(LANDING, 28u8)?;
            if standard && self.has(RECENT, A)? {
                self.action(32)?;
                return Ok(0);
            }
            if self.has(RECENT, X)? {
                self.action(if self.has(HELD, LEFT)? { 18 } else { 60 })?;
                return Ok(0);
            }
            if self.has(RECENT, B)? {
                return Ok(TAKE);
            }
        }
        if matches!(resume, TAKE | ENEMY_ITEM) && success {
            return Ok(0);
        }
        if matches!(resume, 0 | TAKE) && self.has(RECENT, Y)? {
            return Ok(ENEMY_ITEM);
        }
        if resume != PLAY {
            if self.has(HELD, LEFT)? {
                self.crouch()?;
                return Ok(0);
            }
            if standard {
                return self.events(actions::handler(self.ram, self.actor, 32, 3)?);
            }
        }
        self.held_direction([8, 2, 8])?;
        strikes::movement(self.ram, self.actor, self.read(HEADING)?, self.kind(68)?)?;
        Ok(0)
    }

    pub(super) fn backward_turn(&mut self, low: bool, resume: u32, success: bool) -> Result<u32> {
        let table = &self.backward[usize::from(low)];
        let clips = table.clips;
        let actions = table.exits;
        match self.read::<i16>(PHASE)? {
            0 => {
                self.write(CAMERA, if low { 8u32 } else { 4 })?;
                self.write(WORK, [table.animations, table.actions])?;
                self.write(WORK + 8, if low { 0.02617994f32 } else { 0.09162979 })?;
                self.play(clips[0], 4)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {}
            _ => return Ok(0),
        }
        if !matches!(resume, ITEM | PLAY) {
            let input = self.directional_input(low, resume, success)?;
            if input != 0 {
                return Ok(input);
            }
            if crate::arena::is_player(self.read::<u8>(915)?)
                && self.has(HELD, B)?
                && self.has(HELD, 12)?
            {
                self.action(if self.has(HELD, 4)? { 6 } else { 7 })?;
                return Ok(0);
            }
            if !low && self.has(HELD, LEFT)? {
                self.crouch()?;
                return Ok(0);
            }
            if self.has(RECENT, Y)? {
                return Ok(ITEM);
            }
        }
        if resume == ITEM && success {
            return Ok(0);
        }
        if resume != PLAY {
            if low && !self.has(HELD, LEFT)? {
                self.rest(4)?;
                return Ok(0);
            }
            let script = if low {
                self.scene.scripts[10]
            } else {
                actions::handler(self.ram, self.actor, 32, 3)?
            };
            return self.events(script);
        }
        if !self.has(HELD, 2)? {
            let exit = if self.has(HELD, 4)? {
                0
            } else if self.has(HELD, 8)? {
                1
            } else {
                2
            };
            if exit != 2 {
                self.write(1212, 8i16)?;
            }
            self.play(clips[exit + 1], 8)?;
            self.action(actions[exit])?;
        } else if self.has(HELD, 4)? {
            self.turn(-self.read::<f32>(WORK + 8)?)?;
        } else if self.has(HELD, 8)? {
            self.turn(self.read(WORK + 8)?)?;
        } else {
            self.action(actions[3])?;
        }
        Ok(0)
    }

    pub(super) fn step_direction(
        &mut self,
        service: u32,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        let (clip, blend, script, turn) = match service {
            op::StepForward => (16, 22u8, 0, 0.),
            op::StepBack => (17, 23, 3, 0.),
            op::StepRight => (18, 24, 1, -FRAC_PI_2),
            op::StepLeft => (19, 25, 2, FRAC_PI_2),
            _ => unreachable!(),
        };
        match self.read::<i16>(PHASE)? {
            0 if resume == 0 => {
                self.write(CAMERA, 0u32)?;
                self.write(LANDING, blend)?;
                self.write(WORK, if clip == 17 { -12f32 } else { 12. })?;
                self.change(
                    FLAGS,
                    0,
                    if self.read::<u16>(MODEL + 216)? == 17 {
                        0x2020
                    } else {
                        32
                    },
                )?;
                self.play(clip, 0)?;
                self.phase(1)?;
            }
            1 if resume == 0 => {
                if turn != 0. {
                    self.face(0.20943952)?;
                }
                self.write(EVENTS, self.scene.scripts[script])?;
                if self.read::<i32>(MODEL + 96)? < 25 {
                    let yaw = self.read::<f32>(HEADING)?;
                    let axis = if turn == 0. { yaw } else { wrap(yaw + turn) };
                    let speed = self.read::<f32>(WORK)?;
                    strikes::movement(self.ram, self.actor, axis, speed)?;
                    self.write(WORK, speed * 0.96)?;
                }
                return self.events(self.read(EVENTS)?);
            }
            1 => {
                let input = if resume == PLAY {
                    let frame = self.read::<i32>(MODEL + 96)?;
                    if frame >= 10 {
                        self.change(FLAGS, 0x2000, 0)?;
                    }
                    if frame >= 23 {
                        self.change(FLAGS, 32, 0)?;
                        self.standing_input(Stance::Standing, 0, false)?
                    } else {
                        0
                    }
                } else {
                    self.standing_input(Stance::Standing, resume, success)?
                };
                if input > 1 {
                    return Ok(input);
                }
                if input == 0 && self.has(FLAGS, ENDED)? {
                    self.finish(self.read(LANDING)?)?;
                }
            }
            _ => {}
        }
        let queue = self.read::<u32>(1196)?;
        if clip == 16 && self.has(HELD, 1)? {
            if queue & 0x100 != 0 {
                self.action(35)?;
            } else if queue & 2 != 0 {
                self.action(59)?;
            }
        } else if clip == 17 {
            if queue & 1 != 0 {
                if self.has(HELD, 2)? {
                    self.action(58)?;
                }
            } else if queue & 4 != 0 {
                self.action(57)?;
            }
        }
        Ok(0)
    }
}
