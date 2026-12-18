use super::{Cell, Terrain, Vec3, indices, normalize};

const STEP: f32 = 20.0;

#[derive(Default)]
pub(crate) struct Line {
    pub result: u32,
    pub point: Option<Vec3>,
    pub normal: Option<Vec3>,
}

struct Segment {
    start: Vec3,
    direction: Vec3,
    min: Vec3,
    max: Vec3,
    diagonal: bool,
}

pub(super) fn limits([a, b, c, d]: [Vec3; 4]) -> (f32, f32) {
    (
        a.y.min(b.y).min(c.y).min(d.y),
        a.y.max(b.y).max(c.y).max(d.y),
    )
}

fn split_bc([a, b, c, d]: [Vec3; 4]) -> bool {
    (b.y > a.y && c.y > a.y) || (b.y > d.y && c.y > d.y)
}

impl Segment {
    fn faces(&self, corners: [Vec3; 4], output: &mut Line) -> bool {
        let [a, b, c, d] = corners;
        let left = a.x - STEP;
        let right = b.x + STEP;
        let front = c.z - STEP;
        let back = a.z + STEP;
        let bc = !self.diagonal || split_bc(corners);
        let ([a, b, c, d], side) = if bc {
            (corners, Vec3::new(-1.0, 0.0, 1.0))
        } else {
            ([b, d, a, c], Vec3::new(1.0, 0.0, 1.0))
        };
        for (x, y, origin, edge) in [(a, c, a, side), (c, d, b, -side)] {
            let normal = normalize((x - b).cross(y - b));
            output.normal = Some(normal);
            let facing = self.direction.dot(normal);
            if facing > 0.0 {
                continue;
            }
            let plane = -normal.dot(origin);
            let numerator = -(normal.dot(self.start) + plane);
            let distance = numerator / normal.dot(self.direction);
            let hit = self.direction * distance + self.start;
            if hit.x > left
                && hit.x < right
                && hit.z > front
                && hit.z < back
                && (hit - b).dot(edge) >= 0.0
            {
                // Once the first half accepts a crossing the second half
                // is skipped, even when the crossing is beyond the segment.
                if hit.cmpge(self.min).all() && hit.cmple(self.max).all() {
                    output.point = Some(hit);
                    output.result = 1;
                    return true;
                }
                break;
            }
        }
        false
    }
}

impl Terrain {
    #[cfg(feature = "gpu")]
    pub(crate) fn surfaces(&self, centers: &[Vec3], mut draw: impl FnMut([Vec3; 3], bool, u8)) {
        // Use the active floor at this altitude, including map seams. Only
        // expand the part of each height grid near the inspection camera.
        for (i, &focus) in centers.iter().enumerate() {
            for map in self.maps.iter().flatten() {
                let [cx, cz] = indices(map, focus);
                let [width, depth] = map.dimensions;
                let step = map.cell_size;
                let reach = (3000. / step).ceil() as i32;
                for z in
                    cz.saturating_sub(reach).max(0)..=cz.saturating_add(reach).min(depth as i32 - 1)
                {
                    for x in cx.saturating_sub(reach).max(0)
                        ..=cx.saturating_add(reach).min(width as i32 - 1)
                    {
                        let center = Vec3::new(
                            map.origin[0] + (x as f32 + 0.5) * step,
                            focus.y,
                            map.origin[1] - (z as f32 + 0.5) * step,
                        );
                        if !self.map(center).is_some_and(|m| std::ptr::eq(m, map)) {
                            continue;
                        }
                        if centers[..i].iter().any(|&prior| {
                            let [px, pz] = indices(map, prior);
                            x.abs_diff(px) <= reach as u32
                                && z.abs_diff(pz) <= reach as u32
                                && self
                                    .map(center.with_y(prior.y))
                                    .is_some_and(|m| std::ptr::eq(m, map))
                        }) {
                            continue;
                        }
                        let cell = Cell::new(map, center, [x, z]).unwrap();
                        let material = map.materials[cell.third()];
                        let corners = cell.corners();
                        let (low, high) = limits(corners);
                        if low == 1.0 && high == 1.0 {
                            continue;
                        }
                        let steep = high - low > (super::contact::SLOPE * step).max(60.);
                        let [a, b, c, d] = corners;
                        if split_bc(corners) {
                            draw([a, b, c], steep, material);
                            draw([c, b, d], steep, material);
                        } else {
                            draw([b, d, a], steep, material);
                            draw([a, d, c], steep, material);
                        }
                    }
                }
            }
        }
    }
    pub(crate) fn line(&self, start: Vec3, end: Vec3, diagonal: bool) -> Line {
        let direction = normalize(end - start);
        let segment = Segment {
            start,
            direction,
            min: end.min(start),
            max: end.max(start),
            diagonal,
        };
        let mut remaining = (end - start).length() + STEP;
        let step = direction * STEP;
        let mut sample = start;
        let mut out = Line::default();
        while remaining > 0.0 {
            let Some(cell) = self.cell(sample) else {
                out.point = Some(sample);
                out.normal = Some(-direction);
                out.result = 2;
                break;
            };
            let corners = cell.corners();
            let (low, high) = limits(corners);
            if low <= sample.y + step.y.abs()
                && sample.y - step.y.abs() <= high
                && segment.faces(corners, &mut out)
            {
                break;
            }
            sample += step;
            remaining -= STEP;
        }
        out
    }

    pub(crate) fn radius(&self, mut center: Vec3, radius: f32) -> Option<Vec3> {
        let mut min = center - Vec3::splat(radius);
        let mut max = center + Vec3::splat(radius);
        let steps = ((radius * 2.0 / STEP) as i32).max(1) + 1;
        let mut last = [-1, -1];
        let mut previous = -1;
        let mut column = -1;
        let mut touched = false;
        let mut sample = min;
        for i in 0..steps {
            for j in 0..steps {
                sample.x = i as f32 * STEP + min.x;
                sample.z = j as f32 * STEP + min.z;
                let Some(map) = self.map(sample) else {
                    continue;
                };
                let index = indices(map, sample);
                column = index[0];
                if column == previous {
                    break;
                }
                if last == index {
                    continue;
                }
                last = index;
                let Some(cell) = Cell::new(map, sample, index) else {
                    continue;
                };
                let corners = cell.corners();
                let (low, high) = limits(corners);
                if low > max.y || min.y > high {
                    continue;
                }
                let [a, b, c, _] = corners;
                let normal = normalize((a - b).cross(c - b));
                if normal.dot(center - a) > -10.0 {
                    let plane = -normal.dot(a);
                    let distance = (normal.dot(center) + plane) / normal.length_squared();
                    if distance < radius {
                        let displacement = normal * (radius - distance);
                        center += displacement;
                        min += displacement;
                        max += displacement;
                        touched = true;
                    }
                }
            }
            previous = column;
        }
        touched.then_some(center)
    }
}
