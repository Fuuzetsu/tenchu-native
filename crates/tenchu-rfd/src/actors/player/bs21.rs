//! BS21 and BS22 choose an opening route once. Contact stays latched
//! until the next input window opens, even if the target moves away.
use super::{
    sequence::{CLIP, COUNTERS, HIT_PLAYER, NEXT_WINDOW, START_BLEND},
    *,
};
use crate::Pad;

const VARIANT: u32 = 766;
const COMBAT: u32 = 1228;
const DECISION: u32 = 1276;
const QUEUED: u32 = 1196;
const SPEED: u32 = 892;
const FRAME: u32 = MODEL + 96;

fn length(bs22: bool, route: u16, roll: i32) -> i16 {
    let (base, thresholds): (i16, &[i32]) = match (bs22, route) {
        (false, 10) => (1, &[15, 45, 70]),
        (false, 20) => (1, &[20, 70]),
        (false, 30) => return 3,
        (true, 10) => (1, &[15, 55]),
        (true, 20) => (1, &[10, 45]),
        (true, 30) => (1, &[5, 25, 55]),
        (true, 40) => (2, &[20, 50]),
        (true, 50) => (3, &[40, 55]),
        // The first two cases in the game fall through to route 80.
        (true, 60 | 70 | 80) => (3, &[20, 60]),
        _ => return route as i16,
    };
    base + thresholds
        .iter()
        .take_while(|&&bound| roll >= bound)
        .count() as i16
}

impl Player<'_, '_> {
    fn bs21_alternate(&mut self) -> Result<()> {
        let command = if self.rng.below(100) < 50 {
            0x20000u32
        } else if self.rng.below(100) < 50 {
            0x40000
        } else {
            0x80000
        };
        self.write(QUEUED, command)
    }

    fn bs21_extend(&mut self, bs22: bool, step: u16, limit: i16) -> Result<()> {
        if !bs22 && matches!(step, 12 | 22) {
            let roll = self.rng.below(100);
            let target = self.read::<u32>(1268)?;
            if self.ram.read::<u32>(target + STATE)? & 0x4000 != 0 && roll < 10 {
                self.bs21_alternate()?;
                return self.write(VARIANT, 0i16);
            }
        }
        let odds = if bs22 && step == 80 { 95 } else { 80 };
        if self.rng.below(100) < odds {
            self.write(VARIANT, limit)?;
        }
        Ok(())
    }

    fn bs21_decision(&mut self, bs22: bool) -> Result<()> {
        let mut state = self.read::<u16>(DECISION)?;
        if state == 0 {
            state = self.read(VARIANT)?;
            self.write(DECISION, state)?;
            let count = length(bs22, state, self.rng.below(100));
            self.write(VARIANT, count)?;
        }
        if state == 100 {
            return self.change(COMBAT, 0x10000, 0);
        }
        let base = state / 10 * 10;
        let limit: i16 = match (bs22, base) {
            (false, 10) | (true, 30 | 40 | 70) => 4,
            (false, 20 | 30) | (true, 10 | 20 | 60) => 3,
            (true, 50 | 80) => 5,
            _ => return Ok(()),
        };
        let phase = self.read::<i16>(PHASE)?;
        let end = base + 2 * (limit as u16 - 1);
        if state >= end {
            if state == end {
                if !bs22 && state == 34 {
                    target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                }
                if phase > limit {
                    self.write(DECISION, 100u16)?;
                }
            }
            return Ok(());
        }
        let step = state & !1;
        if state == step {
            let hit = self.hit_player_body()?;
            self.write(HIT_PLAYER, i16::from(hit))?;
            if hit {
                self.write(DECISION, state + 1)?;
            }
        }
        let number = 2 + ((step - base) / 2) as i16;
        if number > 2 && phase < number - 1 {
            return Ok(());
        }
        let first = self.ram.read::<i16>(self.read(NEXT_WINDOW)?)?;
        if self.read::<i32>(FRAME)? < i32::from(first) {
            return Ok(());
        }
        if self.read::<i16>(HIT_PLAYER)? != 0 {
            self.bs21_extend(bs22, step, limit)?;
        }
        if self.read::<i16>(VARIANT)? < number {
            return self.write(DECISION, 100u16);
        }
        match (bs22, step) {
            (false, 14) => self.write(QUEUED, 2u32)?,
            (false, 22) => self.write(QUEUED, 4u32)?,
            (false, 32) => self.bs21_alternate()?,
            (true, 20 | 22 | 30 | 44 | 60 | 70 | 72 | 80 | 82 | 84) => {
                self.write(HELD, X | u32::from(Pad::DOWN))?
            }
            _ => self.write(HELD, X)?,
        }
        self.write(DECISION, step + 2)
    }

    pub(super) fn bs21_decide(&mut self, bs22: bool) -> Result<u32> {
        self.bs21_decision(bs22)?;
        Ok(0)
    }

    pub(super) fn bs21_counter(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            strikes::end(self.ram, self.actor)?;
            strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, false)?;
            }
            self.write(CLIP, 114i32)?;
            self.write(START_BLEND, 3i32)?;
            self.write(LANDING, 52u8)?;
            self.write(EVENTS, self.scene.args[0])?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
        }
        self.attack_combo(op::AttackCombo, resume)
    }

    pub(super) fn bs21_charge(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.change(STATE, 0, 0x100)?;
            self.change(FLAGS, 0, 32)?;
            self.change(COMBAT, 0, 0x10000)?;
            self.write(COUNTERS + 4, [0i16; 2])?;
            self.write(FRAMES, 0i16)?;
            self.write(SPEED, 15f32)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(191, 6)?;
            self.capture_trail(true, true)?;
            self.phase(1)?;
        }
        match phase {
            0 | 1 => {
                if resume == 0 {
                    target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                    return self.motion_events(13);
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(192, 0)?;
                    self.capture_trail(false, true)?;
                    self.phase(2)?;
                    return self.motion_events(14);
                }
            }
            2 => {
                if resume == 0 {
                    return self.motion_events(14);
                }
                let speed = self.read::<f32>(SPEED)?;
                self.slide_forward(speed)?;
                if self.read::<i32>(FRAME)? > 13 {
                    self.write(SPEED, speed * 0.9)?;
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(STATE, 0x100, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    self.change(COMBAT, 0x10000, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(52)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
