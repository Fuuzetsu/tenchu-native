//! Discovery of fallen actors and items. The range check includes the boundary
//! for the rejection mask, but choosing the nearest body excludes ties.
use super::Roster;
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

struct Nearby<const N: usize> {
    actors: [u32; N],
    squared: [f32; N],
    len: usize,
}

impl<const N: usize> Roster<N> {
    fn candidates(&self, ram: &Memory<'_>, center: Vec3, limit: f32) -> Result<Nearby<N>> {
        let mut list = Nearby {
            actors: [0; N],
            squared: [0.; N],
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

    pub(crate) fn nearby(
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

pub(super) fn facing_object(ram: &Memory<'_>, actor: u32, body: u32, limit: f32) -> Result<u32> {
    if body == 0 {
        return Ok(0);
    }
    let origin = Vec3::from(ram.read::<[f32; 3]>(actor + POSITION)?);
    let target = Vec3::from(ram.read::<[f32; 3]>(body + POSITION)?);
    Ok(u32::from(facing(
        origin,
        target,
        ram.read(actor + YAW)?,
        limit,
    )))
}

fn facing(origin: Vec3, target: Vec3, yaw: f32, limit: f32) -> bool {
    let delta = origin - target;
    // The model angle is wrapped, but the difference crosses the seam unchanged.
    (wrap(delta.x.atan2(delta.z)) - wrap(yaw)).abs() < limit
}

pub(crate) fn flash_candidate(
    ram: &Memory<'_>,
    [stage, start, waiting, _]: [u32; 4],
) -> Result<u32> {
    let count = ram.read::<i16>(stage + 704)?.clamp(0, 128) as u32;
    for index in start..count {
        let actor = ram.read::<u32>(stage + 4 * index)?;
        if actor != 0 && ram.read::<u32>(actor)? != waiting && ram.read::<f32>(actor + 72)? > 0. {
            return Ok(index + 1);
        }
    }
    Ok(0)
}

pub(crate) fn flash_alert(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    if ram.read::<u16>(actor + 1224)? & 8 == 0 {
        ram.write(actor + 1224, bytes_of(&2u16))?;
        ram.write(actor + 1280, &[0; 4])?;
        ram.write(actor + 1276, &[0; 2])?;
    }
    Ok(())
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn flash_visible(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, item, trace, _]: [u32; 4],
    ) -> Result<u32> {
        if ram.read::<u32>(actor + 800)? & 0x80000 != 0 {
            return Ok(0);
        }
        let kind = ram.read::<u32>(actor + TYPE)?;
        let range = ram.read::<f32>(kind + 80)?;
        let p = Vec3::from_array(ram.read(item + POSITION)?);
        let diff = p - Vec3::from_array(ram.read(actor + POSITION)?);
        let distance = diff.length_squared();
        if range * range > distance && diff.y.abs() < 300. {
            let eye = model::joint(ram, actor + MODEL, 11)?;
            if self.visible(ram, eye, p, true, trace)?
                && (facing_object(ram, actor, item, 1.3962635)? != 0 || distance < 90000.)
            {
                return Ok(1);
            }
        }
        Ok(0)
    }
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

    pub(super) fn notice_item(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        out: u32,
        trace: u32,
    ) -> Result<u32> {
        const ATE_BAIT: u32 = 1346;
        const QUERY_DISTANCE: u32 = 92;
        if self.noticeable.count <= 0 || ram.read::<i8>(actor + ATE_BAIT)? != 0 {
            return Ok(0);
        }
        let origin = Vec3::from(ram.read::<[f32; 3]>(actor + POSITION)?);
        let yaw = ram.read(actor + YAW)?;
        let list = self.noticeable.candidates(ram, origin, 640000.)?;
        let mut nearest = 1000000.;
        let mut found = false;
        for i in 0..list.len {
            let object = list.actors[i];
            let squared = list.squared[i];
            ram.write(object + QUERY_DISTANCE, bytes_of(&squared))?;
            let position = ram.read::<[f32; 4]>(object + POSITION)?;
            let p = Vec3::from_slice(&position);
            if (p.y - origin.y).abs() < 150.
                && squared < nearest
                && facing(origin, p, yaw, 1.3962635)
                && self.visible(ram, model::joint(ram, actor + MODEL, 9)?, p, false, trace)?
            {
                ram.write(out, bytes_of(&position))?;
                nearest = squared;
                found = true;
            }
        }
        Ok(u32::from(found))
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
                    if !self
                        .collision
                        .clear_path(&self.terrain, eye, root, Query::Object)
                    {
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
