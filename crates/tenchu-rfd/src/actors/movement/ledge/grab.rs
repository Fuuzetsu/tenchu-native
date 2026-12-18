//! A usable stage face has priority over the height grid. An obstructed
//! direct hit also suppresses the grid search if there is no alternate.
use super::*;
use crate::{
    actors::target::heading,
    collision::{LedgeContact, LedgeFace},
    math::wrap,
    model,
    terrain::normalize,
};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;

impl Movement<'_, '_> {
    fn blocked(&mut self, point: Vec3, angle: f32) -> Result<bool> {
        let a = self.actor;
        let joint = model::joint_point(self.ram, a + 160, 10)?;
        self.ram.write(a + 32, bytes_of(&joint))?;
        let kind = self.ram.read::<u32>(a + 816)?;
        let radius = self.ram.read::<f32>(kind + 36)? * 0.6;
        let start = point + Vec3::new(angle.sin() * radius, 200., angle.cos() * radius);
        let origin = Vec3::from_slice(&joint);
        let delta = start - origin;
        let spacing = self.check.spacing;
        if spacing <= 0. {
            return Err("Invalid RFD ledge grid spacing".into());
        }
        let step = normalize(delta) * spacing;
        let mut sample = origin;
        let mut cells = (delta.x.abs().max(delta.z.abs()) + radius) / spacing + 1.;
        while cells > 0. {
            if start.y > self.terrain.height(sample, false).0 {
                return Ok(true);
            }
            sample += step;
            cells -= 1.;
        }
        let body = self.ram.read::<f32>(a + 64)?;
        if let Some((_, index)) = self.stage.segment(origin, delta, 0x860000, body) {
            self.ram.write(self.check.index, bytes_of(&index))?;
            return Ok(true);
        }
        self.ram
            .write(a + 32, bytes_of(&start.extend(0.).to_array()))?;
        for hit in self
            .stage
            .wall_contacts(start, Vec3::new(0., -230., 0.), body, 0x840000, false)
        {
            if let Some(index) = hit.index {
                self.ram.write(self.check.index, bytes_of(&index))?;
                return Ok(true);
            }
            let p = hit.point - start;
            if hit.normal.y > 0.7 && p.x * p.x + p.z * p.z < radius * radius {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn wall(&mut self, ledge: &mut Ledge, point: Vec3) -> Result<bool> {
        let a = self.actor;
        let center = Vec3::from_array(self.ram.read(a + CENTER)?);
        let mut reach = Vec3::new(point.x - center.x, 0., point.z - center.z);
        let offset = normalize(reach) * self.ram.read::<f32>(a + 64)?;
        let mut origin = Vec3::from_array(self.ram.read(a + 32)?);
        origin.x -= offset.x;
        origin.y = point.y + 25.;
        origin.z -= offset.z;
        self.ram.write(a + 32, bytes_of(&origin.to_array()))?;
        reach += offset;
        let Some((mut wall, normal)) = self.stage.ledge_wall(origin, reach) else {
            return Ok(false);
        };
        let angle = heading(-normal.x, -normal.z);
        if wrap(self.ram.read::<f32>(a + 1188)? - angle).abs() > FRAC_PI_2 {
            return Ok(false);
        }
        wall[1] = point.y;
        if self.blocked(Vec3::from_slice(&wall), angle)? {
            return Ok(false);
        }
        ledge.position = wall;
        ledge.heading = angle;
        ledge.axial = 0;
        ledge.small = 0;
        Ok(true)
    }

    fn triangle(&mut self, ledge: &mut Ledge, face: &LedgeFace) -> Result<bool> {
        let a = self.actor;
        let center = Vec3::from_array(self.ram.read(a + CENTER)?);
        let Some(edge) = face::edge(face, center, self.ram.read(a + 292)?) else {
            return Ok(false);
        };
        if wrap(self.ram.read::<f32>(a + 1188)? - edge.angle).abs() > FRAC_PI_2 {
            return Ok(false);
        }
        let saved = self.ram.read::<[f32; 4]>(a + 32)?;
        if self.blocked(edge.point, edge.angle)? {
            self.ram.write(a + 32, bytes_of(&saved))?;
            return Ok(false);
        }
        ledge.position = edge.point.extend(0.).to_array();
        ledge.heading = edge.angle;
        ledge.axial = i16::from(edge.axial);
        if edge.small {
            ledge.small = 1;
        }
        Ok(true)
    }

    fn terrain_grab(&mut self, ledge: &mut Ledge, delta: Vec3) -> Result<bool> {
        if self.number == 2 {
            return Ok(false);
        }
        let a = self.actor;
        let mut position = Vec3::from_array(self.ram.read(a + 32)?);
        let y = position.y;
        position.y += delta.y;
        // These are signed components. The second axis starts wherever
        // the first search stopped, even on a miss.
        let order = if delta.x >= delta.z { [0, 2] } else { [2, 0] };
        for axis in order {
            if let Some(lip) =
                self.terrain
                    .lip(&mut position, y, axis, delta[axis], self.check.spacing)
            {
                self.surface(lip.material)?;
                if self.blocked(lip.edge, lip.heading)? {
                    return Ok(false);
                }
                self.ram
                    .write(a + 32 + axis as u32 * 4, bytes_of(&position[axis]))?;
                self.ram.write(a + 36, bytes_of(&lip.edge.y))?;
                ledge.position[..3].copy_from_slice(&lip.edge.to_array());
                ledge.heading = lip.heading;
                ledge.axial = 1;
                ledge.terrain = 1;
                ledge.small = 0;
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::actors::movement) fn try_grab(&mut self, delta: Vec3) -> Result<bool> {
        let a = self.actor;
        let mut ledge = self.ram.read::<Ledge>(a + LEDGE)?;
        let found = match self
            .stage
            .ledge_contact(self.ram, a, self.check.index, delta)?
        {
            LedgeContact::Blocked => return Ok(false),
            LedgeContact::Clear => false,
            LedgeContact::Face(face) => {
                self.ram.write(a + 912, &[(face.flags >> 8) as u8 & 7])?;
                if face.flags & 2 != 0 {
                    self.wall(&mut ledge, face.point)?
                } else {
                    self.triangle(&mut ledge, &face)?
                }
            }
        };
        if found {
            ledge.terrain = 0;
        } else if !self.terrain_grab(&mut ledge, delta)? {
            return Ok(false);
        }
        self.reset_action(26)?;
        flags(self.ram, a + FLAGS, 0x40000, 0)?;
        flags(self.ram, a + STATE, 0, 4)?;
        // A successful wall check loses its wall flag here too.
        ledge.wall = 0;
        ledge.corner = 0;
        ledge.at_end = 0;
        ledge.blocked = 0;
        ledge.target_heading = ledge.heading;
        ledge.position[1] += height_offset(self.ram, a)?;
        self.ram.write(a + LEDGE, bytes_of(&ledge))?;
        Ok(true)
    }
}
