use super::{Cell, Terrain, Vec3, grid::limits, normalize, project_height};

pub(super) const SLOPE: f32 = 1.72;

pub(super) fn plane([a, b, c, d]: [Vec3; 4], rise: f32) -> [usize; 3] {
    let isolated = |x: f32, y: f32, z: f32| (x - y).abs() > rise && (z - y).abs() > rise;
    if isolated(a.y, b.y, d.y) {
        [1, 0, 3]
    } else if isolated(a.y, c.y, d.y) {
        [2, 0, 3]
    } else if isolated(b.y, d.y, c.y) {
        [3, 1, 2]
    } else {
        [0, 1, 2]
    }
}

impl Cell<'_> {
    pub(super) fn contact(&self, point: Vec3, spacing: f32) -> (f32, Option<Vec3>) {
        let corners = self.corners();
        let (lo, hi) = limits(corners);
        let rise = -spacing * -SLOPE;
        let steep = point.y >= lo && -rise.max(60.0) > lo - hi;
        let [i, j, k] = if steep {
            plane(corners, rise)
        } else {
            [0, 1, 2]
        };
        let (a, b, c) = (corners[i], corners[j], corners[k]);
        let normal = steep.then(|| {
            let n = (a - b).cross(c - b);
            normalize(if n.y > 0.0 { -n } else { n })
        });
        (project_height(point, a, b, c).clamp(lo, hi), normal)
    }

    pub(super) fn edges(&self, point: Vec3, spacing: f32, axes: u32) -> Option<(u32, Vec3, Vec3)> {
        let corners = self.corners();
        if limits(corners).0 > point.y {
            return None;
        }
        let [a, b, c, d] = corners;
        let mut crossing = point;
        let mut direction = Vec3::ZERO;
        let mut result = 0;
        for (bit, axis, pairs, sign) in [
            (1, 0, [(a, b), (c, d)], 1.0),
            (2, 2, [(a, c), (b, d)], -1.0),
        ] {
            if axes & bit == 0 {
                continue;
            }
            for reverse in [false, true] {
                let [(u, v), (w, x)] = if reverse {
                    pairs.map(|(f, t)| (t, f))
                } else {
                    pairs
                };
                let (rise, base) = if u.y - v.y > w.y - x.y {
                    (w.y - x.y, x)
                } else {
                    (u.y - v.y, v)
                };
                if rise / spacing <= -SLOPE {
                    let dir = if reverse { -sign } else { sign };
                    let relative = point.y - base.y;
                    let offset = if dir > 0.0 {
                        -spacing * relative
                    } else {
                        relative * spacing
                    };
                    let edge = offset / rise + base[axis];
                    crossing[axis] = edge;
                    direction[axis] = dir;
                    result |= bit;
                    if (dir > 0.0 && edge >= point[axis]) || (dir < 0.0 && point[axis] >= edge) {
                        result |= bit << 2;
                    }
                    break;
                }
            }
        }
        (result != 0).then(|| (result, crossing, normalize(direction)))
    }
}

impl Terrain {
    pub(crate) fn item_edges(&self, point: Vec3, spacing: f32) -> Option<(u32, Vec3, Vec3)> {
        self.cell(point)?.edges(point, spacing, 3)
    }

    pub(crate) fn item_floor(&self, point: Vec3, spacing: f32) -> Option<f32> {
        let cell = self.cell(point)?;
        let (lo, hi) = limits(cell.corners());
        if lo > point.y || (lo - hi) / spacing < -SLOPE {
            return None;
        }
        let y = cell.height(false).0;
        (point.y >= y).then_some(y)
    }
}
