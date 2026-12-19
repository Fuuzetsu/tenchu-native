use super::*;
impl<S: ReadAt> Boss<'_, '_, S> {
    pub(super) fn press(&mut self, buttons: u32) {
        self.buttons = buttons;
        self.input = buttons;
        self.phase = 35;
        self.timer = 0;
    }
    pub(super) fn start(&mut self, queued: u32) {
        self.queued = queued;
        self.phase = 35;
        self.timer = 0;
    }
    fn jump_attack(&mut self, phase: u16) -> Result<()> {
        self.buttons = JUMP;
        self.input = JUMP;
        self.phase = phase;
        self.variant = 1;
        self.face()
    }
    fn prepare_roll(&mut self, queued: u32, phase: u16) {
        self.queued = queued;
        self.phase = phase;
        self.timer = 0;
        self.variant = self.roll(100) as i16;
    }
    pub(super) fn back_attack(&mut self) -> Result<()> {
        self.press(X | DOWN);
        self.variant = 40;
        self.face()
    }

    fn attack_22(&mut self) {
        self.variant = match self.roll(100) {
            0..40 => 10,
            40..65 => 20,
            _ => 30,
        };
        self.press(X);
    }

    fn counter_22(&mut self, back: bool) -> Result<()> {
        if back {
            let low = self.roll(100) < 60;
            let second = self.roll(100);
            self.variant = match (low, second) {
                (true, 0..60) => 40,
                (true, _) => 50,
                (false, 0..20) => 60,
                (false, 20..65) => 70,
                _ => 80,
            };
            self.press(X | DOWN);
        } else {
            self.attack_22();
        }
        self.face()?;
        if self.ranges.defender & 0x100 != 0 && self.ram.read::<f32>(self.actor + 1304)? < 200. {
            let odds = self.roll(100);
            if back && odds < 30 {
                self.attack_22();
                self.face()?;
            } else if !back && odds < 15 {
                self.start(2);
            }
        }
        Ok(())
    }

    pub(super) fn attack(&mut self) -> Result<()> {
        let action = self.tactic(2)?;
        match (self.kind, action) {
            (_, 15) => self.buttons = 0x40000000,
            (_, 16) => self.phase = 12,
            (_, 17) => self.phase = 10,
            (
                Bs00 | Bs16 | Bs17 | Bs01 | Bs03A | Bs03B | Bs04 | Bs05 | Bs05AlternateA
                | Bs05AlternateB | Bs11 | Bs18 | Pl20 | Pl01 | Pl02,
                0,
            )
            | (Bs08A | Bs08B, 4) => {
                self.press(X);
                self.face()?;
            }
            (Bs00, 1) => {
                self.queued = 1;
                self.face()?;
            }
            (Bs00, 2) | (Bs08A | Bs08B, 0) => {
                self.queued = 2;
                self.face()?;
            }
            (Bs00, 3) | (Bs16 | Bs01 | Bs05 | Bs05AlternateA | Bs05AlternateB, 1) => {
                self.phase = 41;
                self.face()?;
            }
            (Bs00 | Bs11, 4)
            | (Bs16 | Bs17, 3)
            | (Bs01, 8)
            | (Bs03A | Bs03B | Bs04 | Bs06A | Bs06B | Bs22, 5)
            | (Bs05 | Bs05AlternateA | Bs05AlternateB, 6)
            | (Bs21, 7) => self.press(B),
            (Bs16, 2) if self.distance > 300. => {
                self.phase = 41;
                self.face()?;
            }
            (Bs16, 2) | (Bs17, 1) => {
                self.buttons = SPECIAL;
                self.input = SPECIAL;
                self.phase = 35;
            }
            (Bs17, 2) => {
                if self.distance <= 300. {
                    self.phase = 41;
                } else {
                    self.phase = 45;
                    self.queued = 0x20000;
                }
                self.face()?;
            }
            (Bs01, 2) => self.jump_attack(10)?,
            (Bs01 | Bs05AlternateA | Bs05AlternateB, 3) => self.prepare_roll(0x20000, 45),
            (Bs01 | Bs05 | Bs05AlternateA | Bs05AlternateB, 4) => self.prepare_roll(0x20000, 50),
            (Bs01, 5) => {
                self.phase = 60;
                self.timer = 0;
            }
            (Bs01, 7) => {
                if self.ram.read::<f32>(self.actor + 72)?
                    <= self.ram.read::<f32>(self.actor + 80)? * 0.4
                {
                    self.press(SPECIAL);
                } else {
                    self.phase = 10;
                    self.timer = 0;
                }
            }
            (Bs02A | Bs02B | Bs02C, 0 | 1) => {
                let roll = self.roll(100);
                self.variant = if action == 0 {
                    if roll > 60 { 10 } else { 1 }
                } else if roll > 70 {
                    30
                } else {
                    20
                };
                self.press(if action == 0 { X } else { X | UP });
                self.face()?;
            }
            (Bs02A | Bs02B | Bs02C, 2) => self.back_attack()?,
            (Bs02A | Bs02B | Bs02C, 3 | 9) => {
                self.buttons = if action == 3 { SPECIAL } else { B };
                self.phase = 35;
                self.timer = tactics::ticks(self.roll(100), self.pal);
                self.face()?;
            }
            (Bs02A | Bs02B | Bs02C, 4) | (Bs10, 2) | (Pl20 | Pl01, 1) | (Pl02, 2) => {
                self.phase = 41
            }
            (Bs02A | Bs02B | Bs02C, 5) => {
                self.queued = 2;
                self.phase = 10;
            }
            (Bs02A | Bs02B | Bs02C, 7) => {
                self.queued = 0x20000;
                self.phase = 45;
            }
            (Bs02A | Bs02B | Bs02C, 8) | (Pl20, 4) | (Pl01 | Pl02, 3) => self.phase = 50,
            (Bs03A | Bs03B | Bs04 | Bs11, 1) | (Bs08A | Bs08B, 3) | (Bs18 | Pl20, 2) => {
                self.press(SPECIAL);
                self.face()?;
            }
            (Bs03A | Bs03B, 2) | (Bs19, 5) => self.start(1),
            (Bs01, 6)
            | (Bs03A | Bs03B | Bs22, 4)
            | (Bs04 | Bs05, 3)
            | (Bs05AlternateA | Bs05AlternateB, 5)
            | (Bs06A | Bs06B | Bs11, 2)
            | (Bs19 | Bs21, 1) => self.start(2),
            (Bs03A | Bs03B, 3) | (Bs21, 2 | 5) | (Bs22, 2) => self.start(4),
            (Bs04, 2) | (Bs06A | Bs06B, 1 | 4) | (Bs11, 3) => {
                self.phase = 41;
                self.timer = 0;
                self.face()?;
            }
            (Bs04, 4) => {
                self.phase = 50;
                self.timer = 0;
            }
            (Bs05 | Bs05AlternateA | Bs05AlternateB, 2) => self.prepare_roll(0x10000, 45),
            (Bs05, 5) | (Bs06A | Bs06B, 3) => self.press(SPECIAL),
            (Bs06A | Bs06B, 0) => {
                if self.distance > 300. {
                    self.input = DOWN;
                    self.phase = 30;
                } else {
                    self.press(X);
                    self.face()?;
                }
            }
            (Bs08A | Bs08B | Bs18, 1) => {
                self.queued = 4;
                self.phase = 41;
                self.face()?;
            }
            (Bs08A | Bs08B, 2) => self.item(0x100 | 11)?,
            (Bs08A | Bs08B | Bs18 | Bs10, 5) | (Bs13, 4) | (Bs19, 6) => {
                self.buttons = B;
                self.phase = 35;
                self.timer = self.roll(100);
                self.face()?;
            }
            (Bs10, 0 | 1) => {
                self.buttons = X;
                self.phase = 35;
                self.timer = 90;
                self.face()?;
            }
            (Bs10 | Bs21 | Bs22, 3) => {
                self.queued = 0x20000;
                self.phase = 41;
            }
            (Bs10, 4) => {
                self.buttons = SPECIAL;
                self.phase = 35;
                self.face()?;
            }
            (Bs13 | Bs19, 0) => {
                self.press(X);
                self.variant = 0;
                self.face()?;
            }
            (Bs13, 1) => {
                self.start(1);
                self.variant = 1;
                self.face()?;
            }
            (Bs13 | Bs19, 2 | 3) => {
                if action == 2 {
                    self.input = tactics::sidestep(&mut self.game.rng);
                    self.variant = 1;
                    self.phase = 41;
                } else {
                    self.variant = 0;
                    self.phase = 42;
                }
                self.timer = 30;
                self.face()?;
            }
            (Bs18, 4) => {
                self.start(2);
                self.face()?;
            }
            (Bs19, 4) => {
                self.press(SPECIAL);
                self.variant = 1;
                self.face()?;
            }
            (Bs21, 0) => {
                self.variant = match self.roll(100) {
                    0..45 => 10,
                    45..75 => 20,
                    _ => 30,
                };
                self.press(X);
                self.face()?;
            }
            (Bs21, 4) => {
                self.queued = 0x10000;
                self.phase = 51;
            }
            (Bs21, 6) => {
                self.queued = 1;
                self.phase = 10;
            }
            (Bs22, 0 | 1) => self.counter_22(action == 1)?,
            (Pl20, 3) | (Pl01, 5) => self.jump_attack(35)?,
            (Pl20, 5) | (Pl01, 6) | (Pl02, 4) => {
                self.press(B);
                self.timer = self.roll(100);
                self.face()?;
            }
            (Pl01, 2) => self.phase = 45,
            (Pl01, 4) => self.phase = 60,
            (Pl02, 1) => self.item(26)?,
            _ => {}
        }
        Ok(())
    }
}
