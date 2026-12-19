use super::*;
use std::f32::consts::{FRAC_PI_4, TAU};

const GOAL: u32 = WORK;
const GAIT: u32 = WORK + 8;
const SLOWER: u32 = WORK + 10;
const PACE: u32 = WORK + 12;
const AXIS: u32 = WORK + 16;
const TARGET: u32 = WORK + 20;
const ALIGNED: u32 = WORK + 24;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Direction {
    Forward,
    Left,
    Right,
    Back,
}
impl Direction {
    pub(super) fn from_angle(angle: f32) -> Self {
        if angle > -FRAC_PI_4 && angle < FRAC_PI_4 {
            Self::Forward
        } else if (FRAC_PI_4..3. * FRAC_PI_4).contains(&angle) {
            Self::Left
        } else if angle > -3. * FRAC_PI_4 && angle <= -FRAC_PI_4 {
            Self::Right
        } else {
            Self::Back
        }
    }
}

impl Player<'_, '_> {
    fn gait_speed(&self) -> Result<i16> {
        let raw = self.read::<i16>(STICK_SPEED)?;
        Ok(if raw > 0 {
            self.custom_gait.unwrap_or(raw)
        } else {
            raw
        })
    }

    fn gait(&mut self) -> Result<()> {
        let speed = self.gait_speed()?;
        self.write(GAIT, speed)?;
        let (clip, camera, field) = if speed == 2 {
            (6, 2u32, 64)
        } else {
            (2, 1, 56)
        };
        self.write(CAMERA, camera)?;
        self.write(PACE, self.kind::<f32>(field)?)?;
        self.play(clip, 4)
    }

    fn gait_change(&mut self) -> Result<()> {
        let speed = self.gait_speed()?;
        if speed == self.read::<i16>(GAIT)? {
            self.write(SLOWER, 0i16)?;
        } else if speed == 2 {
            self.gait()?;
        } else {
            let frames = self.read::<i16>(SLOWER)?.wrapping_add(1);
            self.write(SLOWER, frames)?;
            if frames > 6 {
                self.gait()?;
            }
        }
        Ok(())
    }

    fn free_events(&mut self) -> Result<u32> {
        let track = if self.read::<u32>(ANIMATION)? == 2 {
            actions::handler(self.ram, self.actor, 32, 0)?
        } else if self.kind::<u8>(0)? == 0 {
            self.scene.scripts[6]
        } else {
            actions::handler(self.ram, self.actor, 32, 1)?
        };
        self.events(track)
    }

    fn speed(&self, free: bool) -> Result<f32> {
        let boost = if free && self.scene.display & 4 != 0 {
            2.5
        } else if self.read::<i16>(1370)? > 0 {
            1.09
        } else {
            1.
        };
        let speed = self.read::<f32>(PACE)? * boost;
        Ok(if self.stride_percent == 100 {
            speed
        } else {
            speed * (f32::from(self.stride_percent) * 0.01)
        })
    }

    fn free_motion(&mut self, starting: bool) -> Result<()> {
        if !starting {
            self.gait_change()?;
        }
        let mut limit = self.kind::<f32>(72)?;
        if self.scene.pal != 0 {
            limit = limit * 6. / 5.;
        }
        let delta = wrap(self.read::<f32>(GOAL)? - self.read::<f32>(HEADING)?);
        // Turning exactly the allowed amount takes one more tick to align.
        let amount = if delta <= -limit {
            -limit
        } else if delta >= limit {
            limit
        } else {
            self.phase(3)?;
            if starting {
                self.write(ALIGNED, 1i16)?;
                let goal = self.kind::<f32>(44)?;
                fall::start(self.ram, self.actor, goal, 2.)?;
                self.write(784, self.scene.advance)?;
            }
            delta
        };
        self.turn(amount)?;
        if !starting {
            strikes::movement(self.ram, self.actor, self.read(HEADING)?, self.speed(true)?)?;
        }
        Ok(())
    }

    fn free(&mut self, resume: u32) -> Result<Option<u32>> {
        let mut phase = self.read::<i16>(PHASE)?;
        if resume == PLAY {
            self.free_motion(phase == 2)?;
            return Ok(None);
        }
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 0)?;
            self.write(WORK + 4, TAU)?;
            self.write(GAIT, [100i16; 2])?;
            self.write(ALIGNED, 0i16)?;
            self.gait()?;
            self.phase(1)?;
            phase = 1;
        }
        if phase == 1 {
            self.write(GOAL, self.read::<f32>(STICK)?)?;
            self.phase(2)?;
            phase = 2;
        }
        if phase == 3 {
            if self.read::<i16>(STICK_SPEED)? == 0 {
                fall::offset(self.ram, self.actor, self.actor + 632)?;
                self.change(FLAGS, 64, 0)?;
                self.finish(29)?;
                return Ok(Some(0));
            }
            self.write(GOAL, self.read::<f32>(STICK)?)?;
        }
        if matches!(phase, 2..=4) {
            return Ok(Some(self.free_events()?));
        }
        Ok(None)
    }

    fn strafe(&mut self) -> Result<u32> {
        let axis = self.read::<f32>(STICK)?;
        self.write(AXIS, axis)?;
        let angle = wrap(axis - self.read::<f32>(HEADING)?);
        let (clip, camera, field, script) = match Direction::from_angle(angle) {
            Direction::Forward => (2, 1u32, 60, 2),
            Direction::Left => (4, 1, 76, 4),
            Direction::Right => (3, 1, 76, 5),
            Direction::Back => (8, 3, 68, 3),
        };
        self.write(CAMERA, camera)?;
        self.write(PACE, self.kind::<f32>(field)?)?;
        let events = actions::handler(self.ram, self.actor, 32, script)?;
        self.write(EVENTS, events)?;
        if self.read::<u32>(ANIMATION)? != clip {
            self.play(clip, 4)?;
        }
        self.events(events)
    }

    fn locked(&mut self, resume: u32) -> Result<Option<u32>> {
        if resume == PLAY {
            if self.face(0.017453292)? == 0 {
                self.manual_turn()?;
            }
            strikes::movement(self.ram, self.actor, self.read(AXIS)?, self.speed(false)?)?;
            return Ok(None);
        }
        if self.read::<i16>(STICK_SPEED)? == 0 {
            self.finish(29)?;
            return Ok(Some(0));
        }
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 0)?;
            self.write(TARGET, 0u32)?;
            self.write(GAIT, 2i16)?;
            self.phase(1)?;
            phase = 1;
        }
        if phase == 1 {
            let target = self.read::<u32>(LOCK)?;
            if target != 0 && target != self.read::<u32>(TARGET)? {
                self.play(8, 4)?;
                self.write(TARGET, target)?;
                self.phase(2)?;
            } else {
                self.write(TARGET, target)?;
                return Ok(Some(self.strafe()?));
            }
        } else if phase == 2 && self.face(0.41887903)? != 1 {
            self.phase(1)?;
        }
        Ok(None)
    }

    pub(super) fn stride(&mut self, service: u32, resume: u32, success: bool) -> Result<u32> {
        let locked = match service {
            op::PlayerMove if resume == 0 => {
                // Use the same backward step before a reverse opening as holding RT.
                let lock = self.has(HELD, RIGHT)?
                    || (self.back_special
                        && self.has(RECENT, X)?
                        && !self.has(RECENT, A | Y)?
                        && self.back_attack()?);
                self.write(
                    UPDATE,
                    if lock {
                        self.scene.locked
                    } else {
                        self.scene.free
                    },
                )?;
                lock
            }
            op::PlayerMove => self.read::<u32>(UPDATE)? == self.scene.locked,
            _ => service == op::PlayerLocked,
        };
        if resume <= PLAY {
            let next = if locked {
                self.locked(resume)?
            } else {
                self.free(resume)?
            };
            if let Some(command) = next {
                return Ok(command);
            }
        }
        let flight = self.read::<u16>(MODEL + 216)? == 43;
        let input = self.moving_input(locked, flight, resume, success)?;
        if input == 0 && locked != self.has(HELD, RIGHT)? {
            self.write(
                UPDATE,
                if locked {
                    self.scene.free
                } else {
                    self.scene.locked
                },
            )?;
            self.phase(0)?;
        }
        Ok(input)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn strafe_and_evasion_share_the_diagonal_boundaries() {
        use Direction::*;
        let sector = Direction::from_angle;
        let outer = 3. * FRAC_PI_4;
        assert_eq!(sector(FRAC_PI_4.next_down()), Forward);
        assert_eq!(sector(FRAC_PI_4), Left);
        assert_eq!(sector(-FRAC_PI_4), Right);
        assert_eq!(sector(-outer.next_down()), Right);
        assert_eq!(sector(-outer), Back);
        assert_eq!(sector(outer), Back);
    }

    #[test]
    fn aligned_stride_starts_an_offset_one_tick_after_an_exact_turn() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let actor = 64;
        let kind = 2048u32;
        ram.write(actor + 816, bytes_of(&kind))?;
        ram.write(kind + 72, bytes_of(&0.25f32))?;
        ram.write(kind + 44, bytes_of(&11f32))?;
        ram.write(actor + PHASE, bytes_of(&2i16))?;
        ram.write(actor + GOAL, bytes_of(&-0.25f32))?;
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
            scene: Scene {
                advance: 72,
                ..Scene::zeroed()
            },
        };
        player.free_motion(true)?;
        assert_eq!(player.read::<f32>(HEADING)?, -0.25);
        assert_eq!(player.read::<i16>(PHASE)?, 2);
        assert!(!player.has(FLAGS, 64)?);
        player.free_motion(true)?;
        assert_eq!(player.read::<i16>(PHASE)?, 3);
        assert!(player.has(FLAGS, 64)?);
        assert_eq!(player.read::<[f32; 3]>(848)?, [11., 0., 2.]);
        assert_eq!(player.read::<u32>(784)?, 72);
        assert_eq!(player.read::<[f32; 3]>(632)?, [0.; 3]);
        Ok(())
    }
}
