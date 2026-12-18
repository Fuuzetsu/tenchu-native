//! Discovery of fallen actors. The range check includes the boundary
//! for the rejection mask, but choosing the nearest body excludes ties.
use super::Fallen;
use crate::{
    collision::path::Query,
    host::{Host, Memory},
    math::wrap,
    model,
};
use bytemuck::{bytes_of, cast_slice};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::{ReadAt, Result};

const POSITION: u32 = 32;
const MODEL: u32 = 160;
const YAW: u32 = 292;
const TYPE: u32 = 816;
const INDEX: u32 = 1220;
const NOTICED: u32 = 1296;

struct Nearby {
    actors: [u32; 64],
    squared: [f32; 64],
    len: usize,
}

impl Fallen {
    fn candidates(&self, ram: &Memory<'_>, center: Vec3, limit: f32) -> Result<Nearby> {
        let mut list = Nearby {
            actors: [0; 64],
            squared: [0.; 64],
            len: 0,
        };
        for &actor in &self.actors[..self.count.max(0) as usize] {
            let p = Vec3::from(ram.read::<[f32; 3]>(actor + POSITION)?);
            let d = p - center;
            let squared = d.x * d.x + d.y * d.y + d.z * d.z;
            if squared <= limit {
                list.actors[list.len] = actor;
                list.squared[list.len] = squared;
                list.len += 1;
            }
        }
        Ok(list)
    }

    pub(super) fn nearby(
        &self,
        ram: &mut Memory<'_>,
        [out, distances, center, radius]: [u32; 4],
    ) -> Result<u32> {
        if self.count == 0 {
            return Ok(u32::MAX);
        }
        let center = Vec3::from(ram.read::<[f32; 3]>(center)?);
        let list = self.candidates(ram, center, f32::from_bits(radius))?;
        ram.write(out, cast_slice(&list.actors[..list.len]))?;
        ram.write(distances, cast_slice(&list.squared[..list.len]))?;
        Ok(list.len as u32)
    }
}

fn facing(origin: Vec3, target: Vec3, yaw: f32, limit: f32) -> bool {
    let delta = origin - target;
    // The model angle is wrapped, but the difference crosses the seam unchanged.
    (wrap(delta.x.atan2(delta.z)) - wrap(yaw)).abs() < limit
}

impl<S: ReadAt> Host<S> {
    pub(super) fn visible(
        &mut self,
        ram: &mut Memory<'_>,
        eye: Vec3,
        mut point: Vec3,
        at_point: bool,
        trace: u32,
    ) -> Result<bool> {
        for offset in [10., 150.].into_iter().take(if at_point { 2 } else { 1 }) {
            point.y -= offset;
            let Some(hit) =
                self.collision
                    .obstruction(&self.terrain, eye, point - eye, Query::Object)
            else {
                return Ok(true);
            };
            if let Some(index) = hit.index {
                ram.write(trace, bytes_of(&index))?;
            }
        }
        Ok(false)
    }

    pub(super) fn notice_fallen(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        out: u32,
        trace: u32,
    ) -> Result<u32> {
        if self.fallen.count <= 0 {
            return Ok(0);
        }
        let origin = Vec3::from(ram.read::<[f32; 3]>(actor + POSITION)?);
        let yaw = ram.read(actor + YAW)?;
        let kind = ram.read::<u32>(actor + TYPE)?;
        let special = ram.read::<u8>(kind)? == 67;
        let range = ram.read::<f32>(kind + 80)?;
        let mut nearest = range * range;
        let list = self.fallen.candidates(ram, origin, nearest)?;
        let mut noticed = ram.read::<u32>(actor + NOTICED)?;
        let mut chosen = 0;
        for i in 0..list.len {
            let body = list.actors[i];
            let bit = 1u32 << (ram.read::<u16>(body + INDEX)? & 31);
            if noticed & bit != 0 {
                continue;
            }
            if (ram.read::<u8>(ram.read::<u32>(body + TYPE)?)? == 67) != special {
                // Even a rejected body may suppress a later one with the same bit.
                noticed |= bit;
                continue;
            }
            let position = ram.read::<[f32; 4]>(body + POSITION)?;
            let p = Vec3::from_slice(&position);
            if (p.y - origin.y).abs() < 100.
                && list.squared[i] < nearest
                && facing(origin, p, yaw, FRAC_PI_2)
            {
                let eye = model::joint(ram, actor + MODEL, 9)?;
                if !self.visible(ram, eye, p, false, trace)? {
                    continue;
                }
                if self.tools.tweaks.strict_corpse_sight {
                    if ram.read::<u32>(body + MODEL + 40)? == 0 {
                        continue;
                    }
                    let root = model::joint(ram, body + MODEL, 1)?;
                    if !self.collision.clear_to_body(&self.terrain, eye, root) {
                        continue;
                    }
                }
                ram.write(out, bytes_of(&position))?;
                nearest = list.squared[i];
                chosen = bit;
            }
        }
        ram.write(actor + NOTICED, bytes_of(&(noticed | chosen)))?;
        Ok(u32::from(chosen != 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn facing_rejects_the_edge_and_does_not_join_the_two_sides_of_the_seam() {
        assert!(!facing(Vec3::ZERO, Vec3::X, 0., FRAC_PI_2));
        let point = Vec3::new(0.01, 0., 1.);
        assert!(!facing(Vec3::ZERO, point, PI, FRAC_PI_2));
        assert!(facing(Vec3::ZERO, point, -PI, FRAC_PI_2));
    }
}
