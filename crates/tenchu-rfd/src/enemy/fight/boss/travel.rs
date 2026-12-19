use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

fn heading(from: [f32; 3], to: [f32; 3]) -> f32 {
    wrap((to[0] - from[0]).atan2(to[2] - from[2]))
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let x = a[0] - b[0];
    let z = a[2] - b[2];
    (x * x + z * z).sqrt()
}

impl<S: ReadAt> Boss<'_, '_, S> {
    pub(super) fn search(&mut self) -> Result<()> {
        self.ram.write(self.actor + 1224, bytes_of(&2u16))?;
        self.timer = 0;
        self.voice(2)
    }

    fn points(&self) -> [[f32; 3]; 2] {
        if self.kind == Bs18 {
            [[16504., -490., -3564.], [15690., -490., -3606.]]
        } else {
            [[15523., -490., -3107.], [15074., -490., -2312.]]
        }
    }

    fn point(&self) -> Result<[f32; 3]> {
        self.points()
            .get(self.variant as usize)
            .copied()
            .ok_or_else(|| "Invalid RFD boss retreat point".into())
    }

    // In stage three both fighters can interrupt pursuit and approach the
    // more distant of two fixed spots, facing toward or away from it.
    pub(super) fn stage_three(&mut self) -> Result<Option<bool>> {
        if self.ram.read::<i32>(self.ranges.context + 56)? == 3 {
            let yaw = self.ram.read::<f32>(self.actor + 292)?;
            let pos = self.ram.read::<[f32; 3]>(self.actor + 32)?;
            if self.phase == 2 {
                let point = self.point()?;
                let face = if self.ram.read::<i16>(self.actor + OPTION)? != 0 {
                    heading(point, pos)
                } else {
                    heading(pos, point)
                };
                let mut delta = face - yaw;
                if delta > PI {
                    delta -= 2. * PI;
                } else if delta < -PI {
                    delta += 2. * PI;
                }
                self.ram
                    .write(self.actor + 292, bytes_of(&(yaw + delta * 0.05)))?;
                return Ok(Some(false));
            }
            if self.ranges.defender & 0x800000 != 0 {
                self.phase = 2;
                self.timer = if self.kind == Bs18 { 70 } else { 50 };
                let target = self.ram.read(self.target + 32)?;
                let [a, b] = self.points();
                self.variant = if distance(a, target) >= distance(b, target) {
                    0
                } else {
                    1
                };
                let advance = (heading(self.point()?, pos) - wrap(yaw)).abs() < FRAC_PI_2;
                self.ram
                    .write(self.actor + OPTION, bytes_of(&i16::from(advance)))?;
                return Ok(Some(true));
            }
        }
        if self.combat & VISIBLE != 0 {
            self.turn()?;
            Ok(Some(false))
        } else {
            self.phase = 0;
            self.search()?;
            Ok(None)
        }
    }

    pub(super) fn advance_to_point(&mut self) -> Result<()> {
        let range = distance(self.point()?, self.ram.read(self.actor + 32)?);
        if range <= 100. || {
            self.timer = self.timer.wrapping_sub(1);
            self.timer < 0
        } {
            self.phase = 20;
            self.timer = if self.kind == Bs18 {
                self.input = 0;
                40
            } else {
                60
            };
        } else if self.ram.read::<i16>(self.actor + OPTION)? != 0 {
            self.buttons = UP;
        } else if self.kind == Bs18 {
            self.queued = 0x20000;
        } else {
            self.buttons = DOWN;
        }
        Ok(())
    }

    pub(super) fn chase(&mut self) -> Result<()> {
        let short = self.kind == Bs13;
        if self.combat & VISIBLE != 0 && self.distance < self.ranges.pursue {
            if !short {
                self.ram.write(self.actor + BLOCKED, bytes_of(&0i16))?;
            }
            self.phase = 10;
            return Ok(());
        }
        let height =
            self.ram.read::<f32>(self.target + 36)? - self.ram.read::<f32>(self.actor + 36)?;
        let can_jump = self.ranges.defender & 0x200 == 0;
        if short {
            if height > -350. || !can_jump {
                self.buttons = UP;
            } else {
                self.voice(5)?;
            }
        } else {
            self.turn()?;
            self.buttons = UP;
        }
        let blocked = self.actor + BLOCKED;
        let mut frames = 0i16;
        if self.flags & 0x8000 != 0 {
            let old = self.ram.read::<i16>(blocked)?;
            if old <= if short { 30 } else { 15 } {
                frames = old.wrapping_add(1);
            } else if short && self.combat & 0x1000 != 0 {
                self.sidestep();
                self.buttons = self.input;
            } else {
                let jump = match self.kind {
                    Bs13 => height <= -80.,
                    Bs18 => height <= -90.,
                    _ => height < -290.,
                };
                if can_jump && jump {
                    flags(self.ram, self.actor + COMBAT, 0, VISIBLE)?;
                    self.buttons |= u32::from(Pad::A);
                } else if !short {
                    flags(self.ram, self.actor + COMBAT, 0, VISIBLE)?;
                    self.queued = if self.game.rng.next() & 1 != 0 {
                        0x80000
                    } else {
                        0x40000
                    };
                }
            }
        }
        self.ram.write(blocked, bytes_of(&frames))
    }
}
