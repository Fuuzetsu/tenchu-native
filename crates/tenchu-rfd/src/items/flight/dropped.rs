use super::*;

impl Flight<'_, '_> {
    pub(super) fn resolve(&mut self) -> Result<()> {
        let hit = self.advance()?;
        if hit == 0 {
            return Ok(());
        }
        let ground = hit & motion::FLOOR != 0;
        if !ground && hit & motion::CEILING != 0 {
            self.write(STEP + 4, 0f32)?;
        }
        let flags = self.read::<u32>(FLAGS)?;
        match self.read::<i16>(CATEGORY)? {
            10002 => {
                self.schedule(self.frame.return_hook)?;
                self.flags(0, BOUNCE)?;
            }
            10009 | 10011 | 10059 if ground && flags & BOUNCE != 0 => {
                self.schedule(self.frame.bounce_drop)?
            }
            10022 => self.schedule(if ground {
                self.frame.settle
            } else {
                self.frame.grenade
            })?,
            10030 => {
                let stick = ground || flags & motion::SPECIAL_WALL == 0;
                self.contact(stick)?;
                if ground {
                    for p in [HEAD, POSITION] {
                        self.write(p + 4, self.read::<f32>(p + 4)? - 20.)?;
                    }
                }
                if ground || !stick {
                    self.write(64, [10f32, -10.])?;
                }
                if stick {
                    self.activate(true)?;
                }
            }
            _ => self.contact(ground)?,
        }
        Ok(())
    }

    pub(super) fn bounce(&mut self, phase: i16, bait: bool) -> Result<()> {
        self.effects |= DRAW;
        if phase == 0 {
            let timer = self.read::<i16>(TIMER)?;
            let again = if bait {
                self.write(TIMER, timer.wrapping_add(1))?;
                timer < 4
            } else {
                self.write(TIMER, timer.wrapping_sub(1))?;
                timer > 0
            };
            if !again {
                self.activate(!bait)?;
                self.write(POST, self.frame.empty)?;
                return self.write(PHASE, 2i16);
            }
            let mut speed = self.rng.unit() * 1.5 + if bait { 2. } else { 4. };
            let rise = self.read::<f32>(REBOUND)?;
            self.write(STEP + 4, rise)?;
            let mut next = (self.rng.unit() * 0.2 + 0.5) * rise;
            if bait {
                self.flags(IGNORE_OWNER, 0)?;
            }
            if self.pal() {
                speed *= 1.2;
                if bait {
                    next *= 1.2;
                }
            }
            self.write(SPEED, speed)?;
            self.write(REBOUND, next)?;
            self.write(STEP + 12, 0f32)?;
            self.write(PHASE, 1i16)?;
        } else if matches!(phase, 2 | 3) {
            if settle::support(self.ram, &mut self.motion, self.item, self.frame.manager)?
                == settle::Support::Lost
            {
                self.schedule(self.frame.throw_bait)?;
                self.write(MODE, 9i8)?;
                self.flags(ACTIVE, 0)?;
            }
            bodies::stagger(
                self.ram,
                self.item,
                self.frame.manager + manager::CONTACT_INDEX,
                2,
                0,
            )?;
            return Ok(());
        }
        if bait {
            self.deflect()?;
            self.horizontal(false)?;
            self.move_bait()?;
            self.effects |= PROJECT;
        } else {
            self.horizontal(false)?;
            self.resolve()?;
            self.effects |= STAGGER;
        }
        Ok(())
    }

    fn grenade(&mut self, mode: i8) -> Result<()> {
        if self.rng.below(10) < 3 || !matches!(mode, 5 | 7) {
            let pal = self.pal();
            if fuse::start(self.ram, self.actors, self.item, pal, self.frame.countdown)? {
                self.effects |= REGISTER;
            }
            if self.read::<u32>(FLAGS)? & HAS_FUSE == 0 {
                self.effects |= LIGHT;
                self.flags(0, HAS_FUSE)?;
            }
            self.write(TIMER, 0i16)
        } else {
            self.flags(0, BOUNCE)?;
            self.write(TIMER, 3i16)
        }
    }

    fn smoke(&mut self, code: i16) -> Result<()> {
        if self.rng.below(10) < 3 {
            if code == 10011 {
                self.write(POST, self.frame.smoke)?;
            }
            self.write(TIME, 0i16)?;
            self.write(TIMER, 0i16)
        } else {
            self.flags(0, BOUNCE)?;
            let bounce = -2. - self.rng.unit();
            self.write(REBOUND, bounce)?;
            let timer = self.rng.below(3) as i16 + 2;
            self.write(TIMER, timer)
        }
    }

    pub(super) fn dropped(&mut self, phase: i16) -> Result<()> {
        if phase == 0 {
            self.write(REBOUND, -2f32)?;
            let mode = self.read::<i8>(MODE)?;
            let angle = self.read::<f32>(HEADING)?;
            match self.read::<i16>(CATEGORY)? {
                10008 => return self.write(TIMER, 3i16),
                10030 => {
                    self.write(POST, self.frame.pinwheel)?;
                    self.write(HIT_BODY, 0u32)?;
                }
                10009 => self.grenade(mode)?,
                code @ (10011 | 10059) => self.smoke(code)?,
                10012 => {
                    self.write(HIT_BODY, 0u32)?;
                    self.flags(RESERVED, 0)?;
                    self.notice()?;
                    self.write(POST, self.frame.spin)?;
                    self.write(TIMER, 0i16)?;
                    self.write(ROTATION + 4, angle)?;
                    let bounce = -2. - self.rng.unit();
                    self.write(REBOUND, bounce)?;
                }
                _ => self.write(TIMER, 0i16)?,
            }
            let (mut speed, base) = match mode {
                5 => (3., -8.),
                7 => (6., -10.),
                _ => (4., -9.),
            };
            let mut dy = base - self.rng.unit();
            if self.pal() {
                speed *= 1.2;
                dy *= 1.2;
            }
            self.start(aim::heading(angle), speed, dy)?;
        }
        self.horizontal(true)?;
        self.resolve()?;
        self.effects |= DRAW;
        Ok(())
    }
}
