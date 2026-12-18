//! Stage lighting selection and the volumes that affect detection.
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

mod patch;
pub(crate) mod visibility;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(crate) struct Volume {
    pub position: [f32; 4],
    pub radius: f32,
    pub min_y: f32,
    pub mask: u32,
    pub radius_squared: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(crate) struct Preset {
    pub position: [f32; 3],
    pub radius: f32,
    pub min_y: f32,
    pub mask: u32,
}

pub(crate) fn active(point: [f32; 3], presets: &[Preset], mask: u32) -> bool {
    presets.iter().enumerate().any(|(i, light)| {
        if mask & (1u32.wrapping_shl(i as u32)) == 0 {
            return false;
        }
        let x = light.position[0] - point[0];
        let z = light.position[2] - point[2];
        (x * x + z * z).sqrt() <= light.radius
    })
}

pub(crate) fn inside(point: [f32; 3], volumes: &[Volume]) -> bool {
    let mut matched = false;
    for volume in volumes {
        let mask = volume.mask;
        if mask & 0x80000000 == 0 {
            continue;
        }
        let delta = Vec3::from(point) - Vec3::from_slice(&volume.position);
        if delta.y > volume.min_y && delta.y < 0. {
            let x = delta.x as i32;
            let z = delta.z as i32;
            // The quadrant match carries over to subsequent volumes.
            matched |= mask & 1 != 0 && x <= 0 && z <= 0
                || mask & 2 != 0 && x <= 0 && z >= 0
                || mask & 4 != 0 && x >= 0 && z >= 0
                || mask & 8 != 0 && x >= 0 && z <= 0;
            if matched && delta.length_squared() < volume.radius_squared as f32 {
                return true;
            }
        }
    }
    false
}

pub(crate) fn select(stage: i32, alternate: bool, ambient: u32) -> Option<(u16, u16)> {
    if ambient == 8 {
        return None;
    }
    match stage {
        8 | 9 => Some((0, 1)),
        0..=7 | 16 | 17 | 26 | 28..=30 => Some(if alternate { (3, 3) } else { (0, 1) }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earlier_quadrant_match_unlocks_a_later_radius_test() {
        let point = [0.5, -1., 2.];
        let first = Volume {
            mask: 0x80000002,
            min_y: -3.,
            radius_squared: 1,
            ..Volume::default()
        };
        let second = Volume {
            mask: 0x80000001,
            radius_squared: 10,
            ..first
        };
        assert!(!inside(point, &[second, first]));
        assert!(inside(point, &[first, second]));
        assert!(!inside([1., -1., 2.], &[first, second]));
    }
}
