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

impl WallHit {
    fn from_face(hit: super::Hit<'_>, direct: bool) -> Self {
        Self {
            point: xyz(hit.point),
            normal: hit.triangle.face_normal(),
            distance: hit.distance,
            flags: hit.triangle.flags(),
            index: direct.then_some(hit.index as u32),
        }
    }
}

impl Stage {
    pub(super) fn sweep(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        radius: f32,
        mask: u32,
        strict: bool,
    ) -> super::trace::Contacts<'_> {
        let query = Trace {
            origin,
            delta,
            radius,
            mask,
            exclude: 0,
            mode: Search::Collect,
            capacity: 16,
            strict,
        };
        self.scene.trace(&query, &mut self.projection_w)
    }

    // The line correction precedes the ordered list of face projections.
    // Only that first hit updates the shared triangle index.
    pub(crate) fn wall_contacts(
        &mut self,
        origin: Vec3,
        delta: Vec3,
        radius: f32,
        mask: u32,
        strict: bool,
    ) -> impl Iterator<Item = WallHit> {
        let hits = self.sweep(origin, delta, radius, mask, strict);
        hits.line
            .into_iter()
            .map(|hit| WallHit::from_face(hit, true))
            .chain(
                hits.list
                    .into_iter()
                    .map(|hit| WallHit::from_face(hit, false)),
            )
    }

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
        Some(WallHit::from_face(hit, hits.line.is_some()))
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
        let hits = self.sweep(origin, delta, radius, 0x840000, false);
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

pub(crate) struct RevivalSpace {
    pub floor: Option<(f32, u32, u32)>,
    pub push: crate::terrain::Push,
}

impl Stage {
    pub(crate) fn revival_space(&mut self, origin: Vec3, radius: f32) -> RevivalSpace {
        let hits = self.sweep(origin, Vec3::new(0., 240., 0.), radius, 0x860080, false);
        let floor = hits
            .line
            .map(|h| (h.point[1], h.triangle.flags(), h.index as u32));
        let mut push = crate::terrain::Push::default();
        for hit in hits.list {
            if radius > hit.distance && hit.triangle.flags() & 0x840000 != 0 {
                let normal = hit.triangle.face_normal();
                let overlap = radius - hit.distance;
                push.add(normal.x * overlap, normal.z * overlap);
            }
        }
        RevivalSpace { floor, push }
    }
}
