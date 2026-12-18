//! Ukemi on a flinch tests the recent trigger press. The roll on
//! contact with the floor accepts the held trigger.
use super::*;

const UKEMI: u16 = 0x4000;
const ROLL_HEADING: u32 = 1252;
const FLIPPED: u32 = 0x400000;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn ukemi_input(
        &mut self,
        roll: bool,
        start: bool,
    ) -> Result<bool> {
        let action = if roll { 104 } else { 103 };
        if self.skill(UKEMI)?
            && self.available(action)?
            && self.has(if roll { HELD } else { RECENT }, LEFT)?
            && self.read::<f32>(72)? > 0.
        {
            if start {
                self.action(action)?;
                idle(self.ram, self.actor, self.scene.idle)?;
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn roll_start(&mut self, script: usize) -> Result<()> {
        self.change(FLAGS, 0x20b0, 0)?;
        self.change(COMBAT, 8, 0)?;
        let speed = if self.has(STATE, 0x2000000)? {
            self.change(STATE, 0x2000000, 0)?;
            10f32
        } else if self.has(STATE, 0x20000)? {
            self.change(STATE, 0x20000, 0)?;
            20.
        } else {
            15.
        };
        self.write(SLIDE, speed)?;
        self.change(MOTION, 0, 1)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        let reverse = self.read::<u32>(KNOCKED_DOWN)? != 0;
        self.write(EVENTS, self.scene.scripts[script + usize::from(reverse)])?;
        self.play(if reverse { 239 } else { 238 }, 0)?;
        if reverse {
            self.change(FLAGS, 0, FLIPPED)
        } else {
            self.write(SLIDE, 0. - speed)
        }
    }

    fn start_ukemi(&mut self, roll: bool) -> Result<()> {
        self.write(FLAME_HITS, 0i16)?;
        self.change(STATE, 0x801200, 0)?;
        let script = match self.kind::<u8>(0)? {
            1 => 26,
            2 => 29,
            _ => 23,
        };
        if roll {
            self.roll_start(script)?;
        } else {
            let heading = self.read::<f32>(STICK)?;
            self.write(ROLL_HEADING, heading)?;
            self.write(
                SLIDE,
                if heading == self.read::<f32>(HEADING)? {
                    -12f32
                } else {
                    12.
                },
            )?;
            self.change(MOTION, 0, 1)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(237, 0)?;
            self.write(EVENTS, self.scene.scripts[script + 2])?;
        }
        self.write(1412, if self.scene.pal != 0 { 25i16 } else { 30 })?;
        self.phase(1)
    }

    pub(in crate::actors::player) fn ukemi(&mut self, roll: bool, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => self.start_ukemi(roll)?,
            1 if resume == 0 => {
                let heading = self.read(if roll { HEADING } else { ROLL_HEADING })?;
                let speed = self.read::<f32>(SLIDE)?;
                strikes::movement(self.ram, self.actor, heading, speed)?;
                self.write(SLIDE, speed * 0.94)?;
                return self.events(self.read(EVENTS)?);
            }
            1 => {
                if !roll {
                    self.face(0.10471976)?;
                }
                if self.has(FLAGS, ENDED)? {
                    if roll && self.read::<u32>(KNOCKED_DOWN)? != 0 {
                        self.change(FLAGS, FLIPPED, 0)?;
                        target::rotate(self.ram, self.actor, PI)?;
                    }
                    self.change(MOTION, 1, 0)?;
                    actions::release(self.ram, self.actor, true)?;
                    self.rest(if roll { 0 } else { 8 })?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
