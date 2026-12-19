//! Mines and powder boxes can enter their second damage period on the
//! last growth tick. Grenades wait until the next tick and test below zero.
use super::*;
use crate::model::joint_point;
use tenchu_assets::darkness::areas::Regions;

pub(crate) fn trigger(
    ram: &mut Memory<'_>,
    terrain: &Terrain,
    regions: &Regions,
    [item, activity, explode, empty]: [u32; 4],
) -> Result<Option<u8>> {
    let owner = ram.read::<u32>(item + OWNER)?;
    if owner == 0 || ram.read::<u32>(item + FLAGS)? == RESERVED {
        return Ok(None);
    }
    let pressed = ram.read::<u32>(owner + 832)?;
    if pressed & 128 == 0
        || ram.read::<u32>(owner + 800)? & 0x40880c0 != 0
        || terrain.region_query(
            regions,
            ram,
            op::ActiveArea,
            [item + POSITION, item + LAYER, activity, 0],
        )? == 0
    {
        return Ok(None);
    }
    ram.write(owner + 832, bytes_of(&(pressed & !128)))?;
    flags(ram, item + FLAGS, 0, CONSUMED | RESERVED)?;
    ram.write(item + 136, &[0])?;
    schedule(ram, item, explode)?;
    ram.write(item + POST, bytes_of(&empty))?;
    Ok(Some(ram.read(owner + 915)?))
}

impl Flight<'_, '_> {
    fn next_phase(&mut self) -> Result<()> {
        self.write(PHASE, self.read::<i16>(PHASE)?.wrapping_add(1))
    }

    fn short_delay(&self) -> i16 {
        if self.pal() { 8 } else { 10 }
    }

    pub(super) fn damage_body(&mut self, mask: u32) -> Result<()> {
        self.write(136, [0u8, 2])?;
        self.write(134, self.read::<u16>(134)? | 5)?;
        self.write(148, mask)
    }

    fn grow(&mut self, amount: f32) -> Result<()> {
        self.write(64, self.read::<f32>(64)? + amount)?;
        self.write(68, self.read::<f32>(68)? - 20.)
    }

    fn countdown(&mut self) -> Result<i16> {
        let time = self.read::<i16>(TIME)?;
        self.write(TIME, time.wrapping_sub(1))?;
        Ok(time)
    }

    fn damage_period(&mut self, phase: i16, powder: bool) -> Result<()> {
        if phase == 3 {
            self.grow(if powder { 30. } else { 15. })?;
            self.stagger(0, 2)?;
            if self.countdown()? > 0 {
                return Ok(());
            }
            if powder && self.read::<f32>(64)? < 350. {
                self.write(64, 350f32)?;
            }
            self.next_phase()?;
            self.write(TIME, self.short_delay() * if powder { 2 } else { 1 })?;
        }
        if phase <= 4 {
            self.stagger(0, 2)?;
            if self.countdown()? > 0 {
                return Ok(());
            }
            self.next_phase()?;
        }
        retire(self.ram, self.item)
    }

    pub(super) fn mine(&mut self, phase: i16, started: bool) -> Result<()> {
        if started {
            return self.damage_period(3, false);
        }
        if phase == 0 {
            self.write(136, [2u8, 0])?;
            self.write(64, 10f32)?;
            self.write(76, 45f32)?;
            self.copy_head()?;
            self.register()?;
            self.next_phase()?;
        }
        if matches!(phase, 0 | 1) {
            self.check_support(self.frame.throw_item)?;
            self.stagger(2, 0)?;
            if self.source()? == 0 {
                self.effects |= DRAW;
                return Ok(());
            }
            self.next_phase()?;
        }
        match phase {
            0..=2 => {
                self.damage_body(0xcf0003)?;
                self.write(TIME, self.short_delay())?;
                self.next_phase()?;
                self.effects |= EXPLOSION;
            }
            3..=5 => self.damage_period(phase, false)?,
            _ => self.effects |= DRAW,
        }
        Ok(())
    }

    pub(super) fn powder(&mut self, phase: i16) -> Result<()> {
        const HEIGHT: u32 = 696;
        match phase {
            0 => {
                self.write(HEIGHT, 22f32)?;
                self.copy_head()?;
                let yaw = self.read::<f32>(ROTATION + 4)?;
                let mut p = self.read::<[f32; 3]>(POSITION)?;
                p[0] += yaw.sin() * 14.;
                p[2] += yaw.cos() * 14.;
                p[1] -= 22.;
                self.write(POSITION, p)?;
                self.next_phase()?;
            }
            1 => {
                if self.ram.read::<i32>(self.read::<u32>(OWNER)? + 792)? != 157 {
                    self.effects |= LIGHT_BOX;
                    self.flags(0, HAS_FUSE)?;
                    self.next_phase()?;
                }
            }
            2 => {
                let step = if self.pal() { 0.036 } else { 0.03 };
                let height = self.read::<f32>(HEIGHT)? - step;
                self.write(HEIGHT, height)?;
                self.write(POSITION + 4, self.read::<f32>(POSITION + 4)? + step)?;
                self.effects |= FUSE_SOUND;
                if height < 16. {
                    flags(self.ram, self.item + MODEL + 212, 0, 0x400)?;
                    self.flags(HAS_FUSE, 0)?;
                    self.damage_body(0xcb0003)?;
                    self.write(TIME, self.short_delay())?;
                    self.effects |= FIRE_BURST;
                    self.register()?;
                    self.next_phase()?;
                }
            }
            3..=5 => return self.damage_period(phase, true),
            _ => {}
        }
        self.effects |= DRAW;
        Ok(())
    }

    pub(super) fn explode_grenade(&mut self, phase: i16, started: bool) -> Result<()> {
        if phase == 0 {
            if !started {
                flags(self.ram, self.item + MODEL + 212, 0, 0x400)?;
                self.flags(HAS_FUSE, 0)?;
                self.damage_body(0xcf0003)?;
                self.write(76, 50f32)?;
                self.write(68, -10f32)?;
                self.effects |= EXPLOSION;
                return Ok(());
            }
            self.next_phase()?;
            self.write(TIME, self.short_delay())?;
        }
        match phase {
            0 | 1 => {
                self.grow(15.)?;
                self.write(POSITION + 4, self.read::<f32>(POSITION + 4)? + 10.)?;
                self.stagger(0, 2)?;
                if self.countdown()? < 0 {
                    self.next_phase()?;
                    self.write(TIME, self.short_delay())?;
                }
            }
            2 => {
                self.stagger(0, 2)?;
                if self.countdown()? < 0 {
                    retire(self.ram, self.item)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn pinwheel_position(&mut self, hit: u32) -> Result<()> {
        if hit != 0 {
            let parent = self.read::<u32>(MODEL + 68)?;
            if parent != 0 {
                let joint = u32::from(self.read::<u16>(MODEL + 220)?);
                self.write(POSITION, joint_point(self.ram, parent, joint)?)?;
            } else {
                let mut p = self.read::<[f32; 4]>(HEAD)?;
                let target = self.ram.read::<[f32; 3]>(hit + POSITION)?;
                for i in 0..3 {
                    p[i] += target[i];
                }
                self.write(POSITION, p)?;
                self.write(HEAD, p)?;
            }
        }
        Ok(())
    }

    pub(super) fn explode_pinwheel(&mut self, phase: i16, started: bool) -> Result<()> {
        let hit = self.read::<u32>(HIT_BODY)?;
        if phase == 0 {
            if !started {
                self.damage_body(0xcf0003)?;
                self.write(64, 10f32)?;
                self.write(76, 45f32)?;
                self.write(TIME, self.short_delay())?;
                self.register()?;
                self.pinwheel_position(hit)?;
                self.effects |= PINWHEEL_BLAST;
                return Ok(());
            }
            self.next_phase()?;
        }
        let mut wait = phase == 2;
        if phase == 1 {
            self.write(64, [140f32, -160.])?;
            self.write(POSITION + 4, self.read::<f32>(POSITION + 4)? + 8.)?;
            if self.countdown()? <= 0 {
                self.next_phase()?;
                self.write(TIME, if self.pal() { 10i16 } else { 12 })?;
                wait = true;
            }
        }
        if wait && self.countdown()? <= 0 {
            self.next_phase()?;
            return retire(self.ram, self.item);
        }
        if phase == 3 {
            return retire(self.ram, self.item);
        }
        if hit == 0 {
            let radius = self.read::<f32>(64)?;
            for axis in [0, 8] {
                let offset = self.read::<f32>(SURFACE_NORMAL + axis)? * radius;
                self.write(POSITION + axis, self.read::<f32>(HEAD + axis)? + offset)?;
            }
        }
        self.stagger(0, 2)
    }
}
