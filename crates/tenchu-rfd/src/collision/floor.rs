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

enum Barrier<'a> {
    Ground(&'a Terrain),
    Ceiling,
}

pub(crate) struct FloorHit {
    pub point: Vec3,
    pub distance: f32,
    pub flags: u32,
}

impl From<super::Hit<'_>> for FloorHit {
    fn from(hit: super::Hit<'_>) -> Self {
        Self {
            point: xyz(hit.point),
            distance: hit.distance,
            flags: hit.triangle.flags(),
        }
    }
}

impl Stage {
    pub(crate) fn grapple_line(
        &mut self,
        ram: &mut Memory<'_>,
        index: u32,
        origin: Vec3,
        delta: Vec3,
    ) -> Result<Option<([f32; 4], u32)>> {
        let query = Trace {
            origin,
            delta,
            radius: 1.,
            mask: 0x60000,
            exclude: 0,
            mode: Search::Both,
            strict: false,
            capacity: 0,
        };
        let hits = self.scene.trace(&query, &mut self.projection_w);
        hits.store(ram, 0, index, true)?;
        let hit = hits
            .line
            .or_else(|| hits.normal.filter(|h| h.distance.abs() < 30.));
        Ok(hit.map(|h| (h.point, h.triangle.flags())))
    }

    pub(crate) fn ground_contact(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        index: u32,
        distance: f32,
        record: u32,
    ) -> Result<Option<FloorHit>> {
        let origin = xyz(ram.read(actor + 32)?);
        let mask = if record == 0 { 0x20000 } else { 0x20080 };
        let hits = self.vertical_mask(origin, distance, ram.read(actor + 64)?, true, mask);
        hits.store(ram, record, index, true)?;
        Ok(hits.line.map(FloorHit::from))
    }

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
        barrier: Barrier<'_>,
        actor: u32,
        distance: f32,
        index: u32,
    ) -> Result<()> {
        let joint = model::joint_point(ram, actor + 160, 1)?;
        ram.write(actor + 32, bytes_of(&joint))?;
        let distance = distance.abs();
        let origin = xyz(joint);
        let ceiling = matches!(barrier, Barrier::Ceiling);
        let delta = Vec3::new(0., if ceiling { -distance } else { distance }, 0.);
        let trace = Trace {
            origin,
            delta,
            radius: ram.read(actor + 64)?,
            mask: if ceiling { 0x840000 } else { 0x860000 },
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
                correction = if ceiling {
                    distance - hit.distance
                } else {
                    hit.distance - distance
                };
            }
        }
        for hit in hits.list {
            if distance > hit.distance {
                let amount = (distance - hit.distance) * hit.triangle.face_normal().y;
                if (ceiling && amount > correction) || (!ceiling && correction > amount) {
                    correction = amount;
                }
            }
        }
        if let Barrier::Ground(terrain) = barrier {
            let end = delta + origin;
            let ground = terrain.height(end, false).0;
            if end.y > ground && correction > ground - end.y {
                correction = ground - end.y;
            }
        }
        let movement = ram.read::<f32>(actor + 636)? + correction;
        ram.write(actor + 636, bytes_of(&movement))
    }

    pub(crate) fn fall_ceiling(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        distance: f32,
        index: u32,
    ) -> Result<()> {
        self.clearance(ram, Barrier::Ceiling, actor, distance, index)
    }

    // These line probes do not change the shared triangle index.
    fn line(&mut self, origin: Vec3, dy: f32, mask: u32, strict: bool) -> Option<f32> {
        self.surface_line(origin, Vec3::new(0., dy, 0.), mask, strict)
            .map(|h| h.point.y)
    }

    pub(crate) fn surface_line(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        mask: u32,
        strict: bool,
    ) -> Option<FloorHit> {
        self.surface_hit(origin, delta, mask, strict)
            .map(FloorHit::from)
    }

    pub(super) fn surface_hit(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        mask: u32,
        strict: bool,
    ) -> Option<super::Hit<'_>> {
        let query = Trace {
            origin,
            delta,
            radius: 0.,
            mask,
            exclude: 0,
            mode: Search::Nearest,
            strict,
            capacity: 0,
        };
        self.scene.trace(&query, &mut self.projection_w).line
    }

    pub(crate) fn probe(
        &mut self,
        ram: &mut Memory<'_>,
        terrain: &Terrain,
        actor: u32,
        distance: f32,
    ) -> Result<Option<f32>> {
        let position = ram.read(actor + 600)?;
        ram.write(actor + 32, bytes_of(&position))?;
        let origin = xyz(position);
        let height = match self.line(origin, distance, 0x20000, false) {
            Some(y) => Some(y),
            None => {
                let y = terrain.height(origin, false).0;
                (origin.y + distance > y).then_some(y)
            }
        };
        Ok(height.map(|y| origin.y - y))
    }

    pub(crate) fn correct_ceiling(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        at: [f32; 4],
        only_movement: bool,
        scratch: u32,
    ) -> Result<bool> {
        let mut origin = xyz(at);
        origin.y -= 30.;
        model::submit::update_bounds(ram, actor + 160, scratch)?;
        let top = ram.read::<f32>(actor + 160 + 256 + 4)?;
        let Some(y) = self.line(origin, top - origin.y, 0x840000, true) else {
            return Ok(false);
        };
        let adjustment = y - top;
        let offsets: &[u32] = if only_movement {
            &[636]
        } else {
            &[276, 604, 620]
        };
        for &offset in offsets {
            let address = actor + offset;
            let moved = ram.read::<f32>(address)? + adjustment;
            ram.write(address, bytes_of(&moved))?;
        }
        Ok(true)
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
        [actor, value, index, scratch]: [u32; 4],
    ) -> Result<u32> {
        match service {
            op::ProbeGround => {
                if let Some(delta) = self.probe(ram, terrain, actor, ram.read(value)?)? {
                    ram.write(value, bytes_of(&delta))?;
                    Ok(1)
                } else {
                    Ok(0)
                }
            }
            op::CorrectCeiling => Ok(u32::from(self.correct_ceiling(
                ram,
                actor,
                ram.read(value)?,
                index != 0,
                scratch,
            )?)),
            op::FallCeiling => {
                self.fall_ceiling(ram, actor, f32::from_bits(value), index)?;
                Ok(1)
            }
            op::ClearFloor => {
                self.clearance(
                    ram,
                    Barrier::Ground(terrain),
                    actor,
                    f32::from_bits(value),
                    index,
                )?;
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
