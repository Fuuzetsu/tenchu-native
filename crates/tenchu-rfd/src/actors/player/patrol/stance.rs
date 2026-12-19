//! EM12 changes alert state at the start of the transition. EM06
//! waits for the weapon's visibility event in the stance clip.
use super::*;
use std::f32::consts::PI;

pub(super) const VOICE: u32 = 155;
const THUMB: u32 = Pad::LEFT_THUMB as u32;
const BACK: u32 = Pad::BACK as u32;

pub(super) enum Change {
    None,
    Done,
    Voice,
}

impl Player<'_, '_> {
    pub(super) fn patrol_change(&mut self, dog: bool, alert: bool) -> Result<Change> {
        if !dog && !alert && self.has(HELD, BACK)? {
            let bit = self.rng.below(13) + 19;
            self.change(HELD, 0, 1u32 << bit)?;
        }
        if self.has(HELD, THUMB)? {
            if !dog && !alert {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
            }
            self.action(if alert { 3 } else { 0 })?;
            self.change(COMBAT, 0, INHIBIT | CHANGING)?;
            return Ok(Change::Done);
        }
        if dog && !alert && self.has(HELD, 0x8000000)? {
            self.action(3)?;
            self.play(11, 12)?;
            self.change(COMBAT, 0, INHIBIT)?;
            self.phase(4)?;
            return Ok(Change::Done);
        }
        if dog && alert && self.has(HELD, 0x40000000)? {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.action(0)?;
            self.play(11, 10)?;
            self.change(COMBAT, 0, INHIBIT | CHANGING)?;
            self.channel(1, 4, 1)?;
            return Ok(Change::Voice);
        }
        Ok(Change::None)
    }

    fn patrol_move(&mut self, dog: bool, alert: bool) -> Result<bool> {
        if dog {
            let stance = if alert { Stance::Flee } else { Stance::Walk };
            return Ok(self.standing_input(stance, 0, false)? != 0);
        }
        if self.has(HELD, UP)? {
            let run = self.has(HELD, BLACK)? != alert;
            self.action(if run { 5 } else { 4 })?;
        } else if self.has(HELD, WEST | EAST)? {
            self.write(DELAY, 10i16)?;
            self.action(if self.has(HELD, WEST)? { 9 } else { 10 })?;
        } else if alert && self.has(HELD, DOWN)? {
            self.action(1)?;
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    fn stance_input(&mut self, dog: bool, alert: bool, resume: u32, success: bool) -> Result<u32> {
        if alert && resume == 0 {
            if self.has(RECENT, X)? {
                self.action(if !dog && self.has(HELD, LEFT)? {
                    18
                } else {
                    60
                })?;
                self.change(COMBAT, 0, CHANGING)?;
                return Ok(0);
            }
            if self.has(RECENT, B)? {
                return Ok(TAKE);
            }
        }
        if success || self.patrol_move(dog, alert)? {
            self.change(COMBAT, 0, CHANGING)?;
        }
        Ok(0)
    }

    fn patrol_enter(&mut self, dog: bool, alert: bool) -> Result<()> {
        if dog {
            self.change(COMBAT, ALERT, if alert { ALERT } else { 0 })?;
        }
        self.channel(0, u32::from(alert), 1)?;
        if !dog && alert {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
        }
        self.play(
            if alert { 9 } else { 10 },
            if dog || alert { 8 } else { 10 },
        )?;
        self.phase(5)
    }

    fn patrol_idle(&mut self, dog: bool, alert: bool, gesture: bool) -> Result<()> {
        if alert && (!dog || gesture) && self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, !dog)?;
        }
        self.play(
            if alert { 0 } else { 12 },
            if alert && !gesture { 10 } else { 8 },
        )?;
        if gesture {
            if !alert {
                self.channel(0, 0, 1)?;
            }
            self.channel(1, 2, 1)?;
        } else if !dog && !alert {
            self.change(COMBAT, ALERT, 0)?;
        }
        self.phase(2)
    }

    fn stance_weapon(&mut self, alert: bool, resume: u32) -> Result<u32> {
        let attachment = self.kind::<u16>(4)?;
        if !alert && attachment == 19 {
            self.phase(6)?;
        } else if self.read::<i32>(MODEL + 96)? >= if alert { 21 } else { 102 }
            && !self.has(FLAGS, BLENDING)?
        {
            if resume == 0 {
                if !alert {
                    self.change(COMBAT, ALERT, 0)?;
                }
                if attachment != 0 {
                    return self.call_out(standing::SOUND, if alert { 41 } else { 45 });
                }
            }
            strikes::visibility(self.ram, self.actor + MODEL, alert, false)?;
            if alert {
                self.change(COMBAT, 0, ALERT)?;
            }
            self.phase(6)?;
        }
        if !alert && self.has(FLAGS, ENDED)? {
            self.patrol_idle(false, false, false)?;
        }
        Ok(0)
    }

    pub(super) fn patrol_stance(
        &mut self,
        dog: bool,
        alert: bool,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        if resume == TAKE {
            return self.stance_input(dog, alert, resume, success);
        }
        if resume == VOICE {
            self.phase(4)?;
            if self.scene.args[0] == 4 && self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            return Ok(0);
        }
        let phase = self.read::<i16>(PHASE)?;
        if !(0..=6).contains(&phase) {
            return Ok(0);
        }
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 0)?;
            self.change(COMBAT, 0, INHIBIT | CHANGING)?;
            self.reset()?;
            self.write(STATE, 0u32)?;
            self.phase(1)?;
        }
        if phase <= 1 {
            if self.has(COMBAT, ALERT)? != alert {
                self.patrol_enter(dog, alert)?;
                return Ok(0);
            }
            self.phase(2)?;
        }
        if phase <= 2 {
            if self.has(FLAGS, BLENDING)? {
                return Ok(0);
            }
            self.change(COMBAT, INHIBIT | CHANGING, 0)?;
            self.phase(3)?;
        }
        if phase <= 4 {
            match self.patrol_change(dog, alert)? {
                Change::Voice => return self.call_out(VOICE, phase as u32),
                Change::Done => {
                    if dog && alert && phase == 4 && self.has(FLAGS, 16)? {
                        actions::release(self.ram, self.actor, false)?;
                    }
                }
                Change::None if phase != 4 => return self.stance_input(dog, alert, resume, false),
                Change::None if self.has(FLAGS, ENDED)? => self.patrol_idle(dog, alert, true)?,
                Change::None => {}
            }
            return Ok(0);
        }
        if phase == 5 {
            if !dog {
                return self.stance_weapon(alert, resume);
            }
            self.phase(6)?;
        }
        if alert {
            let limit = if dog { PI } else { 4.712389 };
            target::approach(
                self.ram,
                self.actor,
                self.read(1268)?,
                limit,
                self.scene.pal != 0,
            )?;
        }
        if self.has(FLAGS, ENDED)? {
            self.patrol_idle(dog, alert, false)?;
        }
        Ok(0)
    }
}
