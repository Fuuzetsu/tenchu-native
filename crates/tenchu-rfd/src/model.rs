//! Joint poses are shared with model animation and the renderer.
use crate::{
    host::Memory,
    math::{self, Matrix},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
pub(crate) use motion::Rig;
use motion::Scene;
use tenchu_assets::Result;

pub(crate) mod appearance;
pub(crate) mod attachment;
pub(crate) mod cache;
pub(crate) mod channels;
pub(crate) mod cloth;
pub(crate) mod detached;
pub(crate) mod draw_list;
pub(crate) mod frame;
pub(crate) mod legacy;
pub(crate) mod live;
pub(crate) mod material;
pub(crate) mod mesh;
pub(crate) mod motion;
pub(crate) mod outfit;
pub(crate) mod pass;
mod pool;
pub(crate) mod requests;
pub(crate) mod rotation;
pub(crate) mod skin;
pub(crate) mod slots;
pub(crate) mod stage;
pub(crate) mod submit;
pub(crate) mod visibility;
pub(crate) mod weapons;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Pose {
    flags: u16,
    reserved: u16,
    parent: u32,
    weight: f32,
    step: f32,
    position: [f32; 4],
    velocity: [f32; 4],
    scratch: [[f32; 4]; 2],
    current: Matrix,
    world: Matrix,
}

fn pose(ram: &Memory<'_>, model: u32, index: u32) -> Result<u32> {
    Ok(ram
        .read::<u32>(model + 40)?
        .wrapping_add((size_of::<Pose>() as u32).wrapping_mul(index)))
}

pub(crate) fn joint(ram: &Memory<'_>, model: u32, index: u32) -> Result<Vec3> {
    Ok(Vec3::from_slice(&joint_point(ram, model, index)?))
}

pub(crate) fn joint_point(ram: &Memory<'_>, model: u32, index: u32) -> Result<[f32; 4]> {
    let pose = pose(ram, model, if index as i32 > 33 { 0 } else { index })?;
    ram.read(pose + 192)
}

pub(crate) struct JointHit {
    pub index: u16,
    pub point: [f32; 4],
    pub distance: f32,
}

pub(crate) fn closest_joint(ram: &Memory<'_>, model: u32, at: Vec3) -> Result<Option<JointHit>> {
    let mut best = 1_000_000f32;
    let mut hit = None;
    for index in 8..ram.read::<u16>(model + 362)? {
        let point = joint_point(ram, model, u32::from(index))?;
        let distance = Vec3::from_slice(&point).distance_squared(at);
        if distance < best {
            best = distance;
            hit = Some(JointHit {
                index,
                point,
                distance,
            });
        }
    }
    Ok(hit)
}

pub(crate) fn inset(distance: f32) -> f32 {
    if distance > 400. { 0.35 } else { 0.7 }
}

fn socket_world(
    ram: &Memory<'_>,
    model: u32,
    mut joint: u32,
    display: u32,
) -> Result<Option<(u32, Matrix)>> {
    if i32::from(ram.read::<u16>(model + 362)?) < joint as i32 {
        if display & 0x10000 == 0 {
            return Ok(None);
        }
        joint = 0;
    }
    let world: Matrix = ram.read(pose(ram, model, joint)? + 144)?;
    Ok(Some((joint, world)))
}

pub(crate) fn attachment(
    ram: &Memory<'_>,
    model: u32,
    joint: u32,
    display: u32,
    basis: Matrix,
) -> Result<Matrix> {
    let Some((joint, world)) = socket_world(ram, model, joint, display)? else {
        return Ok(math::IDENTITY);
    };
    Ok(match joint {
        0 | 1 | 4..=7 | 21 | 26 => world,
        _ => math::multiply(basis, world),
    })
}

const WORLD_READY: u16 = 1;
const BLEND_COMPLETE: u32 = 8;
const NO_MOTION: u32 = 1 << 31;

pub(crate) fn flip_y(mut matrix: Matrix) -> Matrix {
    for (i, j) in [(1, 0), (1, 2), (0, 1), (2, 1), (3, 1)] {
        matrix[i][j] *= -1.;
    }
    matrix
}

fn placement([x, y, z, _]: [f32; 4], [pitch, yaw]: [f32; 2], mesh: bool) -> Matrix {
    let pitch = if mesh { 0. - pitch } else { pitch };
    let mut world = math::multiply(math::rotation_x(pitch), math::rotation_y(yaw));
    world[3] = [x, if mesh { 0. - y } else { y }, z, 1.];
    world
}

fn prepare(
    ram: &mut Memory<'_>,
    stage: &mut crate::collision::Stage,
    terrain: &crate::terrain::Terrain,
    model: u32,
    scene: &Scene,
    rig: &Rig,
) -> Result<(u32, u32)> {
    let Scene {
        mode,
        device,
        scratch,
        flags,
        active,
        index,
        ..
    } = *scene;
    let mesh = ram.read::<u32>(model + 384)?;
    let motion = ram.read::<u32>(model + 80)? & !BLEND_COMPLETE;
    ram.write(model + 80, bytes_of(&motion))?;
    let height = if matches!(mode, 3..=5) {
        let position = Vec3::from_array(ram.read(model + 112)?);
        let (y, hit) = stage.model_floor(terrain, position, 10.);
        if let Some(hit) = hit {
            ram.write(index, bytes_of(&hit))?;
        }
        -y
    } else {
        -100000.
    };
    ram.write(mesh + 0x84, bytes_of(&height))?;
    if motion & NO_MOTION != 0 {
        return Ok((mesh, motion));
    }
    let length = if ram.read::<u32>(mesh + 0x930)? != 0 {
        ram.read::<i16>(mesh + 0x18a8)?
    } else {
        0
    };
    ram.write(model + 88, bytes_of(&(f32::from(length) - 1.)))?;
    let imported = rig.player_motion(ram, model.wrapping_sub(160))?;
    motion::play(
        ram,
        mesh,
        [device, scratch, flags & 0x04000000, active],
        imported,
    )?;
    Ok((mesh, motion))
}

fn joint_count(ram: &Memory<'_>, model: u32) -> Result<u32> {
    Ok(if ram.read::<u16>(model + 362)? > 1 {
        33
    } else {
        1
    })
}

pub(crate) fn bounds(ram: &mut Memory<'_>, model: u32) -> Result<()> {
    let position = ram.read::<[f32; 4]>(model + 112)?;
    let world = placement(position, ram.read(model + 128)?, false);
    let mut min = [100000., 100000., 100000., position[3]];
    let mut max = [-100000., -100000., -100000., position[3]];
    let start = pose(ram, model, 0)?;
    for index in 0..joint_count(ram, model)? {
        let address = start + index * size_of::<Pose>() as u32;
        let mut part: Pose = ram.read(address)?;
        if part.flags & WORLD_READY != 0 {
            continue;
        }
        part.world = math::multiply(part.current, world);
        part.flags |= WORLD_READY;
        ram.write(address, bytes_of(&part))?;
        if index != 0 {
            for (i, &v) in part.world[3][..3].iter().enumerate() {
                min[i] = if v > min[i] { min[i] } else { v };
                max[i] = if max[i] > v { max[i] } else { v };
            }
        }
    }
    for i in 0..3 {
        min[i] -= position[i];
        max[i] -= position[i];
    }
    ram.write(model + 224, bytes_of(&[min, max]))
}

fn local_pose(ram: &mut Memory<'_>, model: u32, mesh: u32, rig: &Rig) -> Result<()> {
    let blending = ram.read::<u8>(mesh + 0x18ad)? != 0;
    let start = pose(ram, model, 0)?;
    for index in 0..joint_count(ram, model)? {
        let address = start + index * size_of::<Pose>() as u32;
        let mut part: Pose = ram.read(address)?;
        let joint = match index {
            31 => 10,
            32 => 11,
            i => i,
        };
        let bone = rig.bone(joint);
        let matrix = ram.read(mesh + 0x940 + 112 * bone)?;
        part.current = flip_y(matrix);
        if !blending {
            part.weight = 1.;
        }
        part.flags &= !WORLD_READY;
        ram.write(address, bytes_of(&part))?;
    }
    Ok(())
}

fn update(
    ram: &mut Memory<'_>,
    stage: &mut crate::collision::Stage,
    terrain: &crate::terrain::Terrain,
    model: u32,
    scene: &Scene,
    rig: &Rig,
) -> Result<u32> {
    let (mesh, mut motion) = prepare(ram, stage, terrain, model, scene, rig)?;
    if motion & NO_MOTION == 0 {
        let world = placement(ram.read(model + 112)?, ram.read(model + 128)?, true);
        ram.write(mesh + 16, bytes_of(&world))?;
    }
    local_pose(ram, model, mesh, rig)?;
    let mut dust = 0;
    let cut = detached::Cut::read(ram, model)?;
    if ram.read::<u32>(model + 212)? & 0x800 != 0 && !cut.restore(ram, model)? {
        let scatter = ram.read::<u16>(model + 216)? == 54;
        dust = detached::adjust(ram, stage, terrain, model, rig, scene.index, scatter)?;
        if !scatter {
            ram.write(mesh + 0x5e, &[if cut.arm() { cut.root } else { 1 }])?;
        }
    } else {
        ram.write(mesh + 0x5e, &[0])?;
    }
    bounds(ram, model)?;
    let complete = ram.read::<f32>(pose(ram, model, 0)? + 8)? >= 1.;
    if complete {
        motion = (motion | BLEND_COMPLETE) & !0x310;
    } else {
        motion &= !BLEND_COMPLETE;
    }
    ram.write(model + 80, bytes_of(&motion))?;
    Ok(dust | u32::from(complete))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn projectiles_ignore_root_joints_and_keep_the_first_equal_distance() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        ram.write(40, bytes_of(&512u32))?;
        ram.write(362, bytes_of(&10u16))?;
        for (idx, x) in [(8, -20f32), (9, 20.)] {
            ram.write(pose(&ram, 0, idx)? + 192, bytes_of(&[x, 0., 0., 1.]))?;
        }
        let hit = closest_joint(&ram, 0, Vec3::ZERO)?.unwrap();
        assert_eq!(hit.index, 8);
        assert_eq!(inset(hit.distance), 0.7);
        let hit = closest_joint(&ram, 0, Vec3::new(41., 0., 0.))?.unwrap();
        assert_eq!((hit.index, inset(hit.distance)), (9, 0.35));
        assert!(closest_joint(&ram, 0, Vec3::new(1020., 0., 0.))?.is_none());
        Ok(())
    }

    #[test]
    fn bounds_skip_the_root_and_previously_evaluated_joints() -> Result<()> {
        let mut bytes = vec![0; 8192];
        let mut ram = Memory(&mut bytes);
        ram.write(40, bytes_of(&512_u32))?;
        ram.write(362, bytes_of(&33_u16))?;
        ram.write(112, bytes_of(&[4_f32, 8., 12., 0.]))?;
        for index in 0..33 {
            let mut part = Pose::zeroed();
            part.current = math::IDENTITY;
            part.current[3][0] = match index {
                0 => -100.,
                1 => {
                    part.flags = WORLD_READY;
                    100.
                }
                i => i as f32,
            };
            ram.write(pose(&ram, 0, index)?, bytes_of(&part))?;
        }
        bounds(&mut ram, 0)?;
        assert_eq!(ram.read::<[f32; 4]>(224)?, [2., 0., 0., 0.]);
        assert_eq!(ram.read::<[f32; 4]>(240)?, [32., 0., 0., 0.]);
        assert_eq!(joint(&ram, 0, 34)?, Vec3::new(-96., 8., 12.));
        Ok(())
    }
}
