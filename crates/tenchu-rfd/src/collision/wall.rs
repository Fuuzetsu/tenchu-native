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

// The first sweep tests each wall against the corrected end position.
// The combined sweep instead compares the distance to the shared radius.
impl Stage {
    pub(crate) fn pair_push(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        radius: f32,
        distance: f32,
        combined: bool,
    ) -> (crate::terrain::Push, bool, Option<u32>) {
        let query = Trace {
            origin,
            delta,
            radius,
            mask: 0x840000,
            exclude: 0,
            mode: Search::Collect,
            capacity: 16,
            strict: false,
        };
        let hits = self.scene.trace(&query, &mut self.projection_w);
        let mut push = crate::terrain::Push::default();
        let mut changed = false;
        if let Some(hit) = hits.line {
            let normal = if combined {
                hit.triangle.face_normal()
            } else {
                -super::normalize(delta)
            };
            let overlap = distance - hit.distance;
            push.add(normal.x * overlap, normal.z * overlap);
            changed = true;
        }
        let [x, z] = push.sum();
        let end = origin + delta + Vec3::new(x, 0., z);
        for hit in hits.list {
            let overlap = if combined {
                if radius <= hit.distance {
                    continue;
                }
                radius - hit.distance
            } else {
                if distance <= hit.distance {
                    continue;
                }
                let depth = (xyz(hit.point) - end).length();
                if radius <= depth {
                    continue;
                }
                radius - depth
            };
            let normal = hit.triangle.face_normal();
            push.add(normal.x * overlap, normal.z * overlap);
            changed = true;
        }
        (push, changed, hits.line.map(|hit| hit.index as u32))
    }
}
