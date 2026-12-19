use super::*;

impl<S: ReadAt> Fight<'_, '_, S> {
    pub(super) fn press(&mut self, button: u32, timer: i32) -> Result<()> {
        self.timer = timer;
        self.strike(button, 35)
    }
    pub(super) fn strike(&mut self, button: u32, phase: u16) -> Result<()> {
        self.buttons = button;
        self.phase = phase;
        self.face()
    }
    fn grab(&mut self) -> Result<()> {
        let timer = self.roll(100);
        self.press(B, timer)
    }
    pub(super) fn contact(&mut self) -> Result<()> {
        self.timer = self.roll(100);
        self.strike(B, 34)
    }

    pub(super) fn attack(&mut self) -> Result<()> {
        if matches!(self.kind, Em04Type55 | Em04Variant55)
            && wounded(self.ram, self.actor, 0.6)?
            && self.roll(100) < 10
            && wounded(self.ram, self.target, 0.5)?
        {
            self.queued = 2;
            return self.face();
        }
        let action = self.select(2)?;
        if matches!(self.kind, Em07 | Em17) && self.ram.read::<u32>(self.target + 800)? == 0x400 {
            self.phase = 12;
            return Ok(());
        }
        if self.kind == Em09 {
            flags(self.ram, self.actor + COMBAT, 0, INHIBIT)?;
        }
        match action {
            15 => self.buttons = 0x40000000,
            16 => self.phase = 12,
            17 => self.phase = 10,
            _ => match self.ranges.style {
                Sentry => self.sentry(action)?,
                Combo => match action {
                    0..=3 => {
                        self.press(X, 90)?;
                        self.variant = 50 * action as i16;
                    }
                    4 => {
                        self.phase = 41;
                        self.timer = 40;
                    }
                    5 => self.grab()?,
                    _ => {}
                },
                Melee => self.melee(action)?,
                Contact => match action {
                    0 => self.press(X, 90)?,
                    4 => {
                        let kind = self.ram.read::<u32>(self.actor + 816)?;
                        if self.kind == Em12Type67 && self.ram.read::<u8>(kind)? == 10 {
                            self.press(X, 90)?;
                        } else {
                            self.contact()?;
                        }
                    }
                    _ => {}
                },
                Ranged => self.ranged(action)?,
                Counter => self.counter(action)?,
                Special => self.special(action)?,
            },
        }
        Ok(())
    }
    fn sentry(&mut self, action: i32) -> Result<()> {
        match action {
            0 | 1 => {
                self.press(X, 90)?;
                let (first, second) = match self.kind {
                    Em29 => (50, 70),
                    Em30 => (20, 50),
                    _ => return Ok(()),
                };
                let roll = self.roll(100);
                self.variant = if roll < first {
                    1
                } else if roll < second {
                    2
                } else {
                    0
                };
            }
            2 => self.phase = 41,
            3 => {
                self.queued = 0x20000;
                self.phase = 41;
            }
            4 => self.grab()?,
            _ => {}
        }
        Ok(())
    }
    fn melee(&mut self, action: i32) -> Result<()> {
        let short = matches!(
            self.kind,
            Em02Type53 | Em02Variant53 | Em04Type56 | Em04Variant56
        );
        match action {
            0 => self.strike(X, 35)?,
            1 => self.phase = 41,
            2 => {
                self.buttons = SPECIAL;
                self.phase = 35;
            }
            3 if short => {
                self.queued = 0x1000000;
                self.phase = 35;
            }
            3 => {
                self.strike(JUMP, 45)?;
                self.variant = 1;
            }
            4 if short => {
                self.strike(JUMP, 45)?;
                self.variant = 1;
            }
            4 => self.grab()?,
            5 if short => self.grab()?,
            _ => {}
        }
        Ok(())
    }
    fn ranged(&mut self, action: i32) -> Result<()> {
        if self.kind == Em11Type66 {
            match action {
                0 | 3 => self.press(X, 90)?,
                1 => {
                    self.queued = 2;
                    self.press(0, 90)?;
                }
                2 => self.press(SPECIAL, 90)?,
                4 => {
                    self.phase = 41;
                    self.timer = 40;
                }
                5 => self.grab()?,
                _ => {}
            }
        } else {
            match action {
                0..=2 => {
                    self.buttons = X;
                    self.phase = 35;
                    self.timer = 60;
                    self.variant = 50 * action as i16;
                }
                3 => self.phase = 41,
                4 => self.grab()?,
                _ => {}
            }
        }
        Ok(())
    }
    fn counter(&mut self, action: i32) -> Result<()> {
        match (self.kind, action) {
            (Em06, 0) => self.strike(X, 12)?,
            (Em06, 1) => {
                self.phase = 41;
                self.timer = 0;
            }
            (Em06, 2) => {
                self.phase = 45;
                self.timer = 0;
            }
            (Em06, 3) => self.strike(SPECIAL, 12)?,
            (_, 0) => self.strike(X, 35)?,
            (_, 1) => {
                self.phase = 42;
                self.timer = 0;
            }
            (_, 2) => {
                self.phase = 41;
                self.timer = 60;
            }
            _ => {}
        }
        Ok(())
    }
    fn special(&mut self, action: i32) -> Result<()> {
        match (self.kind, action) {
            (Em08 | Em10 | Em23, 0) | (Em15, 3) => self.press(X, 90)?,
            (Em08, 1) | (Em10 | Em23, 3) | (Em15, 0) => self.phase = 41,
            (Em08 | Em10 | Em23, 2) => {
                self.buttons = SPECIAL;
                self.phase = 35;
                self.timer = 90;
            }
            (Em08, 3 | 4) => {
                self.queued = if action == 3 { 2 } else { 1 };
                self.timer = self.roll(100) + 20;
                self.phase = 20;
            }
            (Em09, 1) if self.ram.read::<u32>(self.actor + 1388)? == 0 => {
                self.buttons = SPECIAL;
                self.phase = 36;
            }
            (Em09, 0 | 1) => self.strike(X, 35)?,
            (Em09, 2) => {
                self.queued = 1;
                self.phase = 10;
            }
            (Em10 | Em23, 1) => {
                self.input = X | UP;
                self.press(self.input, 90)?;
            }
            (Em10, 4) => {
                self.queued = 2;
                self.strike(0, 35)?;
            }
            (Em25, 0) => self.press(SPECIAL, 90)?,
            (Em25, 1) => {
                self.queued = 2;
                self.phase = 35;
            }
            (Em25, 2) => {
                self.queued = 0x20000;
                self.phase = 41;
            }
            (Em15, 1) => {
                self.queued = 2;
                self.face()?;
            }
            (Em15, 2) => {
                self.queued = if self.game.rng.next() & 1 != 0 {
                    0x40000
                } else {
                    0x80000
                };
                self.face()?;
            }
            (Em08 | Em10 | Em15, 5) | (Em23, 4) | (Em25, 3) => self.grab()?,
            _ => {}
        }
        Ok(())
    }
}
