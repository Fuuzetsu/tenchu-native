//! Rectangular and strip-shaped regions used to switch character lighting.
use crate::terrain::{normalize, plane_height};
use glam::Vec3;
use tenchu_assets::darkness::lighting::{Patch, Patches};

fn edge(p: Vec3, a: Vec3, b: Vec3) -> i8 {
    let (u, v) = (p - a, p - b);
    let y = normalize(Vec3::new(0., u.z * v.x - u.x * v.z, 0.)).y;
    i8::from(y > 0.) - i8::from(y < 0.)
}

pub(super) fn triangle(area: &Patch, point: Vec3) -> u32 {
    if point.y < area.min_y as f32 || point.y > area.max_y as f32 {
        return 0;
    }
    let [a, b, c, d] = area.corners.map(Vec3::from);
    // The second triangle reuses the same directed diagonal.
    let shared = edge(point, b, c);
    if edge(point, a, b) == shared && edge(point, c, a) == shared {
        1
    } else if edge(point, c, d) == shared && edge(point, d, b) == shared {
        2
    } else {
        0
    }
}

pub(super) fn sloped(area: &Patch, point: Vec3) -> bool {
    let [a, b, c, d] = area.corners.map(Vec3::from);
    match triangle(area, point) {
        1 => plane_height(point, a, b, c),
        2 => plane_height(point, b, c, d),
        _ => None,
    }
    .is_some_and(|height| point.y >= height)
}

pub(super) fn rect(area: &Patch, p: Vec3) -> bool {
    (area.min_y as f32..=area.max_y as f32).contains(&p.y)
        && (area.corners[0][0]..=area.corners[1][0]).contains(&p.x)
        && (area.corners[3][2]..=area.corners[0][2]).contains(&p.z)
}

pub(super) fn alternate(
    patches: &Patches,
    stage: usize,
    p: Vec3,
    layer: i32,
    mission: u32,
    mut area: impl FnMut(usize) -> i8,
) -> u32 {
    if stage == 3 && p.x > 10500. {
        return 4;
    }
    let areas = patches.stage(stage);
    let rectangle = |i: usize| areas.get(i).is_some_and(|a| rect(a, p));
    let strip = |i: usize| areas.get(i).is_some_and(|a| triangle(a, p) != 0);
    let slope = |i: usize| areas.get(i).is_some_and(|a| sloped(a, p));
    let room = match stage {
        0 | 4 | 17 => area(2),
        1 | 5 | 6 => area(3),
        2 | 3 => area(4),
        7 => area((layer + 4) as usize),
        26 => return u32::from((0..7).any(rectangle) || (7..9).any(strip)),
        _ => return 0,
    };
    let first = (i32::from(room) - 1) as usize;
    let inside = match stage {
        0 => match room {
            1 | 2 => rectangle(0) || rectangle(1),
            3 | 4 => rectangle(2) || rectangle(3),
            5..=7 => rectangle(first),
            _ => false,
        },
        1 => match room {
            1 | 15 => rectangle(0) || strip(14),
            4 | 5 => rectangle(3) || rectangle(4),
            36 | 37 => strip(35) || rectangle(36),
            12 | 13 => rectangle(11) || rectangle(12),
            16 | 17 => strip(15) || strip(16),
            21..=23 | 25 => rectangle(20) || rectangle(21) || strip(22) || strip(24),
            26 | 27 => rectangle(25) || rectangle(26),
            34 | 35 => strip(33) || strip(34),
            18..=20 => strip(17) || strip(18) || rectangle(19),
            33 => strip(first),
            _ if mission & 2 != 0 => p.x >= 20000. && rectangle(10),
            _ => rectangle(first),
        },
        2 | 4 | 6 => room == 1 && rectangle(0),
        3 => match room {
            1..=3 => {
                let [x0, x1, y, z1, z0] = patches.raised[first];
                p.y >= y && (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.z)
            }
            4 => return 2,
            5 if p.y > -880. => return 3,
            6 => slope(0) || slope(1),
            7 => return triangle(&areas[2], p),
            8 => strip(3) || slope(4) || slope(5),
            9 => rectangle(6),
            10 => rectangle(7) || slope(8) || slope(9),
            _ => false,
        },
        5 => match room {
            -1 | 0 => false,
            4 => strip(first),
            1 | 2 | 8 | 9 | 20 | 21 => (first..first + 2).any(rectangle),
            10..=12 => (first..first + 3).any(rectangle),
            14..=17 => (first..first + 4).any(rectangle),
            _ => rectangle(first),
        },
        7 | 17 => room > 0 && rectangle(first),
        _ => false,
    };
    u32::from(inside)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangular_bounds_include_the_strip_seam_while_edge_signs_reject_it() {
        let patch = Patch {
            min_y: -200,
            max_y: 0,
            corners: [
                [0., -200., 0.],
                [100., -200., 0.],
                [0., -100., -100.],
                [100., -100., -100.],
            ],
        };
        let seam = Vec3::new(50., -150., -50.);
        assert!(rect(&patch, seam));
        assert_eq!(triangle(&patch, seam), 0);
        assert_eq!(triangle(&patch, Vec3::new(20., -150., -20.)), 1);
        assert_eq!(triangle(&patch, Vec3::new(80., -150., -80.)), 2);
        assert!(sloped(&patch, Vec3::new(20., -180., -20.)));
        assert!(!sloped(&patch, Vec3::new(20., -181., -20.)));
    }

    #[test]
    fn stage_three_lighting_codes_retain_height_and_east_wing_overrides() {
        let patches = Patches::default();
        let select = |x, y, room| alternate(&patches, 3, Vec3::new(x, y, 0.), 0, 0, |_| room);
        assert_eq!(select(10500., -880., 5), 0);
        assert_eq!(select(10500., -879., 5), 3);
        assert_eq!(select(10500., 100., 4), 2);
        assert_eq!(select(10501., 100., 4), 4);
    }
}
