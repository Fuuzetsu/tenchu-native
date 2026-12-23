//! Shared casting, rushing and sliding actions for EM10, EM23 and BS19.
use super::*;

const EM23: u32 = 1;
const BS19: u32 = 2;
const SLIDE: u32 = 3;
const RUSH: u32 = 4;
const HOLD: u32 = 1806;
const SPEED: u32 = 892;
const COMBAT: u32 = 1228;
const FRAME: u32 = MODEL + 96;
const CAST: u32 = 89;
const VOICE: u32 = 90;

impl Player<'_, '_> {
    fn begin_cast(&mut self, kind: u32) -> Result<()> {
        self.write(STATE, 0x100u32)?;
        self.change(FLAGS, 0, if kind == BS19 { 0x2020 } else { 32 })?;
        self.change(COMBAT, 0, 0x10000)?;
        self.write(HOLD, 0i16)?;
        if matches!(kind, EM23 | BS19) {
            let [_, negative, positive] = self.scene.args;
            if kind == BS19 && !crate::arena::is_player(self.read::<u8>(915)?) {
                let enemy = self.read::<u32>(1268)?;
                let [x, _, z] = self.read::<[f32; 3]>(32)?;
                let [tx, _, tz] = self.ram.read::<[f32; 3]>(enemy + 32)?;
                self.write(HEADING, wrap((x - tx).atan2(z - tz)))?;
            } else {
                target::request(
                    self.ram,
                    self.bodies,
                    op::AttackTarget,
                    [self.actor, self.scene.stage, negative, positive],
                )?;
            }
            if kind == BS19 {
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                strikes::end(self.ram, self.actor)?;
            }
            if self.has(FLAGS, 0x10)? {
                actions::release(self.ram, self.actor, false)?;
            }
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        match kind {
            RUSH => {
                self.play(126, 5)?;
                self.write(SPEED, 6f32)?;
            }
            BS19 => {
                self.play(202, 5)?;
                self.change(MOTION, 0, 1)?;
            }
            _ => self.play(125, 5)?,
        }
        Ok(())
    }

    fn end_cast(&mut self, boss: bool) -> Result<()> {
        self.finish(69)?;
        if !boss {
            strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        }
        self.change(FLAGS, 32, 0)?;
        self.change(COMBAT, 0x10000, 0)
    }

    pub(super) fn slide_forward(&mut self, speed: f32) -> Result<()> {
        strikes::movement(self.ram, self.actor, self.read(HEADING)?, speed)
    }

    pub(super) fn motion_events(&mut self, index: u32) -> Result<u32> {
        let scripts = self.kind::<u32>(32)?;
        self.events(self.ram.read(scripts + 4 * index)?)
    }

    fn em10_slide(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.change(STATE, 0, 0x100)?;
            self.change(FLAGS, 0, 32)?;
            self.change(COMBAT, 0, 0x10000)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(115, 8)?;
            self.write(SPEED, 13f32)?;
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != PLAY {
                if (5..=56).contains(&self.read::<i32>(FRAME)?) {
                    let speed = self.read::<f32>(SPEED)?;
                    self.slide_forward(speed)?;
                    self.write(SPEED, speed * 0.95)?;
                }
                return self.motion_events(7);
            }
            if self.has(FLAGS, ENDED)? {
                self.change(STATE, 0x100, 0)?;
                self.change(FLAGS, 32, 0)?;
                self.change(COMBAT, 0x10000, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.finish(53)?;
            }
        }
        Ok(0)
    }

    fn hold_cast(&mut self, ticks: i16) -> Result<bool> {
        let time = self.read::<i16>(HOLD)?.wrapping_add(1);
        self.write(HOLD, time)?;
        Ok(time >= ticks)
    }

    fn rush(&mut self, resume: u32) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 1 && self.has(FLAGS, ENDED)? {
            self.play(127, 5)?;
            phase = 2;
            self.phase(phase)?;
        }
        if phase == 2 {
            if resume != PLAY {
                return self.motion_events(13);
            }
            self.slide_forward(self.read(SPEED)?)?;
            if !self.hold_cast(if self.scene.pal != 0 { 50 } else { 60 })? {
                return Ok(0);
            }
            self.play(128, 5)?;
            phase = 3;
            self.phase(phase)?;
        }
        if phase == 3 {
            let mut speed = self.read::<f32>(SPEED)?;
            if self.read::<i32>(FRAME)? < 18 {
                speed -= 0.4;
                if speed <= 0. {
                    speed = 0.;
                }
                self.write(SPEED, speed)?;
            }
            self.slide_forward(speed)?;
            if self.has(FLAGS, ENDED)? {
                self.end_cast(false)?;
            }
        }
        Ok(0)
    }

    pub(super) fn hadou(&mut self, resume: u32) -> Result<u32> {
        let kind = self.scene.args[0];
        if kind == SLIDE {
            return self.em10_slide(resume);
        }
        let boss = kind == BS19;
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            if resume != VOICE {
                self.begin_cast(kind)?;
                if boss {
                    return Ok(VOICE);
                }
            }
            self.phase(1)?;
            return Ok(0);
        }
        if kind == RUSH {
            return self.rush(resume);
        }
        let holding = if boss { 3 } else { 2 };
        if phase < holding {
            if resume != CAST {
                if boss && phase == 1 && self.read::<i32>(FRAME)? > 5 {
                    self.change(FLAGS, 0x2000, 0)?;
                    self.phase(2)?;
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                if !boss {
                    self.play(123, 5)?;
                }
                return Ok(CAST);
            }
            // A short boss animation can fall through from phase 1
            // without clearing the event flag. Increment the actual phase.
            self.phase(phase + 1)?;
            phase = holding;
        }
        if phase == holding {
            let duration = if self.scene.pal != 0 { 20 } else { 24 };
            if !self.hold_cast(if boss { 2 * duration } else { duration })? {
                return Ok(0);
            }
            if boss {
                self.play(203, 0)?;
                self.change(MOTION, 1, 0)?;
            } else {
                self.play(124, 5)?;
            }
            self.phase(self.read::<i16>(PHASE)? + 1)?;
            phase += 1;
        }
        if phase == holding + 1 && self.has(FLAGS, ENDED)? {
            self.end_cast(boss)?;
        }
        Ok(0)
    }
}
