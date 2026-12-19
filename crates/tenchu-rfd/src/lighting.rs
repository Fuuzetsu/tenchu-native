//! Stage lighting selection and the volumes that affect detection.
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use tenchu_assets::darkness::lighting::Volume as Preset;

pub(crate) mod area;
pub(crate) mod bank;
mod bridge;
pub(crate) mod model;
mod patch;
mod scene;
pub(crate) mod visibility;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Volume {
    pub position: [f32; 4],
    pub radius: f32,
    pub min_y: f32,
    pub mask: u32,
    pub radius_squared: i32,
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

/// A point light in stage coordinates after the current tick's tasks.
#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub slot: usize,
    pub position: Vec3,
    pub color: [f32; 3],
    pub radius: f32,
    pub flame: bool,
    pub transient: bool,
}

impl<S> crate::Game<S> {
    pub fn lights(&self) -> impl Iterator<Item = PointLight> + '_ {
        let bank = &self.host.lights;
        (0..32)
            .chain(bank::DYNAMIC..bank::DYNAMIC + bank.dynamic)
            .filter_map(|slot| {
                let light = bank.get(slot);
                if light.enabled == 0 || light.kind != 0 || light.radius <= 0. {
                    return None;
                }
                Some(PointLight {
                    slot,
                    position: Vec3::from_slice(&light.position),
                    color: [light.color[0], light.color[1], light.color[2]],
                    radius: light.radius,
                    flame: light.flags & 0xcc00 != 0,
                    transient: slot >= bank::DYNAMIC,
                })
            })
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
