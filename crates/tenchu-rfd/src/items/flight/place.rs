//! Probe twenty units past the resting point for clearance. On failure
//! most placements refund the item after a short delay.
use super::*;
use crate::items::{attachment::drop_item, pickup};

fn damage(dx: f32, dz: f32, radius: f32) -> f32 {
    let radius = radius + 10.;
    let distance = dx * dx + dz * dz - radius * radius;
    if distance < 2500. {
        50.
    } else if distance < 10000. {
        30.
    } else {
        20.
    }
}

pub(crate) fn blast(ram: &Memory<'_>, [position, radius, source, _]: [u32; 4]) -> Result<u32> {
    let [x, _, z] = ram.read::<[f32; 3]>(position)?;
    let [sx, _, sz] = ram.read::<[f32; 3]>(source + POSITION)?;
    Ok(damage(x - sx, z - sz, f32::from_bits(radius)).to_bits())
}

impl Flight<'_, '_> {
    fn blocked(&mut self, owner: u32, step: Vec3) -> Result<bool> {
        let mut p = self.ram.read::<[f32; 4]>(owner + POSITION)?;
        p[1] -= 100.;
        self.write(POSITION, p)?;
        let origin = Vec3::from_slice(&p);
        let radius = self.read(64)?;
        if let Some((_, index)) = self.motion.stage.segment(origin, step, 0x40000, radius) {
            self.ram.write(self.motion.index, bytes_of(&index))?;
            return Ok(true);
        }
        let (height, slope, _) = self
            .motion
            .terrain
            .contact_at(origin + step, self.motion.spacing);
        Ok(origin.y > height || slope.is_some())
    }

    fn floor(&mut self, mut p: Vec3) -> Result<bool> {
        let radius = self.read(64)?;
        let mut available = false;
        if let Some((height, flags)) = self.motion.stage.placement_floor(p, radius) {
            if flags & 0x20000 != 0 {
                if flags & 0x400000 != 0 {
                    self.flags(0, motion::SPECIAL_FLOOR)?;
                }
                available = true;
            }
            p.y = height;
        } else {
            p.y += 1000.;
        }
        let (height, slope, _) = self.motion.terrain.contact_at(p, self.motion.spacing);
        if slope.is_none() && p.y > height {
            p.y = height;
            available = true;
        }
        self.write(POSITION, p.extend(0.).to_array())?;
        if available {
            self.write(HEAD + 4, p.y)?;
        }
        Ok(available)
    }

    fn try_place(&mut self) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        let yaw = wrap(self.ram.read(owner + 52)?);
        let offset = self.ram.read::<f32>(owner + 64)? + 20.;
        let (x, z) = (-yaw.sin(), -yaw.cos());
        let mut p = Vec3::new((offset + 20.) * x, 0., (offset + 20.) * z);
        self.write(HEAD, p.extend(0.).to_array())?;
        let mut phase = 1i16;
        if !self.blocked(owner, p)? {
            let [ox, oy, oz] = self.ram.read::<[f32; 3]>(owner + POSITION)?;
            p.x += ox - x * 20.;
            p.y = oy - 100.;
            p.z += oz - z * 20.;
            self.write(HEAD, p.to_array())?;
            if self.floor(p)? {
                phase = 2;
            }
        }
        self.write(TIME, 0i16)?;
        self.write(PHASE, phase)
    }

    pub(super) fn place(&mut self, op: u32, phase: i16, played: bool) -> Result<()> {
        let rice = op == op::PlaceRice;
        let powder = op == op::PlacePowder;
        match phase {
            0 => {
                let culled = self.read::<u32>(FLAGS)? & CULLED != 0;
                let released = culled && moved_on(self.ram, self.item)?;
                if released {
                    self.flags(CULLED, 0)?;
                }
                if !powder && released {
                    drop_item(self.ram, self.rng, self.item, self.frame.drop_item)?;
                } else if !powder || !culled || released {
                    return self.try_place();
                }
            }
            1 => {
                let timer = self.read::<i16>(TIME)?;
                self.write(TIME, timer.wrapping_add(1))?;
                // The fractional trap threshold never equals the integer timer.
                let delay = if !self.pal() {
                    12.
                } else if op == op::PlaceTrap {
                    14.4
                } else {
                    10.
                };
                if f32::from(timer) == delay {
                    let owner = self.read::<u32>(OWNER)?;
                    pickup::collect(
                        self.ram,
                        owner,
                        self.item,
                        self.frame.extras,
                        self.frame.stats,
                    )?;
                    retire(self.ram, self.item)?;
                }
                return Ok(());
            }
            2 => {
                if !rice && !played {
                    self.effects |= BEFORE_PLACEMENT;
                    return Ok(());
                }
                self.contact(true)?;
                if rice {
                    self.effects |= AFTER_PLACEMENT;
                }
                if powder {
                    let owner = self.read::<u32>(OWNER)?;
                    self.write(ROTATION + 4, self.ram.read::<f32>(owner + 52)?)?;
                }
            }
            _ => {}
        }
        if !rice {
            self.effects |= DRAW;
        }
        Ok(())
    }

    pub(super) fn land_rice(&mut self, phase: i16) -> Result<()> {
        if phase == 0 {
            self.write(HEAD + 12, 1f32)?;
            self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)?;
            self.activate(true)?;
            self.write(PHASE, 1i16)?;
        }
        self.check_support(self.frame.throw_item)?;
        self.effects |= DRAW | STAGGER;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blast_bands_subtract_the_squared_inflated_radius_and_exclude_the_edge() {
        assert_eq!(damage(50., 24.99, 15.), 50.);
        assert_eq!(damage(50., 25., 15.), 30.);
        assert_eq!(damage(20., 100., 10.), 20.);
    }
}
