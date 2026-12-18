//! Project an approach line onto the first side of the triangle bounds
//! in reach. The order of the four side tests decides corner ties.
use crate::{collision::LedgeFace, terrain::normalize};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy)]
struct Span {
    min: Vec3,
    max: Vec3,
}

impl Span {
    fn bounds([a, b, c]: [Vec3; 3], axis: usize) -> Self {
        let (mut min, mut max) = (a, a);
        for v in [b, c] {
            if v[axis] < min[axis] {
                min = v;
            } else if v[axis] > max[axis] {
                max = v;
            }
        }
        Self { min, max }
    }
}

pub(super) struct Edge {
    pub point: Vec3,
    pub angle: f32,
    pub axial: bool,
    pub small: bool,
}

pub(super) fn edge(face: &LedgeFace, position: Vec3, yaw: f32) -> Option<Edge> {
    let x = Span::bounds(face.vertices, 0);
    let z = Span::bounds(face.vertices, 2);
    let top = Span::bounds(face.vertices, 1).min.y;
    let point = face.point;
    let reach = Vec3::new(
        point.x - (position.x + yaw.sin() * 100.),
        0.,
        point.z - (position.z + yaw.cos() * 100.),
    );
    let slope = if reach.x == 0. { 0. } else { reach.z / reach.x };
    let intercept = point.z - slope * point.x;
    let start = normalize(reach) * -40. + position;
    let low = start.min(point);
    let high = start.max(point);
    for (axis, side, along, angle) in [
        (2, z.min, x, PI),
        (2, z.max, x, 0.),
        (0, x.min, z, -FRAC_PI_2),
        (0, x.max, z, FRAC_PI_2),
    ] {
        if side[axis] < low[axis] || side[axis] > high[axis] {
            continue;
        }
        let other = 2 - axis;
        let at = if axis == 0 {
            slope * side.x + intercept
        } else if slope != 0. {
            (side.z - intercept) / slope
        } else {
            point.x
        };
        let (a, b) = (along.min[other], along.max[other]);
        if !(at >= a && at <= b) {
            return None;
        }
        let mut edge = side;
        edge[other] = at;
        let axial = face.normal[axis].abs() >= 0.1;
        if !axial {
            edge.y = if b != a {
                (at - a) * (along.max.y - along.min.y) / (b - a) + along.min.y
            } else {
                along.min.y
            };
        } else if face.normal.y > -0.97 && edge.y == top {
            return None;
        }
        return Some(Edge {
            point: edge,
            angle,
            axial,
            small: x.max.x - x.min.x <= 25. || z.max.z - z.min.z <= 25.,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_face_interpolates_the_edge_and_uses_the_z_side_first() {
        let mut face = LedgeFace {
            vertices: [Vec3::ZERO, Vec3::new(80., 8., 0.), Vec3::new(0., 0., 20.)],
            normal: -Vec3::Y,
            point: Vec3::new(40., 4., 1.),
            flags: 0x20000,
        };
        let start = Vec3::new(40., 50., -30.);
        let lip = edge(&face, start, PI).unwrap();
        assert_eq!(lip.angle, PI);
        assert!((lip.point.y - 4.).abs() < 0.001);
        assert!(!lip.axial && lip.small);
        face.normal = Vec3::new(0., -0.8, 0.6);
        assert!(edge(&face, start, PI).is_none());
    }
}
