//! Cover acquisition searches both the step and the face normal. The
//! shorter follow-up probes only take direct intersections.
use super::{
    Stage, Vec3,
    trace::{Search, Trace},
    xyz,
};

pub(crate) struct WallHit {
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
    pub flags: u32,
    pub index: Option<u32>,
}

impl Stage {
    pub(crate) fn wall_hit(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        body: Option<f32>,
    ) -> Option<WallHit> {
        let query = Trace {
            origin,
            delta,
            radius: body.unwrap_or(0.),
            mask: 0x840000,
            exclude: 0,
            mode: if body.is_some() {
                Search::Both
            } else {
                Search::Nearest
            },
            capacity: 0,
            strict: false,
        };
        let hits = self.scene.trace(&query, &mut self.projection_w);
        let hit = hits.line.or(hits.normal)?;
        Some(WallHit {
            point: xyz(hit.point),
            normal: hit.triangle.face_normal(),
            distance: hit.distance,
            flags: hit.triangle.flags(),
            index: hits.line.map(|line| line.index as u32),
        })
    }
}
