//! Ground support, climb reach and airborne landings. Platform faces
//! and terrain have different priority rules on each path.
use super::*;
use crate::{
    actors::{actions, shape},
    collision::{FloorHit, surface_view},
    host::op,
    model,
};
use glam::Vec3;
use tenchu_assets::darkness::collision::StageData;

mod grip;
mod vertical;
const POSITION: u32 = 32;
const LANDING: u32 = 680;
const CONTACT: u32 = 1424;
const FACE_FLAG: u32 = 0x20000000;
const LANDED: u32 = 0x20000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Check {
    index: u32,
    spacing: f32,
    pal: u32,
    idle: u32,
    skills: u32,
    alert: u32,
    bank: [u32; 2],
    bounds: u32,
}

struct Ground<'a, 'm> {
    ram: &'a mut Memory<'m>,
    stage: &'a mut Stage,
    terrain: &'a mut Terrain,
    data: &'a StageData,
    rig: &'a model::Rig,
    number: u32,
    actor: u32,
    check: Check,
}

impl Ground<'_, '_> {
    fn remember_face(&mut self, face: u32) -> Result<()> {
        let bit = if face & 0x400000 != 0 { FACE_FLAG } else { 0 };
        flags(self.ram, self.actor + FLAGS, FACE_FLAG, bit)
    }

    fn support(&mut self, position: [f32; 4], distance: f32) -> Result<Option<FloorHit>> {
        let a = self.actor;
        self.ram.write(a + POSITION, bytes_of(&position))?;
        let Some(hit) =
            self.stage
                .ground_contact(self.ram, a, self.check.index, distance, a + CONTACT)?
        else {
            return Ok(None);
        };
        self.remember_face(hit.flags)?;
        let mut combat = 0;
        if hit.flags & 0x80 != 0 {
            combat |= 0x100000;
        }
        if hit.flags & 32 != 0 {
            combat |= 0x1000;
        }
        flags(self.ram, a + 1228, 0, combat)?;
        if hit.flags & 0x20000 == 0 {
            return Ok(None);
        }
        self.ram.write(a + 912, &[(hit.flags >> 8) as u8 & 7])?;
        Ok(Some(hit))
    }

    fn terrain_contact(&mut self, p: [f32; 4]) -> Result<(f32, Option<Vec3>, u8)> {
        self.ram.write(self.actor + POSITION, bytes_of(&p))?;
        Ok(self
            .terrain
            .actor_contact(Vec3::from_slice(&p), self.check.spacing))
    }

    fn surface(&mut self, material: u8) -> Result<()> {
        let surface = material & 7;
        let view = surface_view(self.data.material(surface));
        self.ram.write(self.actor + 912, &[surface])?;
        self.ram.write(self.actor + 910, bytes_of(&view))
    }

    fn slope(&mut self, normal: Vec3) -> Result<()> {
        let amount = if self.check.pal != 0 { 9.6 } else { 8. };
        let mut carry = self.ram.read::<[f32; 2]>(self.actor + CARRY)?;
        carry[0] += normal.x * amount;
        carry[1] += normal.z * amount;
        self.ram.write(self.actor + CARRY, bytes_of(&carry))?;
        flags(self.ram, self.actor + FLAGS, 0, RETAIN)
    }

    fn follow(&mut self) -> Result<()> {
        let a = self.actor;
        let on_wall = self.ram.read::<u32>(a + STATE)? & 8 != 0;
        let base = shape::base(self.ram, a)?;
        let mut p = self.ram.read::<[f32; 4]>(a + CENTER)?;
        p[1] = base - 90.;
        if on_wall {
            let joint = model::joint_point(self.ram, a + 160, 1)?;
            p[0] = (joint[0] + p[0]) * 0.5;
            p[2] = (joint[2] + p[2]) * 0.5;
        } else {
            p[3] = self.ram.read(a + POSITION + 12)?;
            if self.ram.read::<u32>(a + FLAGS)? & 64 != 0 {
                fall::offset_point(self.ram, a, &mut p)?;
            }
        }
        let face = self.support(p, 150.)?;
        let mut supported = face.is_some();
        let mut rise = 0.;
        if let Some(hit) = face {
            rise = base - hit.point.y;
            self.ram
                .write(a + LANDING, bytes_of(&hit.point.to_array()))?;
        }
        p[1] += 150.;
        let (height, normal, material) = self.terrain_contact(p)?;
        if p[1] >= height {
            flags(self.ram, a + FLAGS, FACE_FLAG, 0)?;
            // The ground point is saved even if the platform wins.
            self.ram
                .write(a + LANDING, bytes_of(&[p[0], height, p[2]]))?;
            let terrain_rise = base - height;
            if !supported || terrain_rise > rise {
                self.surface(material)?;
                rise = terrain_rise;
            }
            if !supported {
                supported = true;
                if let Some(normal) = normal {
                    self.slope(normal)?;
                    supported = !on_wall;
                }
            }
        }
        let [x, _, z] = self.ram.read::<[f32; 3]>(a + MOTION)?;
        if x * x + z * z < 100. {
            let limit = if self.check.pal != 0 { 12.96 } else { 10.8 };
            rise = rise.clamp(-limit, limit);
        }
        let y = self.ram.read::<f32>(a + MODEL + 4)? - rise;
        self.ram.write(a + MODEL + 4, bytes_of(&y))?;
        if supported {
            return Ok(());
        }
        if self.ram.read::<u32>(a + FLAGS)? & 0x400 != 0 || self.ram.read::<f32>(a + 72)? < 1. {
            flags(self.ram, a + STATE, 0, 0x200)?;
            return unpair(self.ram, a);
        }
        flags(self.ram, a + STATE, 0x20000000, 0)?;
        actions::set(self.ram, a, 28)
    }

    fn climb(&mut self) -> Result<()> {
        let a = self.actor;
        let mut p = model::joint_point(self.ram, a + 160, 1)?;
        let foot = model::joint_point(self.ram, a + 160, 25)?;
        p[0] = foot[0];
        p[2] = foot[2];
        let reach = foot[1] - p[1];
        let face = self.support(p, reach + 10.)?;
        let mut correction = 0.;
        if let Some(hit) = &face
            && reach > hit.distance
        {
            correction = hit.distance - reach;
        }
        p[1] += reach;
        let (height, _, material) = self.terrain_contact(p)?;
        if p[1] >= height {
            flags(self.ram, a + FLAGS, FACE_FLAG, 0)?;
            let delta = height - p[1];
            if correction > delta || face.is_none() {
                self.surface(material)?;
                correction = delta;
            }
        }
        let y = self.ram.read::<f32>(a + MODEL + 4)? + correction.max(-2.);
        self.ram.write(a + MODEL + 4, bytes_of(&y))
    }

    fn land(&mut self) -> Result<bool> {
        let a = self.actor;
        let mut p = self.ram.read::<[f32; 4]>(a + CENTER)?;
        let [x, y, z] = self.ram.read::<[f32; 3]>(a + PREVIOUS)?;
        let start_y = p[1];
        let mut descent = 0.;
        if start_y > y {
            p[1] = y;
            descent = start_y - y;
        }
        p[1] -= 60.;
        let delta = self.ram.read::<f32>(a + MOTION + 4)? + 60. + descent;
        self.ram.write(a + POSITION, bytes_of(&p))?;
        let hit = self
            .stage
            .ground_contact(self.ram, a, self.check.index, delta, 0)?;
        let mut landed = hit.is_some();
        let mut correction = 0.;
        if let Some(hit) = hit {
            // This flag belongs to the stored support, not the landing trace.
            self.remember_face(self.ram.read(a + CONTACT + 224)?)?;
            flags(self.ram, a + FLAGS, 0, LANDED)?;
            self.ram.write(a + 912, &[(hit.flags >> 8) as u8 & 7])?;
            self.ram
                .write(a + LANDING, bytes_of(&hit.point.extend(1.).to_array()))?;
            correction = hit.point.y - start_y;
        }
        p[1] += delta + correction;
        let (height, normal, material) = self.terrain_contact(p)?;
        if p[1] >= height {
            let terrain_delta = height - start_y;
            if !landed || terrain_delta > correction {
                if let Some(normal) = normal {
                    self.slope(normal)?;
                }
                let dx = x - p[0];
                let dz = z - p[2];
                if normal.is_none() || (dx * dx + dz * dz).sqrt() == 0. {
                    flags(self.ram, a + FLAGS, FACE_FLAG, LANDED)?;
                    self.surface(material)?;
                    correction = terrain_delta;
                    self.ram
                        .write(a + LANDING, bytes_of(&[p[0], height, p[2], 1.]))?;
                }
            }
            // A sliding actor also stops falling, even without ActorLanded.
            landed = true;
        }
        if landed {
            let y = self.ram.read::<f32>(a + MODEL + 4)? + correction;
            self.ram.write(a + MODEL + 4, bytes_of(&y))?;
            self.ram
                .write(a + CENTER + 4, bytes_of(&(start_y + correction)))?;
            self.ram.write(a + MOTION + 4, &[0; 4])?;
        }
        Ok(landed)
    }
}

pub(crate) fn step(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &mut Terrain,
    data: &StageData,
    rig: &model::Rig,
    op: u32,
    [actor, address, number, reach]: [u32; 4],
) -> Result<u32> {
    let check = ram.read(address)?;
    let mut ground = Ground {
        ram,
        stage,
        terrain,
        data,
        rig,
        number,
        actor,
        check,
    };
    match op {
        op::VerticalMotion => return ground.vertical(reach),
        op::CeilingDrop => ground.drop_from_ceiling()?,
        op::ClimbClear => return Ok(ground.can_climb()?.into()),
        _ => unreachable!(),
    }
    Ok(0)
}
