//! Wall checks have three distinct cutoffs. A shoulder can reach ground at
//! exactly its own height, a step needs an obstruction above it, and the
//! diagonal surface probe requires a full 170 units of relief.
use super::{Terrain, Vec3, contact::SLOPE, grid::limits};

fn samples(start: Vec3, step: Vec3, distance: f32, spacing: f32) -> impl Iterator<Item = Vec3> {
    let mut point = start;
    let count = distance / spacing;
    let last = if count.is_finite() { count as i32 } else { -1 };
    (0..=last).map(move |_| {
        let p = point;
        point += step;
        p
    })
}

impl Terrain {
    pub(crate) fn unsafe_footing(&self, point: Vec3) -> bool {
        let Some(cell) = self.cell(point) else {
            return false;
        };
        let (min, max) = limits(cell.corners());
        point.y - min < -120. || (min - max < -60. && min - point.y > -60.)
    }

    pub(crate) fn reaches(
        &self,
        start: Vec3,
        direction: Vec3,
        distance: f32,
        spacing: f32,
    ) -> bool {
        samples(start, direction * spacing, distance, spacing)
            .any(|p| p.y >= self.height(p, false).0)
    }

    pub(crate) fn crosses_wall(
        &self,
        start: Vec3,
        direction: Vec3,
        distance: f32,
        spacing: f32,
    ) -> bool {
        let limit = -(-spacing * -SLOPE).max(60.);
        samples(start, direction * spacing, distance, spacing).any(|p| {
            self.cell(p).is_some_and(|cell| {
                let (lo, hi) = limits(cell.corners());
                p.y >= lo && limit > lo - hi
            })
        })
    }

    pub(crate) fn wall_distance(
        &self,
        start: Vec3,
        direction: Vec3,
        distance: f32,
        spacing: f32,
    ) -> Option<f32> {
        let mut travel = 0.;
        for p in samples(start, direction * spacing, distance, spacing) {
            let height = self.cell(p).map_or(1., |cell| cell.contact(p, spacing).0);
            if p.y > height {
                // Already inside the wall returns a negative distance.
                return Some(travel - spacing);
            }
            travel += spacing;
        }
        None
    }

    pub(crate) fn diagonal_wall(&self, start: Vec3, delta: Vec3) -> Option<(Vec3, Vec3)> {
        let line = self.line(start, start + delta, true);
        if line.result != 1 {
            return None;
        }
        let point = line.point?;
        let (lo, hi) = limits(self.cell(point)?.corners());
        (lo - hi < -170.).then_some((point, line.normal?))
    }

    pub(crate) fn find_wall(
        &self,
        start: Vec3,
        direction: Vec3,
        distance: f32,
        spacing: f32,
    ) -> Option<(Vec3, Vec3)> {
        let half = spacing * 0.5;
        let mut previous = [-1, -1];
        for p in samples(start, direction * half, distance, half) {
            // The cache is keyed by truncated world coordinates, even
            // when the active grid has a different origin.
            let current = [(p.x / spacing) as i32, (p.z / spacing) as i32];
            if current == previous {
                continue;
            }
            previous = current;
            let cell = self.cell(p)?;
            let Some(normal) = cell.contact(p, spacing).1 else {
                continue;
            };
            let [a, b, _, d] = cell.corners();
            // Project from corner zero even when the chosen plane omits it.
            let depth = normal.dot(a - start);
            if depth <= 10. {
                let offset = normal * depth;
                let point = start + offset;
                if point.x >= a.x - 20.
                    && point.x <= b.x + 20.
                    && point.z >= d.z - 20.
                    && point.z <= a.z + 20.
                    && distance * distance > offset.x * offset.x + offset.z * offset.z
                {
                    return Some((point, normal));
                }
            }
        }
        None
    }
}
