//! Reach before a grab and clearance checks while hanging. A ledge end
//! first needs a terrain sample on the far side of the lip.
use super::*;
use crate::{math, terrain::normalize};

const HEADING: u32 = 292;

impl Movement<'_, '_> {
    pub(in crate::actors::movement) fn can_climb(&mut self) -> Result<bool> {
        let a = self.actor;
        if !crate::arena::is_player(self.ram.read::<u8>(a + 915)?) {
            return Ok(true);
        }
        let mut point = Vec3::from_array(self.ram.read(a + POSITION)?);
        point.y = model::joint(self.ram, a + 160, 11)?.y;
        let height = self.ram.read::<f32>(a + 420)? - self.ram.read::<f32>(a + 436)?;
        if self
            .stage
            .surface_line(point, Vec3::new(0., height, 0.), 0x840000, true)
            .is_some()
        {
            return Ok(false);
        }
        let kind = self.ram.read::<u32>(a + 816)?;
        let mut distance = self.ram.read::<f32>(kind + 36)? + self.ram.read::<f32>(a + 64)?;
        let heading = self.ram.read::<f32>(a + HEADING)?;
        let delta = Vec3::new(-heading.sin() * distance, 0., -heading.cos() * distance);
        point.y = self.ram.read::<f32>(a + MODEL + 4)? - 60.;
        if self
            .stage
            .surface_line(point, delta, 0x840000, true)
            .is_some()
        {
            return Ok(false);
        }
        let spacing = self.check.spacing;
        if spacing <= 0. {
            return Err("Invalid RFD ledge grid spacing".into());
        }
        let step = normalize(delta) * spacing;
        while distance >= 0. {
            point += step;
            if point.y > self.terrain.height(point, false).0 {
                return Ok(false);
            }
            distance -= spacing;
        }
        Ok(true)
    }

    pub(in crate::actors::movement) fn grapple(&mut self, height: f32) -> Result<bool> {
        let a = self.actor;
        let saved = self.ram.read::<[f32; 4]>(a + POSITION)?;
        let mut joint = model::joint_point(self.ram, a + 160, 4)?;
        joint[1] = if joint[1] > height {
            height - 60.
        } else {
            joint[1] - 60.
        };
        let angle = self.ram.read::<f32>(a + HEADING)?;
        let (sin, cos) = (angle.sin(), angle.cos());
        joint[0] += sin * 40.;
        joint[2] += cos * 40.;
        self.ram.write(a + POSITION, bytes_of(&joint))?;
        if self.try_grab(Vec3::new(-sin * 120., 90., -cos * 120.))? {
            return Ok(true);
        }
        self.ram.write(a + POSITION, bytes_of(&saved))?;
        Ok(false)
    }

    pub(super) fn grab(&mut self) -> Result<()> {
        let a = self.actor;
        let category = self.ram.read::<i16>(a + 132)?;
        let flags = self.ram.read::<u32>(a + FLAGS)?;
        if self.ram.read::<u16>(a + 376)? == 43
            || category == 3400
            || self.ram.read::<f32>(a + 72)? < 1.
            || (5100..9000).contains(&category)
            || self.ram.read::<u32>(a + STATE)? & 0x1024 != 0
            || flags & 0x20080 != 0
        {
            return Ok(());
        }
        let mut heading = self.ram.read::<f32>(a + HEADING)?;
        if flags & 0x400000 != 0 {
            heading = math::wrap(heading + std::f32::consts::PI);
        }
        let (x, z) = (-heading.sin(), -heading.cos());
        let mut p = self.ram.read::<[f32; 4]>(a + CENTER)?;
        p[0] += x * 10.;
        p[2] += z * 10.;
        p[1] = p[1] - self.ram.read::<f32>(a + 68)?.abs() - 30.;
        p[3] = self.ram.read(a + POSITION + 12)?;
        if flags & 64 != 0 {
            fall::offset_point(self.ram, a, &mut p)?;
        }
        self.ram.write(a + POSITION, bytes_of(&p))?;
        self.try_grab(Vec3::new(x * 100., 50., z * 100.))?;
        Ok(())
    }

    fn supported(&mut self, model: &mut [f32; 4]) -> Result<bool> {
        let a = self.actor;
        let offset = ledge::height_offset(self.ram, a)?;
        let angle = self.ram.read::<f32>(a + HEADING)?;
        let (sin, cos) = (angle.sin(), angle.cos());
        let mut height = 0.;
        if self.ram.read::<u8>(a + 1802)? != 0 {
            if self.number == 2 {
                return Ok(false);
            }
            let mut p = *model;
            p[1] -= offset;
            p[0] += -sin * 25.;
            p[2] += -cos * 25.;
            p[1] -= 20.;
            self.ram.write(a + POSITION, bytes_of(&p))?;
            let mut delta = Vec3::new(-sin * 7., 40., -cos * 7.);
            delta.x += -sin * self.check.spacing;
            delta.z += -cos * self.check.spacing;
            let at = delta + Vec3::from_slice(&p);
            height = self.terrain.height(at, false).0;
            if !(height > p[1] && at.y > height) {
                return Ok(false);
            }
            model[1] = height + offset;
            self.ram.write(a + MODEL + 4, bytes_of(&model[1]))?;
        }
        let mut below = Vec3::new(model[0] + sin * 30., height + offset, model[2] + cos * 30.);
        self.ram.write(a + POSITION, bytes_of(&below.to_array()))?;
        let floor = self.terrain.height(below, false).0;
        if model[1] + 200. > floor {
            return Ok(false);
        }
        below.y = model[1] + 140.;
        self.ram.write(a + POSITION + 4, bytes_of(&below.y))?;
        let delta = Vec3::new(0.1, 60.000004, 0.1);
        if let Some(hit) = self.stage.surface_line(below, delta, 0x20000, true)
            && model[1] + 200. > hit.point.y
        {
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn grip(&mut self) -> Result<()> {
        let a = self.actor;
        let mut model = self.ram.read(a + MODEL)?;
        let keep = self.supported(&mut model)?;
        self.ram
            .write(a + CENTER + 4, bytes_of(&(model[1] + 200.)))?;
        if !keep {
            flags(self.ram, a + FLAGS, 0x80000, 0)?;
            actions::set(self.ram, a, 27)?;
        }
        Ok(())
    }
}
