use super::*;

impl<S: ReadAt> Fight<'_, '_, S> {
    pub(super) fn follow_up(&mut self) -> Result<()> {
        let phase = self.phase;
        match (self.ranges.style, phase) {
            (_, 35) => {
                if self.kind == Em09 {
                    return self.smoke();
                }
                if matches!(self.kind, Em15 | Em23) {
                    self.buttons = self.input;
                }
                self.phase = if self.kind == Em15 { 0 } else { 10 };
            }
            (Special, 36 | 37) if self.kind == Em09 => return self.smoke(),
            (Melee, 45) => {
                self.buttons = JUMP;
                self.phase = 10;
            }
            (Combo, 41) => {
                // The next instruction overwrites Down even with time left.
                self.buttons = X;
                self.phase = 35;
                self.timer = 90;
                self.variant = 150;
            }
            (Contact, 34) => {
                if !target::hit_player_body(self.ram, self.actor)? {
                    self.buttons = X;
                    self.phase = 35;
                    self.timer = 10;
                }
            }
            (Contact | Combo, _) => self.ram.write(self.actor + 324, bytes_of(&0f32))?,
            (Ranged, 41) if self.kind == Em11Type66 => {
                if self.timer > 0 {
                    self.buttons = DOWN;
                }
                self.queued = 2;
                self.phase = 35;
                self.timer = 90;
            }
            (Ranged, 41) => {
                if self.flags & 32 == 0 {
                    self.press(X, 60)?;
                    self.variant = 50;
                }
            }
            (Ranged, _) if self.kind == Em11Type66 => self.phase = 10,
            (Counter, _) => self.counter_follow()?,
            (Sentry | Melee | Special, 41 | 42) => self.delayed()?,
            _ => {}
        }
        Ok(())
    }

    fn delayed(&mut self) -> Result<()> {
        if self.phase == 41 {
            if self.flags & 32 != 0 {
                return Ok(());
            }
            if self.kind != Em00Variant {
                self.phase = 42;
                if !matches!(self.kind, Em09 | Em15) {
                    return Ok(());
                }
            }
        } else if self.kind == Em00Variant {
            return Ok(());
        }
        if self.kind != Em00Variant && self.flags & 4 != 0 {
            return Ok(());
        }
        if self.kind == Em25 {
            return self.press(SPECIAL, 90);
        }
        self.face()?;
        self.queued = 4;
        self.phase = 10;
        Ok(())
    }

    fn smoke(&mut self) -> Result<()> {
        if self.phase != 37 {
            if self.flags & 4 != 0 {
                return Ok(());
            }
            let follow = self.roll(100) > 80;
            if self.phase == 35 {
                if follow && self.distance <= 500. {
                    self.buttons = SPECIAL;
                    self.phase = 36;
                } else {
                    self.phase = 10;
                }
                return Ok(());
            }
            if !follow {
                self.phase = 10;
                return Ok(());
            }
            self.phase = 37;
            self.ram.write(self.actor + 1330, bytes_of(&10i16))?;
        }
        self.buttons = DOWN;
        let n = self.ram.read::<i16>(self.actor + 1330)?.wrapping_add(1);
        self.ram.write(self.actor + 1330, bytes_of(&n))?;
        if n >= 30 {
            self.queued = 1;
            self.phase = 10;
        }
        Ok(())
    }

    fn counter_follow(&mut self) -> Result<()> {
        if self.kind == Em06 {
            match self.phase {
                41 => {
                    let time = self.timer;
                    self.timer = time.wrapping_add(1);
                    if time < 60 {
                        self.retreat()?;
                    } else {
                        self.phase = 45;
                    }
                }
                42 => {
                    self.input = tactics::sidestep(&mut self.game.rng);
                    self.phase = 43;
                }
                43 => {
                    self.buttons = self.input;
                    if self.timer > 60 {
                        self.phase = 45;
                    }
                    self.timer = self.timer.wrapping_add(1);
                }
                45 => self.strike(X, 35)?,
                _ => {}
            }
        } else {
            match self.phase {
                41 => {
                    if self.count_down() != 0 {
                        self.phase = 42;
                    } else if self.kind == Em07 {
                        target::turn_away(self.ram, self.actor, self.pal)?;
                        self.buttons = UP;
                        let mut blocked = 0i16;
                        if self.flags & 0x8000 != 0 {
                            let prev = self.ram.read::<i16>(self.actor + 1330)?;
                            if prev > 5 {
                                self.buttons |= u32::from(if self.game.rng.next() & 1 != 0 {
                                    Pad::RIGHT
                                } else {
                                    Pad::LEFT
                                });
                            } else {
                                blocked = prev.wrapping_add(1);
                            }
                        }
                        self.ram.write(self.actor + 1330, bytes_of(&blocked))?;
                    } else {
                        self.retreat()?;
                    }
                }
                42 if self.distance < 200. => {
                    if self.roll(100) > 70 {
                        self.phase = 41;
                        self.timer = 60;
                    } else {
                        self.strike(X, 35)?;
                    }
                }
                42 => self.phase = 43,
                43 => {
                    self.buttons = SPECIAL;
                    self.phase = 35;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
