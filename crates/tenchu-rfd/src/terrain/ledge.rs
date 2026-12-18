//! Ledge detection uses the first three corners. A steep cell also
//! needs a clear neighboring cell in the direction of approach.
use super::{Terrain, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

pub(crate) struct Lip {
    pub edge: Vec3,
    pub heading: f32,
    pub material: u8,
}

struct LedgeCell {
    edge: Vec3,
    sides: u8,
}

impl Terrain {
    fn ledge_cell(&self, p: Vec3, height: f32) -> LedgeCell {
        let mut edge = p;
        let mut sides = 0;
        if let Some(cell) = self.cell(p) {
            let [a, b, c, _] = cell.corners();
            edge.y = a.y.min(b.y).min(c.y);
            let x = a.y - b.y;
            let z = a.y - c.y;
            if x > height {
                sides |= 1;
                edge.x = a.x;
            } else if x < -height {
                sides |= 2;
                edge.x = b.x;
            }
            if z > height {
                sides |= 4;
                edge.z = a.z;
            } else if z < -height {
                sides |= 8;
                edge.z = c.z;
            }
        }
        LedgeCell { edge, sides }
    }

    pub(crate) fn lip(
        &self,
        p: &mut Vec3,
        origin_y: f32,
        axis: usize,
        mut travel: f32,
        spacing: f32,
    ) -> Option<Lip> {
        if travel == 0. || !travel.is_finite() || spacing <= 0. {
            return None;
        }
        let limit = p[axis] + travel;
        let positive = travel > 0.;
        let (side, mask, heading) = match (axis, positive) {
            (0, true) => (1, 3, -FRAC_PI_2),
            (0, false) => (2, 3, FRAC_PI_2),
            (_, true) => (8, 12, PI),
            (_, false) => (4, 12, 0.),
        };
        loop {
            let cell = self.ledge_cell(*p, 200.);
            if cell.sides & side != 0 {
                let mut edge = cell.edge;
                let within = if positive {
                    limit >= edge[axis]
                } else {
                    edge[axis] >= limit
                };
                if within && edge.y > origin_y && p.y > edge.y {
                    let mut neighbor = *p;
                    neighbor[axis] += if positive { spacing } else { -spacing };
                    if self.ledge_cell(neighbor, 20.).sides & mask != 0 {
                        return None;
                    }
                    edge[2 - axis] = p[2 - axis];
                    let landing =
                        edge - Vec3::new(heading.sin(), 0., heading.cos()) * (spacing + 10.);
                    let (floor, material) = self.height(landing, true);
                    if (edge.y - floor).abs() > 60. {
                        return None;
                    }
                    return Some(Lip {
                        edge,
                        heading,
                        material: material.unwrap_or(0),
                    });
                }
            } else if cell.sides != 0 {
                return None;
            }
            if positive {
                if travel <= 0. {
                    break;
                }
                p[axis] += travel.min(spacing);
                travel -= spacing;
            } else {
                if travel >= 0. {
                    break;
                }
                p[axis] += travel.max(-spacing);
                travel += spacing;
            }
        }
        None
    }
}
