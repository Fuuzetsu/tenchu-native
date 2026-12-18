//! Positive Y points down. Ceiling recoil shifts all three origins before
//! the second check corrects the current model and stage position only.
use super::*;
use crate::model::{motion, submit};

const CEILING_Y: u32 = 1396;

impl Movement<'_, '_> {
    fn hover(&mut self) -> Result<()> {
        let a = self.actor;
        let [x, y, z] = self.ram.read::<[f32; 3]>(a + CENTER)?;
        let mut p = self.ram.read::<[f32; 4]>(a + POSITION)?;
        p[0] = x;
        p[2] = z;
        self.ram.write(a + POSITION, bytes_of(&p))?;
        let distance = self.ram.read::<f32>(a + 1352)? + 150.;
        // A normal-only contact leaves the local face uninitialized. Only
        // a direct hit supplies a platform height.
        let hit = self
            .stage
            .ground_contact(self.ram, a, self.check.index, distance, 0)?;
        let (floor, adjust) = if let Some(hit) = hit {
            (hit.point.y, p[1] + 10. >= hit.point.y)
        } else {
            let height = self.ram.read::<f32>(a + 68)?.abs();
            let movement = self.ram.read::<f32>(a + MOTION + 4)?;
            p[1] = self.ram.read(a + PREVIOUS + 4)?;
            if movement >= 0. {
                p[1] -= height;
                p[1] += height + movement + 10.;
            } else {
                p[1] += -height + movement - 10.;
            }
            self.ram.write(a + POSITION, bytes_of(&p))?;
            let floor = self.terrain.height(Vec3::from_slice(&p), false).0;
            (floor, p[1] >= floor)
        };
        if adjust {
            let model_y = self.ram.read::<f32>(a + MODEL + 4)? - (y - floor + 10.);
            self.ram.write(a + MODEL + 4, bytes_of(&model_y))?;
        }
        self.ram.write(a + 1312, bytes_of(&floor))
    }

    pub(in crate::actors::movement) fn reset_action(&mut self, action: u32) -> Result<()> {
        actions::set(self.ram, self.actor, action)?;
        for callback in [776, 784] {
            self.ram
                .write(self.actor + callback, bytes_of(&self.check.idle))?;
        }
        Ok(())
    }

    fn cling(&mut self) -> Result<bool> {
        let a = self.actor;
        let player = u32::from(self.ram.read::<u8>(a + 915)?);
        if self.ram.read::<u16>(self.check.skills + 2 * player)? & 0x100 == 0
            || self.ram.read::<u32>(a + 824)? & 0x4000 == 0
            || self.check.alert == 8
        {
            return Ok(false);
        }
        let mut p = self.ram.read::<[f32; 4]>(a + CENTER)?;
        p[1] = self.ram.read::<f32>(a + CEILING_Y)? + 30.;
        self.ram.write(a + POSITION, bytes_of(&p))?;
        let Some(hit) = self.stage.surface_line(
            Vec3::from_slice(&p),
            Vec3::new(0., -60., 0.),
            0x840000,
            true,
        ) else {
            return Ok(false);
        };
        if hit.flags & 0x180000 != 0x80000 {
            return Ok(false);
        }
        self.reset_action(22)?;
        self.ram.write(a + LANDING + 4, bytes_of(&hit.point.y))?;
        Ok(true)
    }

    fn shift_y(&mut self, offset: u32, correction: f32) -> Result<()> {
        let address = self.actor + offset + 4;
        let value = self.ram.read::<f32>(address)? + correction;
        self.ram.write(address, bytes_of(&value))
    }

    fn drop_from_ceiling(&mut self) -> Result<()> {
        let a = self.actor;
        self.reset_action(28)?;
        flags(self.ram, a + FLAGS, 0x100000, 0)?;
        flags(self.ram, a + 1228, 0, 8)?;
        self.ram.write(a + 288, &[0; 4])?;
        motion::play_action(self.ram, self.rig, self.check.bank, a, 63, 8)?;
        submit::update_bounds(self.ram, a + 160, self.check.bounds)?;
        let correction = self.ram.read::<f32>(a + 420)? - self.ram.read::<f32>(a + CEILING_Y)?;
        for offset in [CENTER, MODEL, PREVIOUS] {
            self.shift_y(offset, correction)?;
        }
        if self.ram.read::<u32>(a + STATE)? & 32 != 0 {
            self.ram.write(a + 768, bytes_of(&12u32))?;
        }
        let p = self.ram.read::<[f32; 4]>(a + CENTER)?;
        self.ram.write(a + POSITION, bytes_of(&p))?;
        let floor = self
            .terrain
            .actor_contact(Vec3::from_slice(&p), self.check.spacing)
            .0;
        if p[1] >= floor {
            self.shift_y(MODEL, floor - p[1])?;
            self.shift_y(CENTER, floor - p[1])?;
        }
        Ok(())
    }

    pub(in crate::actors::movement) fn vertical(&mut self) -> Result<()> {
        let a = self.actor;
        let state = self.ram.read::<u32>(a + STATE)?;
        if state & 0x08000000 != 0 {
            return Ok(());
        }
        if state & 0x200 == 0 {
            let kind = self.ram.read::<u32>(a + 816)?;
            if self.ram.read::<u16>(kind + 2)? == 3400 {
                self.hover()?;
            } else {
                self.follow()?;
            }
            return Ok(());
        }
        let mask = self.ram.read::<u32>(a + FLAGS)?;
        if state & 4 != 0 {
            if self.ram.read::<i32>(a + 792)? == 60 {
                self.climb()?;
            } else if mask & 0x80000 != 0 {
                self.grip()?;
            }
            return Ok(());
        }
        if mask & 0x40000 != 0 {
            if self.land()? {
                return Ok(());
            }
        } else if mask & 0x100000 != 0 && self.ram.read::<u16>(a + 1408)? & 1 != 0 {
            flags(self.ram, a + FLAGS, 0, 0x80)?;
            if self.ram.read::<i32>(a + 808)? == 62 {
                if self.cling()? {
                    return Ok(());
                }
                flags(self.ram, a + FLAGS, 0x80, 0)?;
                if self.grapple(self.ram.read(a + CENTER + 4)?)? {
                    return Ok(());
                }
                flags(self.ram, a + FLAGS, 0, 0x80)?;
            }
            self.drop_from_ceiling()?;
            return Ok(());
        }
        self.grab()
    }
}
