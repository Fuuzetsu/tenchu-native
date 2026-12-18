//! The reticle casts from the camera target. On release a second cast
//! starts at hand height, with the length still measured from joint 9.
use crate::{
    collision::Stage,
    host::Memory,
    model,
    terrain::{Terrain, normalize},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

mod cable;
mod flight;
pub(crate) use cable::draw;
pub(crate) use flight::{Shot, fire, status, update};

use super::world::*;

const TARGET: u32 = SURFACE_NORMAL;
const LAUNCH: u32 = VELOCITY;
const CABLE: u32 = 696;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct Cable {
    side_step: f32,
    side_decay: f32,
    side: f32,
    vertical_step: f32,
    vertical_decay: f32,
    sag: f32,
    side_ripple: f32,
    vertical_ripple: f32,
    duration: f32,
    speed: f32,
    draw: u32,
    points: i16,
    wave_frame: i16,
}

const RANGE: u32 = 40;
const SURFACE: u32 = 48;

fn terrain_target(
    origin: Vec3,
    delta: Vec3,
    hand: Vec3,
    range: f32,
    spacing: f32,
    mut floor: impl FnMut(Vec3) -> f32,
) -> Option<Vec3> {
    let mut remaining = range / spacing;
    let step = delta / remaining;
    let mut p = origin;
    while remaining >= 1. {
        p += step;
        if p.y >= floor(p) {
            if range >= (p - hand).length() {
                if step.x != 0. && step.z != 0. {
                    p += normalize(Vec3::new(step.x, 0., step.z)) * -spacing;
                }
                return Some(p);
            }
            break;
        }
        remaining -= 1.;
    }
    None
}

pub(crate) fn aim(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    item: u32,
    target: u32,
    start: Option<[f32; 4]>,
    (index, spacing): (u32, f32),
) -> Result<bool> {
    if spacing <= 0. {
        return Err("Invalid RFD grapple grid spacing".into());
    }
    let owner = ram.read::<u32>(item + OWNER)?;
    let range = ram.read::<f32>(target + RANGE)?;
    let (base, delta) = if let Some(base) = start {
        let end = Vec3::from_array(ram.read(target)?);
        (base, end - Vec3::from_slice(&base))
    } else {
        let slot = ram.read::<u32>(owner + 936)?;
        let camera = ram.read::<u32>(slot)?;
        let eye = Vec3::from_array(ram.read(camera)?);
        let base: [f32; 4] = ram.read(camera + 64)?;
        let origin = Vec3::from_slice(&base);
        let delta = normalize(origin - eye) * range;
        ram.write(target, bytes_of(&(origin + delta).extend(0.).to_array()))?;
        (base, delta)
    };
    ram.write(item + POSITION, bytes_of(&base))?;
    ram.write(item + 64, bytes_of(&[1f32; 2]))?;
    let origin = Vec3::from_slice(&base);
    let hand = model::joint(ram, owner + 160, 9)?;
    let mut found = false;
    if let Some(hit) = terrain_target(origin, delta, hand, range, spacing, |p| {
        terrain.height(p, false).0
    }) {
        ram.write(target, bytes_of(&hit.extend(0.).to_array()))?;
        ram.write(target + SURFACE, bytes_of(&0x40000u32))?;
        found = true;
    }
    let end = Vec3::from_array(ram.read(target)?);
    if let Some((point, flags)) = stage.grapple_line(ram, index, origin, end - origin)?
        && range >= (Vec3::from_slice(&point) - hand).length()
    {
        ram.write(target, bytes_of(&point))?;
        ram.write(target + SURFACE, bytes_of(&flags))?;
        found = flags & 8 == 0;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_reach_uses_the_full_distance_before_backing_up() {
        let start = Vec3::new(0., -3., 0.);
        let end = Vec3::new(6., 0., 8.);
        let cast = |x, hand| terrain_target(start, Vec3::new(x, 3., 8.), hand, 10., 5., |_| 0.);
        assert_eq!(cast(6., start), None);
        assert_eq!(cast(6., Vec3::ZERO), Some(end * 0.5));
        assert_eq!(cast(0., start), Some(Vec3::new(0., 0., 8.)));
    }
}
