use super::*;

impl<S: ReadAt> Boss<'_, '_, S> {
    pub(super) fn decide(&mut self) -> Result<()> {
        let mut skip_reset = false;
        match self.kind {
            Bs08A if wounded(self.ram, self.actor, 0.6)? => {
                self.buttons = SPECIAL;
                return Ok(());
            }
            Bs08A | Bs08B | Bs18 => {
                let Some(retreat) = self.stage_three()? else {
                    return Ok(());
                };
                skip_reset = retreat;
            }
            Bs13 => {
                if self.combat & VISIBLE != 0 {
                    self.turn()?;
                } else {
                    self.phase = if self.combat & 0x100 != 0 {
                        flags(self.ram, self.actor + COMBAT, 0x100, 0)?;
                        50
                    } else {
                        0
                    };
                    return self.search();
                }
            }
            _ => {}
        }
        if !skip_reset {
            if self.distance > self.ranges.far && self.restart()? {
                self.phase = 0;
            }
            if matches!(self.kind, Bs08A | Bs08B) && self.phase >= 1 && self.combat & 0x1000000 != 0
            {
                self.phase = 35;
                self.buttons = if self.roll(100) > 80 { X } else { B };
            }
        }
        match self.phase {
            0 | 1 => self.pursue()?,
            2 if matches!(self.kind, Bs08A | Bs08B | Bs18) => self.advance_to_point()?,
            10 => self.choose()?,
            12 => {
                let action = self.tactic(1)?;
                self.start_movement(action, 30);
                if action == 8
                    && matches!(
                        self.kind,
                        Bs01 | Bs02A | Bs02B | Bs02C | Bs03A | Bs03B | Bs04 | Pl20 | Pl01 | Pl02
                    )
                {
                    self.queued = if self.distance > 200. { 0x100 } else { 0x200 };
                }
            }
            13 if matches!(self.kind, Bs04 | Bs06A | Bs06B | Bs21 | Bs22) => {
                if self.count_down() > 0 {
                    self.retreat()?;
                } else {
                    self.face()?;
                    self.phase = 0;
                }
            }
            20 | 30 => self.moving()?,
            35 if matches!(self.kind, Bs08A | Bs08B | Bs10 | Bs13 | Bs18 | Bs19) => self.phase = 10,
            35 => {
                self.phase = 0;
                self.buttons = self.input;
            }
            40 => self.attack()?,
            _ => self.follow()?,
        }
        Ok(())
    }

    fn restart(&self) -> Result<bool> {
        Ok(match self.kind {
            Bs08A | Bs08B | Bs13 | Bs18 => self.phase > 5,
            Bs02A | Bs02B | Bs02C => {
                (10..=40).contains(&self.phase) && self.ram.read::<i16>(self.actor + OPTION)? == 0
            }
            Bs00 | Bs16 | Bs17 | Bs01 | Bs05 | Bs05AlternateA | Bs05AlternateB | Bs10 | Bs19 => {
                (10..=40).contains(&self.phase)
            }
            _ => (10..40).contains(&self.phase),
        })
    }

    fn pursue(&mut self) -> Result<()> {
        if self.phase == 0 {
            match self.kind {
                Bs08A | Bs08B => {
                    self.ram.write(self.actor + FRAME, bytes_of(&0u16))?;
                    self.discard(11)?;
                    self.discard(9)?;
                    self.phase = 1;
                    return Ok(());
                }
                Bs10 | Bs13 | Bs18 => self.ram.write(self.actor + FRAME, bytes_of(&0u16))?,
                Bs02A | Bs02B | Bs02C => {
                    let actor = self.actor;
                    if self.ram.read::<u8>(self.ram.read::<u32>(actor + 816)?)? != 25
                        && self.ram.read::<i16>(actor + CHOSEN)? == 0
                    {
                        self.discard(3)?;
                        if self.ram.read::<i16>(actor + OPTION)? == 0
                            && wounded(self.ram, actor, 0.3)?
                            && self.roll(100) > 50
                        {
                            self.ram.write(actor + OPTION, bytes_of(&[1i16, 1]))?;
                        }
                    }
                }
                _ => {}
            }
            self.phase = 1;
        }
        if matches!(self.kind, Bs08A | Bs08B | Bs18 | Bs13) {
            return self.chase();
        }
        self.ram.write(
            self.ranges.context + 40,
            bytes_of(&[self.ranges.pursue.to_bits(), u32::from(self.ranges.jump)]),
        )
    }

    fn emergency(&mut self) -> Result<()> {
        if self.distance >= 450. {
            return self.item(0x100 | 3);
        }
        if self.flags & 0x8000 == 0 {
            self.face()?;
            self.queued = 0x20000;
        } else if self.flags & 32 == 0 {
            self.face()?;
            if self.game.rng.next() & 1 == 0 {
                self.queued = 4;
            } else if self.distance <= 4. {
                self.queued = 0x200;
            }
        }
        Ok(())
    }

    fn choose(&mut self) -> Result<()> {
        if matches!(self.kind, Bs02A | Bs02B | Bs02C)
            && self.ram.read::<i16>(self.actor + OPTION)? != 0
        {
            return self.emergency();
        }
        if matches!(
            self.kind,
            Bs00 | Bs16 | Bs17 | Bs01 | Bs04 | Bs05 | Bs05AlternateA | Bs05AlternateB | Bs11 | Bs19
        ) && focus::attack_mask(self.ram, self.actor)? != 0
        {
            self.buttons = B;
            return Ok(());
        }
        if !attention::facing(self.ram, self.actor, FRAC_PI_3)? {
            if matches!(self.kind, Bs10 | Bs13) {
                self.timer = self.roll(100) + 20;
                self.phase = 20;
                // BS13 continues on to roll a mode after setting the timer.
                if self.kind == Bs10 {
                    self.input = 0;
                    return Ok(());
                }
            } else {
                return self.turn();
            }
        }
        if self.ranges.defender & 0x800000 != 0 && !matches!(self.kind, Bs10 | Bs13) {
            if !matches!(self.kind, Bs00 | Bs16 | Bs17 | Pl20 | Pl01 | Pl02) && self.roll(100) > 60
            {
                self.buttons = 0x40000000;
            } else {
                self.sidestep();
            }
            return Ok(());
        }
        self.phase = if self.tactic(0)? != 0 { 40 } else { 12 };
        Ok(())
    }

    fn moving(&mut self) -> Result<()> {
        let walking = self.phase == 30;
        let defend = walking && !matches!(self.kind, Bs08A | Bs08B | Bs10 | Bs11 | Bs13 | Bs19);
        if defend {
            self.turn()?;
        }
        if self.count_down() <= 0 {
            self.phase = if defend { 0 } else { 10 };
            return Ok(());
        }
        if matches!(self.kind, Bs08A | Bs08B) {
            return self.archer_move(walking);
        }
        if defend {
            self.buttons = self.input;
            if matches!(self.kind, Bs05 | Bs05AlternateA | Bs05AlternateB) {
                return Ok(());
            }
            if self.kind != Bs18 && self.distance < 200. {
                self.buttons = DOWN;
            }
            if self.distance < self.ranges.near && focus::attack_mask(self.ram, self.actor)? != 0 {
                if self.kind == Bs18
                    || (!matches!(self.kind, Bs06A | Bs06B | Bs21 | Bs22 | Pl20 | Pl01 | Pl02)
                        && self.roll(100) < 70)
                {
                    self.buttons = B;
                } else {
                    self.queued = 0x20000;
                }
            }
            return Ok(());
        }
        match self.kind {
            Bs13 | Bs18 | Bs19 => self.buttons = self.input,
            Bs11 if walking => {
                self.buttons = self.input;
                if self.buttons & UP != 0 && self.distance < 170. {
                    self.phase = 10;
                }
            }
            Bs11 => {}
            _ if self.distance < 170. => self.queued = 0x20000,
            _ => self.buttons = self.input,
        }
        if self.combat & VISIBLE != 0 {
            if walking && matches!(self.kind, Bs10 | Bs11) {
                self.turn()?;
            } else {
                target::approach(self.ram, self.actor, self.target, FRAC_PI_3, self.pal)?;
            }
        }
        Ok(())
    }

    fn archer_move(&mut self, walking: bool) -> Result<()> {
        if self.distance < 160. {
            if !walking {
                self.phase = 35;
                self.turn()?;
                self.buttons = if self.roll(100) > 90 { X } else { B };
                return Ok(());
            }
            self.buttons = if self.roll(100) < 80 { B } else { DOWN };
        } else if walking {
            self.buttons = if self.distance < 250. {
                DOWN
            } else {
                self.input
            };
        }
        if focus::attack_mask(self.ram, self.actor)? != 0 {
            if !walking || self.roll(100) < 70 {
                self.buttons = B;
            } else {
                self.queued = 0x20000;
            }
        } else if walking {
            target::approach(self.ram, self.actor, self.target, FRAC_PI_3, self.pal)?;
        }
        Ok(())
    }
}
