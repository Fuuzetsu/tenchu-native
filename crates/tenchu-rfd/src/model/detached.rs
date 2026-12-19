//! Released joints retain their own motion while the live skeleton advances.
mod cuts;
use super::{Memory, Pose, Result, pose};
use crate::{
    collision::Stage,
    math::{Matrix, inverse, multiply, transform},
    random::Random,
    terrain::{Terrain, normalize},
};
use bytemuck::bytes_of;
pub(crate) use cuts::{Cut, combat, elbow};
use glam::Vec3;

const BOUNCED: u16 = 2;
const STOPPED: u16 = 4;

impl Pose {
    fn release(&mut self, yaw: f32, scatter: bool, rng: &mut Random) {
        let (turn, speed, fall) = if scatter {
            let turn = (3. - rng.unit() * 1.5) * 0.017453292 + yaw;
            (turn, rng.unit() * 2. + 1., rng.unit() * -8. - 2.)
        } else {
            (yaw, 2., -8.)
        };
        self.position = self.world[3];
        self.current = self.world;
        self.velocity = [-turn.sin() * speed, fall, -turn.cos() * speed, 0.];
        self.flags &= !BOUNCED;
    }
}

/// The single joint can trigger another cut. The scattered parts never do.
pub(crate) fn start(
    ram: &mut Memory<'_>,
    model: u32,
    setting: u32,
    rng: &mut Random,
) -> Result<bool> {
    let id = ram.read::<u16>(model + 216)?;
    let scatter = id == 54;
    if id == 35 || !scatter && (setting > 1 || setting == 1 && rng.below(100) < 40) {
        return Ok(false);
    }
    let render = ram.read::<u32>(model + 212)? | 0x800;
    ram.write(model + 212, bytes_of(&render))?;
    let joints = if scatter {
        ram.write(model + 380, &[0x83; 2])?;
        8..=30
    } else {
        11..=11
    };
    let yaw = ram.read(model + 132)?;
    for index in joints {
        let address = pose(ram, model, index)?;
        let mut part: Pose = ram.read(address)?;
        part.release(yaw, scatter, rng);
        ram.write(address, bytes_of(&part))?;
    }
    let flags = ram.read::<u32>(model + 76)? | 0x80;
    ram.write(model + 76, bytes_of(&flags))?;
    Ok(!scatter)
}

impl Pose {
    fn fly(
        &mut self,
        stage: &mut Stage,
        terrain: &Terrain,
        index: u32,
        scatter: bool,
    ) -> (Option<u32>, bool) {
        if self.flags & STOPPED != 0 {
            return (None, false);
        }
        let mut p = Vec3::from_slice(&self.position);
        let mut v = Vec3::from_slice(&self.velocity);
        let wall = stage.joint_wall(p, normalize(v) * 10.);
        if let Some((normal, _)) = wall {
            let fall = v.y;
            v.y = 0.;
            v = normal * (v.length() * 0.9);
            v.y += fall;
            self.velocity[3] = 0.;
        }
        let probe = Vec3::new(p.x, p.y - v.y - 20., p.z);
        let (height, floor) = stage.model_floor(terrain, probe, 10.);
        if scatter && matches!(index, 9 | 11) {
            self.flags |= STOPPED;
        } else {
            p += v;
            self.position[3] += self.velocity[3];
        }
        v.y += 0.43;
        let limit = if scatter { height - 10. } else { height };
        let landed = p.y >= limit;
        if landed {
            p.y = limit;
            if self.flags & BOUNCED != 0 {
                self.flags |= STOPPED;
            } else {
                v *= 0.65;
                v.y = 0. - v.y;
                self.flags |= BOUNCED;
            }
        }
        self.position[..3].copy_from_slice(&p.to_array());
        self.velocity[..3].copy_from_slice(&v.to_array());
        (
            floor.or_else(|| wall.map(|(_, id)| id)),
            landed && (!scatter || index & 3 == 0),
        )
    }
}

struct Skeleton<'a> {
    mesh: u32,
    bones: u32,
    rig: &'a super::Rig,
    inverse: Matrix,
}

impl<'a> Skeleton<'a> {
    fn read(ram: &Memory<'_>, model: u32, rig: &'a super::Rig) -> Result<Self> {
        let mesh = ram.read::<u32>(model + 384)?;
        let world = ram.read::<Matrix>(mesh + 16)?;
        Ok(Self {
            mesh,
            bones: ram.read(mesh + 0x938)?,
            rig,
            inverse: inverse(&world).unwrap_or_default(),
        })
    }

    fn place(
        &self,
        ram: &mut Memory<'_>,
        part: &mut Pose,
        index: u32,
        orientation: Option<Matrix>,
    ) -> Result<()> {
        let bone = self.rig.bone(index) as i32;
        let meta = self.bones.wrapping_add_signed(224 * bone);
        let mut local = match orientation {
            Some(m) => m,
            None => ram.read::<Matrix>((self.mesh + 0x940).wrapping_add_signed(112 * bone))?,
        };
        let [x, y, z, _] = part.position;
        let [x, y, z, w] = transform(&self.inverse, [x, 0. - y, z, 1.]);
        local[3][..3].copy_from_slice(&[x / w, y / w, z / w]);
        let slot = i32::from(ram.read::<i8>(meta + 207)?);
        let palette = (self.mesh + 0x330).wrapping_add_signed(64 * slot);
        let bind = ram.read::<Matrix>(meta + 64)?;
        ram.write(palette, bytes_of(&multiply(bind, local)))?;
        part.current = super::flip_y(local);
        Ok(())
    }
}

pub(super) fn adjust(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    model: u32,
    rig: &super::Rig,
    workspace: u32,
    scatter: bool,
) -> Result<u32> {
    if scatter && (ram.read::<u16>(model + 362)? <= 1 || ram.read::<u32>(model + 212)? & 0x800 == 0)
    {
        return Ok(0);
    }
    let mesh = Skeleton::read(ram, model, rig)?;
    let mut dust = 0;
    let mut last = None;
    let cut = Cut::read(ram, model)?;
    let root = if cut.arm() { u32::from(cut.root) } else { 11 };
    for index in if scatter { 8..=30 } else { root..=root } {
        let address = pose(ram, model, index)?;
        let mut part: Pose = ram.read(address)?;
        let (hit, landed) = part.fly(stage, terrain, index, scatter);
        if landed {
            dust |= 1 << index;
        }
        last = hit.or(last);
        let rest = cut.resting(&mesh, &part);
        mesh.place(ram, &mut part, index, rest)?;
        if cut.arm() && !scatter {
            cuts::wrist(ram, &mesh, address, &part, index)?;
        }
        ram.write(address, bytes_of(&part))?;
    }
    if let Some(hit) = last {
        ram.write(workspace, bytes_of(&hit))?;
    }
    Ok(dust)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::IDENTITY;
    use bytemuck::Zeroable;

    #[test]
    fn release_keeps_the_stop_bit_and_world_position() {
        let mut part = Pose::zeroed();
        part.world = IDENTITY;
        part.world[3] = [15., -40., 22., 1.];
        part.flags = 7;
        let mut rng = Random(15);
        part.release(0., false, &mut rng);
        assert_eq!(part.flags, 5);
        assert_eq!(part.position, part.world[3]);
        assert_eq!(part.velocity, [0., -8., -2., 0.]);
        assert_eq!(rng.0, 15);
        part.release(0., true, &mut rng);
        let mut expected = Random(15);
        for _ in 0..3 {
            expected.next();
        }
        assert_eq!(rng.0, expected.0);
    }

    #[test]
    fn first_landing_bounces_and_second_landing_stops() {
        let mut stage = Stage::default();
        let terrain = Terrain::default();
        let mut part = Pose::zeroed();
        part.position = [0., 9., 0., 1.];
        part.velocity = [1., 2., 0., 0.];
        assert!(part.fly(&mut stage, &terrain, 11, false).1);
        assert_eq!(part.position, [1., 10., 0., 1.]);
        assert_eq!(part.flags, BOUNCED);
        assert!(part.velocity[1] < 0.);
        assert!((0..20).any(|_| part.fly(&mut stage, &terrain, 11, false).1));
        assert_eq!(part.flags, BOUNCED | STOPPED);
        let final_position = part.position;
        assert!(!part.fly(&mut stage, &terrain, 11, false).1);
        assert_eq!(part.position, final_position);
    }
}
