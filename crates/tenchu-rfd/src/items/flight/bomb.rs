//! Smoke and flash shells sweep at radius ten even while an expanding
//! cloud owns the collision body. Only the initial smoke or flash arc skips speed decay.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bomb {
    Smoke,
    Flash,
    Grenade,
}

impl Flight<'_, '_> {
    fn bomb_launch(&mut self, kind: Bomb) -> Result<()> {
        let grenade = kind == Bomb::Grenade;
        let owner = self.read::<u32>(OWNER)?;
        if grenade {
            self.start_grenade()?;
        } else {
            if kind == Bomb::Smoke {
                self.write(POST, self.frame.smoke)?;
            }
            self.write(TIME, 0i16)?;
        }
        let yaw = self.ram.read::<f32>(owner + 160 + 132)?;
        let mode = self.read::<i8>(MODE)?;
        let (mut speed, heading, dy) = match mode {
            1 | 2 => (
                if grenade { 7. } else { 10. },
                self.side_throw(yaw, mode)?,
                -2.,
            ),
            8 | 9 => (0., yaw, 1.),
            10 => {
                let speed = self.rng.unit() * 2. + 10.;
                let heading = wrap(self.ram.read::<f32>(owner + 52)? + std::f32::consts::PI);
                self.write(POSITION, self.ram.read::<[f32; 4]>(owner + POSITION)?)?;
                self.flags(0, TRIGGERED | IN_FLIGHT)?;
                (speed, heading, 1.)
            }
            _ if grenade => (18., wrap(yaw + 0.05235988), 0.),
            _ => (12., yaw, 24.),
        };
        if self.pal() {
            speed *= 1.2;
        }
        let direction = aim::thrown(self.ram, self.item, heading)?;
        self.write(SURFACE_NORMAL, (-direction).extend(0.).to_array())?;
        self.write(TIMER, 0i16)?;
        let dy = if grenade { Self::release_y(mode) } else { dy };
        self.start(direction, speed, dy)?;
        if grenade {
            self.light_fuse()?;
            self.write(PHASE, 2i16)?;
        } else {
            self.write(REBOUND, -1f32)?;
        }
        Ok(())
    }

    fn grenade_landing(&mut self, phase: i16) -> Result<bool> {
        if phase == 0 {
            self.flags(IGNORE_OWNER, 0)?;
            self.write(64, [5f32, -10.])?;
            if self.rebound(5, 4., if self.pal() { -4.8 } else { -4. })? {
                return Ok(true);
            }
            let mut center = self.read::<[f32; 4]>(HEAD)?;
            center[1] += 8.;
            self.write(SHADOW, center)?;
            self.write(PHASE, 2i16)?;
        } else if matches!(phase, 2 | 3) {
            self.check_support(self.frame.throw_grenade)?;
        } else {
            return Ok(true);
        }
        self.effects |= DRAW | REUSE;
        Ok(false)
    }

    fn rebound(&mut self, limit: i16, speed: f32, initial: f32) -> Result<bool> {
        let old = self.read::<i16>(TIMER)?;
        self.write(TIMER, old.wrapping_add(1))?;
        if old == 0 {
            self.write(REBOUND, initial)?;
        }
        if old.wrapping_add(1) >= limit {
            return Ok(false);
        }
        let bounce = self.read::<f32>(REBOUND)?;
        self.write(SPEED, speed)?;
        self.write(STEP + 4, bounce)?;
        self.write(REBOUND, bounce * 0.6)?;
        self.write(STEP + 12, 0f32)?;
        self.write(PHASE, 1i16)?;
        Ok(true)
    }

    fn shell_landing(&mut self, phase: i16, flash: bool, resumed: bool) -> Result<bool> {
        match phase {
            0 => {
                if !resumed {
                    if self.rebound(4, 2., if self.pal() { -2.4 } else { -2. })? {
                        return Ok(true);
                    }
                    if flash {
                        self.effects |= FLASH;
                        return Ok(false);
                    }
                }
                self.write(PHASE, if flash { 3i16 } else { 2 })?;
                self.write(SPEED, 0f32)?;
                self.effects |= DRAW;
            }
            2 => self.effects |= DRAW,
            3 | 4 => {
                if phase == 3 {
                    if !flash && lifetime::register(self.ram, self.actors, self.item, false)? {
                        self.effects |= UNREGISTER;
                    }
                    self.write(POST, self.frame.empty)?;
                    self.write(TIME, 0i16)?;
                    self.write(PHASE, 4i16)?;
                }
                let old = self.read::<i16>(TIME)?;
                let elapsed = old.wrapping_add(1);
                self.write(TIME, elapsed)?;
                if old > if self.pal() { 66 } else { 80 } {
                    retire(self.ram, self.item)?;
                } else if elapsed.checked_rem(elapsed / 10 + 1) == Some(0) {
                    self.effects |= DRAW;
                }
            }
            _ => return Ok(true),
        }
        Ok(false)
    }

    pub(super) fn bomb(&mut self, op: u32, phase: i16, resumed: bool) -> Result<()> {
        let kind = match op {
            op::ThrowFlash | op::LandFlash => Bomb::Flash,
            op::ThrowGrenade | op::LandGrenade => Bomb::Grenade,
            _ => Bomb::Smoke,
        };
        let launch = matches!(op, op::ThrowSmoke | op::ThrowFlash | op::ThrowGrenade);
        if launch {
            if phase == 0 {
                self.bomb_launch(kind)?;
            } else if kind == Bomb::Grenade && phase == 1 {
                self.write(PHASE, 2i16)?;
            }
        } else if op == op::BounceSmoke {
            if phase == 0 {
                self.flags(IGNORE_OWNER, 0)?;
                aim::turn(self.ram, self.item, self.item + VELOCITY)?;
                self.write(PHASE, 1i16)?;
            }
        } else if kind == Bomb::Grenade {
            if !self.grenade_landing(phase)? {
                return Ok(());
            }
        } else if !self.shell_landing(phase, kind == Bomb::Flash, resumed)? {
            return Ok(());
        }
        self.horizontal(launch)?;
        let shell = kind != Bomb::Grenade;
        let radius = self.read::<f32>(64)?;
        if shell {
            self.write(64, 10f32)?;
        }
        if op == op::BounceSmoke {
            self.resolve()?;
            self.write(64, radius)?;
        } else {
            let hit = self.sweep()?;
            if shell {
                self.write(64, radius)?;
            }
            if hit & motion::FLOOR != 0 {
                self.schedule(match kind {
                    Bomb::Smoke => self.frame.land_smoke,
                    Bomb::Flash => self.frame.land_flash,
                    Bomb::Grenade => self.frame.land_grenade,
                })?;
            } else if hit != 0 {
                if hit & motion::CEILING != 0 {
                    self.write(STEP + 4, 0f32)?;
                }
                self.schedule(if shell {
                    self.frame.bounce_smoke
                } else {
                    self.frame.bounce_item
                })?;
            } else if launch && shell {
                self.write(
                    STEP + 4,
                    self.read::<f32>(STEP + 4)? + if self.pal() { 0.6 } else { 0.5 },
                )?;
            } else {
                self.gravity()?;
            }
        }
        self.effects |= DRAW;
        if !launch || !shell {
            self.effects |= PROJECT;
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn grenade_launch_uses_normal_gravity_and_projects_a_shadow() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let item = 32;
        let scene = 1024;
        ram.write(
            scene,
            bytes_of(&Frame {
                spacing: 100.,
                pal: 1,
                ..Frame::zeroed()
            }),
        )?;
        let mut stage = Stage::default();
        let terrain = Terrain::default();
        for (op, dy, speed, shadow) in [
            (op::ThrowGrenade, -1.5f32, 12. - 0.072, true),
            (op::ThrowSmoke, -1.4, 12., false),
            (op::ThrowFlash, -1.4, 12., false),
        ] {
            ram.write(item + FLAGS, bytes_of(&IN_FLIGHT))?;
            ram.write(item + POSITION, bytes_of(&[0f32, -300., 0., 1.]))?;
            ram.write(item + STEP + 4, bytes_of(&-2f32))?;
            ram.write(item + VELOCITY, bytes_of(&[1f32, 0., 0., 0.]))?;
            ram.write(item + SPEED, bytes_of(&12f32))?;
            ram.write(item + PHASE, bytes_of(&1i16))?;
            let result = update(
                &mut ram,
                &mut Actors::default(),
                &Contacts::default(),
                &mut Random(1),
                (&mut stage, &terrain),
                op,
                [item, scene, 0, 0],
            )?;
            assert_eq!(ram.read::<[f32; 3]>(item + POSITION)?, [12., -302., 0.]);
            assert_eq!(ram.read::<f32>(item + STEP + 4)?, dy);
            assert_eq!(ram.read::<f32>(item + SPEED)?, speed);
            assert_eq!(result & PROJECT != 0, shadow);
        }
        Ok(())
    }
}
