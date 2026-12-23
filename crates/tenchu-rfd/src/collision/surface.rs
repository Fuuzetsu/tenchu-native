//! Floor materials and line-of-sight probes used by the camera, damage,
//! grab and stealth checks.
use super::{
    Stage, Vec3,
    trace::{Search, Trace},
    xyz,
};
use crate::{
    files::Files,
    host::{Memory, op},
    terrain::Terrain,
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result, darkness::collision::StageData};

pub(crate) fn surface_view(material: u8) -> u16 {
    if material >= 13 { 0 } else { 3 }
}

impl Stage {
    pub(crate) fn actor_sight(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        target: u32,
        mode: u32,
        index: u32,
    ) -> Result<bool> {
        let mut start = xyz(ram.read(actor + 600)?);
        let mut end = crate::model::joint(ram, target + 160, 1)?;
        let radius = ram.read(actor + 64)?;
        let height = |body: u32| ram.read::<f32>(ram.read::<u32>(body + 816)? + 40);
        let mut mask = 0x840000;
        match mode {
            2 => {
                start = crate::model::joint(ram, actor + 160, 1)?;
                mask |= 0x20000;
            }
            3 | 4 => {
                if start.y > ram.read::<f32>(target + 604)? - 60. {
                    end.y += height(actor)? * 0.9;
                } else {
                    // When looking down, test the space above the target
                    // before using the full joint-to-joint mask.
                    let mut base = xyz(ram.read(target + 32)?);
                    let half = height(target)? * 0.5;
                    base.y += half;
                    let dy = half + height(actor)? * 0.5;
                    if let Some((_, hit)) = self.segment(base, Vec3::new(0., dy, 0.), mask, radius)
                    {
                        ram.write(index, bytes_of(&hit))?;
                        return Ok(true);
                    }
                    mask |= 0x20000;
                }
                start = crate::model::joint(ram, actor + 160, 1)?;
            }
            _ => {
                start.y -= 60.;
                if mode == 5 {
                    end.y += height(actor)?;
                }
            }
        }
        if let Some((_, hit)) = self.segment(start, end - start, mask, radius) {
            ram.write(index, bytes_of(&hit))?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn surface(
        &mut self,
        terrain: &Terrain,
        data: &StageData,
        point: Vec3,
        margin: f32,
    ) -> (f32, Option<(u8, u8)>) {
        let (ground, surface) = terrain.height(point, true);
        if margin >= ground - point.y {
            return (ground, Some((1, data.material(surface.unwrap_or(0)))));
        }
        let query = Trace {
            origin: point,
            delta: Vec3::new(0., margin, 0.),
            radius: 1.,
            mask: 0x20000,
            exclude: 0,
            mode: Search::Nearest,
            strict: false,
            capacity: 0,
        };
        if let Some(hit) = self.scene.trace(&query, &mut self.projection_w).line {
            let surface = ((hit.triangle.flags() >> 8) & 7) as u8;
            (hit.point[1], Some((2, data.material(surface))))
        } else {
            (ground, None)
        }
    }

    pub(crate) fn surface_request(
        &mut self,
        files: &Files<impl ReadAt>,
        terrain: &Terrain,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::StageMaterial => Ok(files.stage(a)?.material(b as u8).into()),
            op::SurfaceFlags => Ok(player_flags(a, b, c, d)),
            op::SurfaceView => Ok(surface_view(a as u8).into()),
            op::QuerySurface => {
                let (height, hit) = self.surface(
                    terrain,
                    files.stage(a)?,
                    Vec3::from_array(ram.read(b)?),
                    f32::from_bits(c),
                );
                ram.write(d, bytes_of(&height))?;
                Ok(hit.map_or(0, |(result, kind)| u32::from(result) | u32::from(kind) << 8))
            }
            _ => unreachable!(),
        }
    }
}

pub(crate) fn player_flags(material: u32, player: u32, state: u32, status: u32) -> u32 {
    if !matches!(material, 10 | 13..=15)
        || player >= crate::arena::SLOTS as u32
        || !crate::arena::is_player(player as u8)
        || state & 0x46 != 0
    {
        0
    } else if status & 32 != 0 {
        1
    } else {
        3
    }
}
