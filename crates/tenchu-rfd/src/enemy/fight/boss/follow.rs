use super::*;
impl<S: ReadAt> Boss<'_, '_, S> {
    fn ready(&mut self, first: u16) -> bool {
        if self.phase == first {
            if self.flags & 32 != 0 {
                return false;
            }
            self.phase += 1;
        }
        self.flags & BLENDING == 0
    }

    fn step_attack(&mut self) -> Result<()> {
        match self.phase {
            41 | 42 => {
                self.timer = self.timer.wrapping_sub(1);
                if self.timer > 0 {
                    if self.phase == 42 {
                        self.input = DOWN;
                    }
                    self.buttons = self.input;
                } else {
                    self.phase = 45;
                }
            }
            45 => {
                self.input = X;
                self.buttons = X;
                self.face()?;
                self.phase = 35;
            }
            _ => self.darken()?,
        }
        Ok(())
    }

    pub(super) fn follow(&mut self) -> Result<()> {
        if matches!(self.kind, Bs13 | Bs19) {
            return self.step_attack();
        }
        match self.phase {
            41 if self.kind == Bs10 => {
                if self.flags & 32 == 0 {
                    self.phase = 42;
                }
            }
            41 | 42 => {
                if self.ready(41) {
                    self.face()?;
                    self.queued = if self.kind == Bs17 { 2 } else { 4 };
                    self.phase = 10;
                }
            }
            45 if self.kind == Bs17 => {
                if self.flags & (32 | BLENDING) == 0 {
                    self.phase = 41;
                }
            }
            45 if matches!(self.kind, Bs02A | Bs02B | Bs02C) => {
                if self.flags & 32 == 0 {
                    self.phase = 41;
                }
            }
            50 if matches!(self.kind, Bs02A | Bs02B | Bs02C) => {
                if self.distance < 250. {
                    self.phase = 51;
                    self.timer = 0;
                } else {
                    self.buttons = UP;
                }
            }
            51 if matches!(self.kind, Bs02A | Bs02B | Bs02C) => {
                self.buttons = DOWN;
                let previous = self.timer;
                self.timer = self.timer.wrapping_add(1);
                if previous >= if self.pal { 50 } else { 60 } {
                    self.back_attack()?;
                }
            }
            45 | 46 if self.kind == Bs01 => {
                if self.ready(45) {
                    self.face()?;
                    if self.variant > 30 {
                        self.queued = 4;
                        self.variant = 0;
                        self.phase = 10;
                    } else {
                        self.item(11)?;
                    }
                }
            }
            45 | 46 | 50 | 51 if matches!(self.kind, Bs05 | Bs05AlternateA | Bs05AlternateB) => {
                let second = self.phase >= 50;
                if self.ready(if second { 50 } else { 45 }) {
                    self.face()?;
                    if second && self.roll(100) > 75 {
                        self.queued = 2;
                        self.phase = 35;
                    } else if second && self.kind == Bs05 {
                        self.start(2);
                    } else {
                        self.press(X);
                        self.face()?;
                    }
                }
            }
            50 | 51 if matches!(self.kind, Bs01 | Bs04 | Pl20 | Pl01 | Pl02) => {
                if self.ready(50) {
                    if matches!(self.kind, Pl20 | Pl01 | Pl02) {
                        self.face()?;
                    }
                    self.queued = 0x20000;
                    self.phase = 52;
                }
            }
            52 | 53 if self.kind == Bs01 => {
                if self.ready(52) {
                    self.face()?;
                    self.item(if self.variant > 30 { 18 } else { 11 })?;
                }
            }
            52..=54 if self.kind == Bs04 => {
                if self.phase == 54 || self.ready(52) {
                    self.phase = 54;
                    let action = self.roll(100);
                    if self.distance < 600. {
                        self.queued = if action >= 70 { 4 } else { 0x20000 };
                        self.phase = 10;
                    } else if action >= 90 {
                        self.buttons = 0x40000000;
                    } else if action >= 60 {
                        self.queued = 4;
                        self.phase = 10;
                    } else {
                        self.start(2);
                    }
                }
            }
            51 | 52 if self.kind == Bs21 => {
                if self.ready(51) {
                    self.face()?;
                    if self.roll(100) < 60 {
                        self.queued = 2;
                    } else {
                        self.buttons = B;
                        self.input = B;
                    }
                    self.phase = 10;
                }
            }
            45 | 46 | 60 | 61 if self.kind == Pl01 => {
                let finisher = self.phase >= 60;
                if self.ready(if finisher { 60 } else { 45 }) {
                    self.face()?;
                    self.queued = if finisher { 0x20000 } else { 0x8000000 };
                    self.phase += 1;
                }
            }
            47 | 52 | 53 | 62 if self.kind == Pl01 && self.flags & (32 | BLENDING) == 0 => {
                match self.phase {
                    52 => {
                        self.face()?;
                        self.queued = 0x8000000;
                        self.phase = 53;
                    }
                    62 => {
                        self.face()?;
                        self.queued = 4;
                        self.phase = 10;
                    }
                    _ => {
                        self.queued = 0;
                        self.item(23)?;
                    }
                }
            }
            52 if self.kind == Pl20 && self.flags & (32 | BLENDING) == 0 => self.duel_item()?,
            52 if self.kind == Pl02 && self.flags & (32 | BLENDING) == 0 => {
                if self.roll(100) <= 60 {
                    self.phase = 41;
                } else if self.game.rng.next() & 1 != 0 {
                    self.phase = 10;
                } else {
                    self.item(26)?;
                }
            }
            _ if matches!(self.kind, Bs08A | Bs08B) => self.darken()?,
            _ => {}
        }
        Ok(())
    }

    fn duel_item(&mut self) -> Result<()> {
        self.queued = 0;
        if self.roll(100) > 60 || self.ram.read::<u16>(self.actor + OPTION)? != 0 {
            let item = match self.roll(100) {
                76.. => 23,
                51.. if self.ram.read::<u8>(self.actor + 914)? & 4 != 0 => {
                    self.phase = 10;
                    return Ok(());
                }
                51.. => 14,
                26.. => 18,
                _ => 11,
            };
            self.item(item)?;
        } else if wounded(self.ram, self.actor, 0.5)? {
            self.ram.write(self.actor + OPTION, bytes_of(&1u16))?;
            self.item(3)?;
        } else {
            self.phase = 10;
        }
        Ok(())
    }
}
