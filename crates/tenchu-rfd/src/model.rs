//! Joint poses are shared with model animation and the renderer.
use crate::{
    host::Memory,
    math::{self, Matrix},
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use tenchu_assets::Result;

pub(crate) mod detached;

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
    Ok(ram.read::<u32>(model + 40)? + size_of::<Pose>() as u32 * index)
}

pub(crate) fn joint(ram: &Memory<'_>, model: u32, index: u32) -> Result<Vec3> {
    let pose = pose(ram, model, if index > 33 { 0 } else { index })?;
    Ok(Vec3::from_array(ram.read(pose + 192)?))
}

pub(crate) fn attachment(
    ram: &Memory<'_>,
    model: u32,
    mut joint: u32,
    display: u32,
    basis: Matrix,
) -> Result<Matrix> {
    if u32::from(ram.read::<u16>(model + 362)?) < joint {
        if display & 0x10000 == 0 {
            return Ok(math::IDENTITY);
        }
        joint = 0;
    }
    let world: Matrix = ram.read(pose(ram, model, joint)? + 144)?;
    Ok(match joint {
        0 | 1 | 4..=7 | 21 | 26 => world,
        _ => math::multiply(basis, world),
    })
}
