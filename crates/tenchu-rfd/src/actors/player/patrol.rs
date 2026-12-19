//! Guards, EM06 and EM12 choose a gait from digital buttons. EM06 brakes
//! over ten movement ticks and checks both turn buttons on a run.
mod alert;
mod bow;
mod civilian;
mod guard;
mod stance;
use super::*;
use crate::Pad;
use stance::{Change, VOICE};

const COMBAT: u32 = 1228;
const DELAY: u32 = 1212;
const ALERT: u32 = 0x8000;
const CHANGING: u32 = 0x20000;
const INHIBIT: u32 = 0x10000;
const BLACK: u32 = 0x1000;
const UP: u32 = Pad::UP as u32;
const DOWN: u32 = Pad::DOWN as u32;
const WEST: u32 = Pad::LEFT as u32;
const EAST: u32 = Pad::RIGHT as u32;
const BRAKE: u32 = WORK + 8;
const SPEED: u32 = WORK;
const TURN: u32 = WORK + 4;

impl Player<'_, '_> {
    fn patrol_brake(&mut self, rate: u32) -> Result<bool> {
        let remaining = self.read::<i32>(BRAKE)?.wrapping_sub(1);
        self.write(BRAKE, remaining)?;
        if remaining < 0 {
            return Ok(false);
        }
        let speed = self.read::<f32>(SPEED)? - self.kind::<f32>(rate)? / 10.;
        self.write(SPEED, speed)?;
        self.slide_forward(speed)?;
        Ok(true)
    }

    pub(super) fn patrol_steer(&mut self, turn: f32, both: bool) -> Result<()> {
        if self.has(HELD, WEST)? {
            self.turn(-turn)?;
            if !both {
                return Ok(());
            }
        }
        if self.has(HELD, EAST)? {
            self.turn(turn)?;
        }
        Ok(())
    }

    fn patrol_run(&mut self, dog: bool, resume: u32, success: bool) -> Result<u32> {
        if resume == 0 {
            if self.has(RECENT, X)? {
                self.action(if !dog && self.has(HELD, LEFT)? {
                    18
                } else {
                    60
                })?;
                self.change(FLAGS, 64, 0)?;
                return Ok(0);
            }
            if !dog && self.has(RECENT, B)? {
                return Ok(TAKE);
            }
        }
        if resume == TAKE && success {
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                if !dog {
                    fall::start(self.ram, self.actor, self.kind(44)?, 2.)?;
                    self.write(784, self.scene.advance)?;
                }
                self.change(FLAGS, 16, 0)?;
                self.write(CAMERA, 2i32)?;
                if !dog {
                    self.write(SPEED, self.kind::<f32>(64)?)?;
                    self.write(BRAKE, 10i32)?;
                    self.write(TURN, self.kind::<f32>(72)?)?;
                }
                self.play(
                    if dog || self.has(COMBAT, ALERT)? {
                        6
                    } else {
                        7
                    },
                    8,
                )?;
                self.phase(1)?;
                if !dog {
                    self.write(FRAMES, 0i16)?;
                }
            }
            1 => {
                if resume != PLAY {
                    return self.motion_events(if dog || self.has(COMBAT, ALERT)? {
                        1
                    } else {
                        17
                    });
                }
                if !self.has(HELD, UP)? {
                    if dog {
                        self.finish(29)?;
                    } else if !self.patrol_brake(64)? {
                        self.finish(29)?;
                        self.change(FLAGS, 64, 0)?;
                    }
                    return Ok(0);
                }
                self.slide_forward(if dog {
                    self.kind(64)?
                } else {
                    self.read(SPEED)?
                })?;
                self.patrol_steer(
                    if dog {
                        self.kind(72)?
                    } else {
                        self.read(TURN)?
                    },
                    !dog,
                )?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn begin_patrol_walk(&mut self, dog: bool, alert: bool) -> Result<()> {
        if dog {
            self.play(2, 8)?;
            let speed = self.kind::<f32>(56)?;
            self.write(SPEED, if alert { speed } else { speed * 0.8 })?;
            self.write(TURN, if alert { 0.02617994f32 } else { 0.020943953 })?;
        } else {
            self.begin_guard_walk(alert)?;
            return self.write(BRAKE, 10i32);
        }
        self.change(FLAGS, 16, 0)?;
        self.phase(1)
    }

    fn begin_guard_walk(&mut self, alert: bool) -> Result<()> {
        self.play(if alert { 2 } else { 13 }, 8)?;
        self.write(SPEED, self.kind::<f32>(if alert { 60 } else { 56 })?)?;
        self.write(TURN, self.kind::<f32>(72)? * 1.33)?;
        self.change(FLAGS, 16, 0)?;
        self.phase(1)
    }

    fn guard_sprint(&mut self, alert: bool) -> Result<bool> {
        if (46..=48).contains(&self.kind::<u8>(0)?) && !alert && self.has(HELD, BLACK)? {
            self.action(5)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn patrol_walk(&mut self, dog: bool, resume: u32) -> Result<u32> {
        if resume == PLAY {
            return Ok(0);
        }
        if resume == VOICE {
            self.phase(4)?;
            return Ok(0);
        }
        let alert = self.has(COMBAT, ALERT)?;
        match self.read::<i16>(PHASE)? {
            0 => self.begin_patrol_walk(dog, alert)?,
            1 => {}
            _ => return Ok(0),
        }
        if !dog && self.guard_sprint(alert)? {
            return Ok(0);
        }
        self.change(COMBAT, CHANGING, 0)?;
        match self.patrol_change(dog, alert)? {
            Change::Voice => return self.call_out(VOICE, 1),
            Change::Done => return Ok(0),
            Change::None => {}
        }
        let required = if alert && !dog { UP | BLACK } else { UP };
        if self.read::<u32>(HELD)? & required != required {
            if required & BLACK != 0 {
                self.action(5)?;
            } else if dog || !self.patrol_brake(56)? {
                self.finish(67)?;
                self.change(COMBAT, 0, CHANGING)?;
            }
            return Ok(0);
        }
        self.walk_forward(!dog)
    }

    fn walk_forward(&mut self, alternate: bool) -> Result<u32> {
        self.slide_forward(self.read(SPEED)?)?;
        self.patrol_steer(self.read(TURN)?, false)?;
        self.motion_events(if alternate && self.read::<u32>(808)? == 2 {
            2
        } else {
            0
        })
    }

    fn guard_clip(&mut self, alert_clip: u32, idle_clip: u32) -> Result<()> {
        let alert = self.has(COMBAT, ALERT)?;
        self.play(
            if alert { alert_clip } else { idle_clip },
            self.read::<i16>(DELAY)? as u32,
        )?;
        self.channel(0, u32::from(alert), 1)?;
        self.channel(1, 2, 1)?;
        self.phase(if alert { 1 } else { 2 })
    }

    fn patrol_turn(&mut self, dog: bool, left: bool, resume: u32) -> Result<u32> {
        if resume == PLAY {
            return Ok(0);
        }
        let phase = self.read::<i16>(PHASE)?;
        let alert = self.has(COMBAT, ALERT)?;
        let side = if left { WEST } else { EAST };
        if resume == VOICE {
            self.phase(4)?;
        } else if phase == 0 {
            let clip = if dog || alert { 20 } else { 14 } + u32::from(!left);
            if dog {
                self.play(clip, 8)?;
                self.phase(1)?;
            } else {
                self.guard_clip(clip, clip)?;
            }
        } else if phase == 1 || !dog && phase == 2 {
            self.change(COMBAT, CHANGING, 0)?;
            match self.patrol_change(dog, alert)? {
                Change::Voice => return self.call_out(VOICE, phase as u32),
                Change::Done => {}
                Change::None => {
                    if !dog && self.has(RECENT, A)? {
                        self.action(if left { 33 } else { 34 })?;
                    } else if !dog && alert && self.has(HELD, DOWN)? {
                        self.action(2)?;
                    } else if !self.has(HELD, side)? {
                        self.finish(if dog && !left { 27 } else { 26 })?;
                    } else {
                        return self.patrol_pivot(dog, left);
                    }
                    self.change(COMBAT, 0, CHANGING)?;
                    return Ok(0);
                }
            }
        }
        self.patrol_pivot(dog, left)
    }

    fn patrol_pivot(&mut self, dog: bool, left: bool) -> Result<u32> {
        if (dog || self.has(COMBAT, ALERT)?) && self.has(HELD, BLACK)? {
            let heading =
                wrap(self.read::<f32>(HEADING)? + if left { -1.4835299 } else { 1.4835299 });
            strikes::movement(self.ram, self.actor, heading, self.kind(76)?)?;
            if self.has(HELD, UP | DOWN)? {
                let speed = self.kind::<f32>(56)?;
                let distance = if self.has(HELD, UP)? { speed } else { -speed };
                strikes::movement(self.ram, self.actor, heading, distance)?;
            }
            return self.motion_events(if left { 5 } else { 4 });
        }
        self.turn(self.kind::<f32>(72)? * if left { -1.66 } else { 1.66 })?;
        Ok(0)
    }

    pub(super) fn patrol(&mut self, service: u32, resume: u32, success: bool) -> Result<u32> {
        let dog = service >= op::Em12AlertStance;
        match service {
            op::Em06AlertStance | op::Em12AlertStance => {
                self.patrol_stance(dog, true, resume, success)
            }
            op::Em06PatrolStance | op::Em12PatrolStance => {
                self.patrol_stance(dog, false, resume, success)
            }
            op::Em06TurnLeft | op::Em12TurnLeft => self.patrol_turn(dog, true, resume),
            op::Em06TurnRight | op::Em12TurnRight => self.patrol_turn(dog, false, resume),
            op::Em06Walk | op::Em12Walk => self.patrol_walk(dog, resume),
            op::Em06Run | op::Em12Run => self.patrol_run(dog, resume, success),
            _ => unreachable!(),
        }
    }

    pub(super) fn em06_attack(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.face_enemy()?;
            self.change(STATE, 0, 0x300)?;
            self.change(FLAGS, 0, 32)?;
            self.change(COMBAT, 0, INHIBIT | 64)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(116, 10)?;
            self.phase(1)?;
        }
        if matches!(phase, 0 | 1) {
            if resume == 0 {
                return self.events(self.scene.args[0]);
            }
            if self.hit_player_body()? {
                strikes::end(self.ram, self.actor)?;
                actions::release(self.ram, self.actor, true)?;
                self.play(23, 16)?;
                self.phase(2)?;
            }
        }
        if (0..=2).contains(&phase) && self.has(FLAGS, ENDED)? {
            strikes::end(self.ram, self.actor)?;
            actions::release(self.ram, self.actor, true)?;
            self.finish(60)?;
            self.change(STATE, 0x300, 0)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, INHIBIT | 64, 0)?;
        }
        Ok(0)
    }
}
