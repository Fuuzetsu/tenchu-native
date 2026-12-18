//! Body sweeps used when clearing animation offsets and landing on platforms.
use super::{
    Stage, Vec3,
    trace::{Search, Trace},
    xyz,
};
use crate::{
    host::{Memory, op},
    model,
    terrain::Terrain,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

impl Stage {
    pub(crate) fn platform(
        &mut self,
        ram: &mut Memory<'_>,
        index: u32,
        origin: Vec3,
        distance: f32,
        radius: f32,
    ) -> Result<Option<f32>> {
        if let Some(hit) = self.vertical(origin, distance, radius, true).line {
            ram.write(index, bytes_of(&(hit.index as u32)))?;
            return Ok(Some(hit.point[1]));
        }
        Ok(None)
    }

    fn clearance(
        &mut self,
        ram: &mut Memory<'_>,
        terrain: &Terrain,
        actor: u32,
        distance: f32,
        index: u32,
    ) -> Result<()> {
        let joint = model::joint_point(ram, actor + 160, 1)?;
        ram.write(actor + 32, bytes_of(&joint))?;
        let distance = distance.abs();
        let origin = xyz(joint);
        let delta = Vec3::new(0., distance, 0.);
        let trace = Trace {
            origin,
            delta,
            radius: ram.read(actor + 64)?,
            mask: 0x860000,
            exclude: 0,
            mode: Search::Collect,
            strict: true,
            capacity: 16,
        };
        let hits = self.scene.trace(&trace, &mut self.projection_w);
        let mut correction = 0.;
        if let Some(hit) = hits.line {
            ram.write(index, bytes_of(&(hit.index as u32)))?;
            if distance > hit.distance {
                correction = hit.distance - distance;
            }
        }
        for hit in hits.list {
            if distance > hit.distance {
                let amount = (distance - hit.distance) * hit.triangle.face_normal().y;
                if correction > amount {
                    correction = amount;
                }
            }
        }
        let end = delta + origin;
        let ground = terrain.height(end, false).0;
        if end.y > ground && correction > ground - end.y {
            correction = ground - end.y;
        }
        let movement = ram.read::<f32>(actor + 636)? + correction;
        ram.write(actor + 636, bytes_of(&movement))
    }

    pub(crate) fn stealth_floor(
        &mut self,
        ram: &mut Memory<'_>,
        terrain: &Terrain,
        actor: u32,
        index: u32,
    ) -> Result<(f32, bool)> {
        let point = xyz(ram.read(actor + 600)?);
        let height = terrain.height(point, false).0;
        let mut start = xyz(ram.read(actor + 32)?);
        start.y -= 50.;
        // The range starts at the unshifted stage height, even after raising the body.
        let mut distance = height - point.y;
        let grounded = if distance > 200. {
            distance = 200.;
            false
        } else {
            true
        };
        let radius = ram.read(actor + 64)?;
        Ok(match self.platform(ram, index, start, distance, radius)? {
            Some(y) => (y, true),
            None => (height, grounded),
        })
    }

    pub(crate) fn actor_floor(
        &mut self,
        ram: &mut Memory<'_>,
        terrain: &Terrain,
        service: u32,
        [actor, value, index, _]: [u32; 4],
    ) -> Result<u32> {
        match service {
            op::ClearFloor => {
                self.clearance(ram, terrain, actor, f32::from_bits(value), index)?;
                Ok(1)
            }
            op::EventFloor => {
                let mut point = xyz(ram.read(value)?);
                let mut height = terrain.height(point, false).0;
                point.y -= 90.;
                let distance = height - point.y;
                let radius = ram.read(actor + 64)?;
                if distance >= 0.
                    && let Some(y) = self.platform(ram, index, point, distance, radius)?
                    && height > y
                {
                    height = y;
                }
                Ok(height.to_bits())
            }
            _ => unreachable!(),
        }
    }
}
