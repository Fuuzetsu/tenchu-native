//! Floor materials and line-of-sight probes used by the camera, damage,
//! grab and stealth checks.
use super::{
    Stage, Vec3, Vector,
    trace::{Search, Trace},
    xyz,
};
use crate::{
    files::Files,
    host::{Memory, op},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result, darkness::collision::StageData};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Sight {
    start: Vector,
    end: Vector,
    actor_joint: Vector,
    target_joint: Vector,
    target: Vector,
    radius: f32,
    actor_height: f32,
    target_height: f32,
}

impl Stage {
    pub(super) fn blocked(&mut self, sight: Sight, mode: u32) -> Option<u32> {
        let mut start = xyz(sight.start);
        let mut end = xyz(sight.target_joint);
        let mut mask = 0x840000;
        match mode {
            2 => {
                start = xyz(sight.actor_joint);
                mask |= 0x20000;
            }
            3 | 4 => {
                if start.y > sight.end[1] - 60. {
                    end.y += sight.actor_height * 0.9;
                } else {
                    // When looking down, test the space above the target
                    // before using the full joint-to-joint mask.
                    let mut base = xyz(sight.target);
                    base.y += sight.target_height * 0.5;
                    let dy = sight.target_height * 0.5 + sight.actor_height * 0.5;
                    if let Some((_, index)) =
                        self.segment(base, Vec3::new(0., dy, 0.), mask, sight.radius)
                    {
                        return Some(index);
                    }
                    mask |= 0x20000;
                }
                start = xyz(sight.actor_joint);
            }
            _ => {
                start.y -= 60.;
                if mode == 5 {
                    end.y += sight.actor_height;
                }
            }
        }
        self.segment(start, end - start, mask, sight.radius)
            .map(|(_, index)| index)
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
            op::SurfaceView => Ok(if a >= 13 { 0 } else { 3 }),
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

fn player_flags(material: u32, player: u32, state: u32, status: u32) -> u32 {
    if !matches!(material, 10 | 13..=15) || player > 1 || state & 0x46 != 0 {
        0
    } else if status & 32 != 0 {
        1
    } else {
        3
    }
}
