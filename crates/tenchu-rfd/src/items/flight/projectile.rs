//! Thrown blades, needles and magazines sweep at the model origin.
//! On floor contact the model rises by ten units after the body is copied.
use super::*;
use crate::effects::flare::angles;

const FLASHED: u32 = 0x80000;
pub(super) const TRAIL_INDEX: u32 = 716;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shot {
    Shuriken,
    Needle,
    Magazine,
    Dart,
}

impl Flight<'_, '_> {
    pub(super) fn shot_rotation(&mut self) -> Result<()> {
        let a = angles(Vec3::from_array(self.read(STEP)?));
        self.write(ROTATION, [a.x, a.y, 0., 0.])
    }

    pub(super) fn move_shot(&mut self, kind: Shot, step: Vec3) -> Result<()> {
        let hit = self.move_by(step, 0.)?;
        let [land, bounce] = self.frame.shots[kind as usize];
        if hit & motion::FLOOR != 0 {
            self.schedule(land)?;
            self.write(HEAD + 4, self.read::<f32>(HEAD + 4)? - 10.)?;
        } else if hit != 0 {
            if hit & motion::CEILING != 0 {
                self.write(STEP + 4, 0f32)?;
            }
            self.schedule(bounce)?;
        }
        Ok(())
    }

    pub(super) fn magazine_contact(&mut self) -> Result<bool> {
        if self.source()? == 0 {
            return Ok(false);
        }
        self.schedule(self.frame.shots[Shot::Magazine as usize][1])?;
        let normal = Vec3::from_array(self.read(SURFACE_NORMAL)?);
        self.write(SURFACE_NORMAL, (-normal).to_array())?;
        Ok(true)
    }

    pub(super) fn flash(&mut self) -> Result<bool> {
        if self.read::<u32>(FLAGS)? & FLASHED != 0 {
            return Ok(false);
        }
        self.flags(0, FLASHED)?;
        self.effects |= SHOT_FLASH | SHOT_NOISE;
        Ok(true)
    }

    fn deflect_shot(&mut self, kind: Shot, phase: i16) -> Result<()> {
        if phase == 0 {
            if kind != Shot::Magazine && self.flash()? {
                return Ok(());
            }
            let [x, _, z, w] = self.read::<[f32; 4]>(SURFACE_NORMAL)?;
            let scale = if self.pal() { 2.4 } else { 2. };
            let y = if self.pal() && kind != Shot::Shuriken {
                14.4
            } else {
                12.
            };
            self.write(STEP, [x * scale, y, z * scale, w])?;
            if kind == Shot::Shuriken {
                self.shot_rotation()?;
            }
            if kind != Shot::Magazine {
                self.flags(IGNORE_OWNER, 0)?;
            }
            self.write(PHASE, 1i16)?;
        }
        self.move_shot(kind, Vec3::from_array(self.read(STEP)?))?;
        // Needles follow the post-collision vector, including ceiling hits.
        if kind == Shot::Needle {
            self.shot_rotation()?;
            self.effects |= DRAW_NEEDLE;
        } else {
            self.effects |= DRAW_SPIN;
        }
        self.effects |= PROJECT;
        Ok(())
    }

    fn land_shot(&mut self, kind: Shot, phase: i16) -> Result<()> {
        if phase == 0 {
            let mut center = self.read::<[f32; 4]>(HEAD)?;
            center[1] += 8.;
            self.write(SHADOW, center)?;
            self.write(64, [5f32, -10.])?;
            let index = self.read::<i16>(TRAIL_INDEX)?;
            manager::untrack(self.ram, self.frame.manager, self.item, index)?;
            self.write(4, self.frame.draw_item)?;
            if kind == Shot::Magazine {
                if lifetime::register(self.ram, self.actors, self.item, false)? {
                    self.effects |= UNREGISTER;
                }
                self.notice()?;
                self.activate(false)?;
                self.write(ROTATION, [0f32; 4])?;
            } else {
                self.write(ROTATION, 0f32)?;
                if kind == Shot::Shuriken {
                    self.write(ROTATION + 8, 0f32)?;
                }
                self.activate(true)?;
            }
            self.write(PHASE, 1i16)?;
        }
        self.check_support(self.frame.throw_item)?;
        if kind == Shot::Magazine {
            self.stagger(2, 0)?;
        } else {
            self.effects |= REUSE | STAGGER;
        }
        self.effects |= DRAW;
        Ok(())
    }

    pub(super) fn impact(&mut self, op: u32, step: u32, played: bool) -> Result<()> {
        use Shot::*;
        let phase = self.read::<i16>(PHASE)?;
        match op {
            op::FlashProjectile => {
                self.flash()?;
            }
            op::HitDart if phase == 0 => {
                if !played {
                    self.effects |= SHOT_FLASH;
                    return Ok(());
                }
                self.write(PHASE, 1i16)?;
                retire(self.ram, self.item)?;
            }
            op::HitDart => {}
            op::MagazineContact => {
                if self.magazine_contact()? {
                    self.effects |= MAGAZINE_CONTACT;
                }
            }
            op::MoveShuriken | op::MoveNeedle | op::MoveMagazine => {
                let kind = match op {
                    op::MoveShuriken => Shuriken,
                    op::MoveNeedle => Needle,
                    _ => Magazine,
                };
                self.move_shot(kind, Vec3::from_array(self.ram.read(step)?))?;
            }
            op::DeflectShuriken => self.deflect_shot(Shuriken, phase)?,
            op::DeflectNeedle => self.deflect_shot(Needle, phase)?,
            op::BounceMagazine => self.deflect_shot(Magazine, phase)?,
            op::LandShuriken => self.land_shot(Shuriken, phase)?,
            op::LandNeedle => self.land_shot(Needle, phase)?,
            op::LandMagazine => self.land_shot(Magazine, phase)?,
            _ => unreachable!(),
        }
        Ok(())
    }
}
