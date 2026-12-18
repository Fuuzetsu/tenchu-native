//! Choose a usable edge before testing clearance. A blocked direct hit
//! can be replaced by an eligible face from the projection list.
use super::{Stage, Vec3, xyz};
use crate::host::Memory;
use tenchu_assets::Result;

pub(crate) struct LedgeFace {
    pub point: Vec3,
    pub vertices: [Vec3; 3],
    pub normal: Vec3,
    pub flags: u32,
}

pub(crate) enum LedgeContact {
    Clear,
    Blocked,
    Face(LedgeFace),
}

impl Stage {
    pub(crate) fn ledge_contact(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        index: u32,
        delta: Vec3,
    ) -> Result<LedgeContact> {
        let origin = xyz(ram.read(actor + 32)?);
        let hits = self.sweep(origin, delta, ram.read(actor + 64)?, 0x860000, true);
        hits.store(ram, 0, index, true)?;
        for hit in hits.line.into_iter().chain(hits.list) {
            let triangle = hit.triangle;
            let flags = triangle.flags();
            if flags & 0x850000 == 0 {
                return Ok(LedgeContact::Face(LedgeFace {
                    point: xyz(hit.point),
                    vertices: [triangle.a, triangle.b, triangle.c].map(xyz),
                    normal: triangle.face_normal(),
                    flags,
                }));
            }
        }
        Ok(if hits.line.is_some() {
            LedgeContact::Blocked
        } else {
            LedgeContact::Clear
        })
    }

    pub(crate) fn ledge_wall(&mut self, origin: Vec3, delta: Vec3) -> Option<([f32; 4], Vec3)> {
        let hit = self.surface_hit(origin, delta, 0x840000, true)?;
        Some((hit.point, hit.triangle.face_normal()))
    }
}
