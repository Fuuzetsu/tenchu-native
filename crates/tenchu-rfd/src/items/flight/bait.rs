use super::*;

impl Flight<'_, '_> {
    pub(super) fn deflect(&mut self) -> Result<()> {
        let hit = self.source()?;
        fuse::deflect(self.ram, self.rng, self.item, hit)?;
        Ok(())
    }

    pub(super) fn move_bait(&mut self) -> Result<()> {
        let hit = self.advance()?;
        if hit & motion::FLOOR != 0 {
            self.schedule(self.frame.land_bait)?;
        } else if hit != 0 {
            self.schedule(self.frame.bounce_bait)?;
        }
        Ok(())
    }

    pub(super) fn side_throw(&mut self, yaw: f32, mode: i8) -> Result<f32> {
        let side = wrap(yaw + FRAC_PI_2);
        let offset = if mode == 1 { -20. } else { 20. };
        let mut p = self.read::<[f32; 3]>(POSITION)?;
        p[0] += side.sin() * offset;
        p[2] += side.cos() * offset;
        self.write(POSITION, p)?;
        self.flags(0, IN_FLIGHT)?;
        Ok(wrap(yaw + if mode == 1 { 2.792527 } else { -2.792527 }))
    }

    pub(super) fn release_y(mode: i8) -> f32 {
        // Mode zero falls into the two drop modes, overwriting the aimed rebound.
        if matches!(mode, 0 | 8 | 9) { 1. } else { -2. }
    }

    fn throw_bait(&mut self) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        let yaw = self.ram.read::<f32>(owner + 160 + 132)?;
        let mode = self.read::<i8>(MODE)?;
        let (mut speed, heading) = match mode {
            1 | 2 => (7., self.side_throw(yaw, mode)?),
            8 | 9 => (0., yaw),
            _ => (14., wrap(yaw + 0.05235988)),
        };
        if self.pal() {
            speed *= 1.2;
        }
        self.write(TIMER, 0i16)?;
        self.write(POST, self.frame.spin)?;
        self.write(ROTATION, [0., heading])?;
        let v = aim::thrown(self.ram, self.item, heading)?;
        self.write(SURFACE_NORMAL, normalize(v).extend(0.).to_array())?;
        let dy = Self::release_y(mode);
        self.start(v, speed, dy)?;
        self.write(136, [2u8, 0])?;
        self.write(64, 10f32)?;
        self.flags(0, IGNORE_OWNER)?;
        self.write(HIT_BODY, 0u32)?;
        self.notice()?;
        self.write(REBOUND, -4f32)
    }

    fn toss_aside(&mut self) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        let angle = wrap(self.ram.read::<f32>(owner + 52)? + FRAC_PI_2);
        self.write(POST, self.frame.spin)?;
        self.write(ROTATION + 4, angle)?;
        self.start(aim::heading(angle), if self.pal() { 4.8 } else { 4. }, -6.)?;
        self.write(136, [0u8; 2])?;
        self.flags(ACTIVE, 0)?;
        self.write(TIMER, 0i16)
    }

    pub(super) fn bait(&mut self, op: u32, phase: i16) -> Result<()> {
        if phase == 0 {
            match op {
                op::ThrowBait => self.throw_bait()?,
                op::TossBait => self.toss_aside()?,
                op::BounceBait => {
                    let angle = aim::turn(self.ram, self.item, self.item + VELOCITY)?.acos();
                    self.write(ROTATION + 4, angle)?;
                    self.write(HIT_BODY, 0u32)?;
                    self.write(SPEED, self.read::<f32>(SPEED)? * 0.7)?;
                    self.flags(IGNORE_OWNER, 0)?;
                    self.write(PHASE, 1i16)?;
                }
                _ => unreachable!(),
            }
        }
        if op != op::TossBait {
            self.deflect()?;
        }
        self.horizontal(op == op::ThrowBait)?;
        self.move_bait()?;
        self.effects |= DRAW | PROJECT;
        Ok(())
    }
}
