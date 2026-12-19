use super::*;

impl<S: ReadAt> Fight<'_, '_, S> {
    pub(super) fn turn(&mut self) -> Result<()> {
        target::turn_toward(self.ram, self.actor, self.pal)
    }

    pub(super) fn face(&mut self) -> Result<()> {
        face(self.ram, self.actor, self.target)
    }

    pub(super) fn retreat(&mut self) -> Result<()> {
        self.buttons = self.game.retreat(self.ram, self.actor, self.pal)?;
        Ok(())
    }

    pub(super) fn count_down(&mut self) -> i32 {
        let previous = self.timer;
        self.timer = self.timer.wrapping_sub(1);
        previous
    }

    pub(super) fn move_choice(&mut self) -> Result<()> {
        let action = self.select(1)?;
        let duration = match self.kind {
            Em00Sentry | Em00Type48 => self.roll(60) + 30,
            kind if self.ranges.style == Ranged && kind != Em11Type66 => 60,
            _ => 30,
        };
        let (input, phase, queued) = tactics::movement(&mut self.game.rng, action);
        self.timer = tactics::ticks(duration, self.pal);
        self.input = input.unwrap_or(self.input);
        self.phase = phase.unwrap_or(self.phase);
        self.queued = queued.unwrap_or(self.queued);
        if action == 8
            && self.ranges.style == Melee
            && !matches!(self.kind, Em03 | Em03Variant | Em28 | Em28Variant)
        {
            self.queued = if self.distance > 200. { 0x100 } else { 0x200 };
        }
        Ok(())
    }

    fn backstep(&mut self) {
        if self.distance < 170. {
            self.queued = 0x20000;
        } else {
            self.buttons = self.input;
        }
    }

    fn forward(&mut self) {
        self.buttons = self.input;
        if self.buttons & UP != 0 && self.distance < 170. {
            self.phase = 10;
        }
    }

    fn close_combo(&mut self, walking: bool) -> Result<()> {
        if self.distance >= 140. {
            if walking {
                self.buttons = self.input;
            }
        } else if walking {
            if self.roll(100) > 70 {
                self.buttons = DOWN;
            } else {
                self.phase = 35;
                self.face()?;
                self.timer = self.roll(100);
                self.buttons = if self.roll(100) > 40 { X } else { B };
            }
        } else {
            self.buttons = if self.roll(100) > 60 { X } else { B };
            self.phase = 35;
            self.face()?;
            self.timer = self.roll(100);
        }
        Ok(())
    }

    pub(super) fn moving(&mut self) -> Result<()> {
        let walking = self.phase == 30;
        if walking && matches!(self.kind, Em09 | Em15) {
            self.turn()?;
            if self.count_down() > 0 {
                self.buttons = if self.distance < 200. {
                    DOWN
                } else {
                    self.input
                };
            } else {
                self.phase = 0;
            }
            return Ok(());
        }
        if self.count_down() <= 0 {
            self.phase = 10;
            return Ok(());
        }
        let mut turn = false;
        match self.ranges.style {
            Sentry => {
                match self.kind {
                    Em05Type57 => self.buttons = self.input,
                    Em00Sentry | Em00Variant => {
                        if walking {
                            self.forward();
                        }
                    }
                    _ => self.backstep(),
                }
                turn = walking && self.kind != Em05Type57;
            }
            Combo if self.kind == Em00Type48 => {
                if walking {
                    self.forward();
                    turn = true;
                }
            }
            Combo => self.close_combo(walking)?,
            Melee => self.backstep(),
            Contact => {
                if self.kind != Em12Type67 && self.distance < 140. {
                    if self.roll(100) > if walking { 60 } else { 75 } {
                        self.buttons = DOWN;
                    } else {
                        // The random duration is drawn before being replaced.
                        self.contact()?;
                        self.timer = 10;
                        return Ok(());
                    }
                } else if walking {
                    self.buttons = self.input;
                }
            }
            Ranged if walking && self.kind == Em00Type47 => {
                turn = true;
                self.buttons = self.input;
            }
            Ranged if walking && self.kind != Em11Type66 && self.distance < 140. => {
                self.buttons = B;
                self.phase = 35;
                self.face()?;
                self.timer = self.roll(30);
            }
            Ranged | Counter => {
                if walking {
                    self.buttons = self.input;
                }
            }
            Special if matches!(self.kind, Em10 | Em23 | Em25) => {
                self.backstep();
                turn = walking;
            }
            Special => self.buttons = self.input,
        }
        if self.combat & VISIBLE != 0 {
            if turn {
                self.turn()?;
            } else {
                target::approach(self.ram, self.actor, self.target, FRAC_PI_3, self.pal)?;
            }
        }
        Ok(())
    }
}
