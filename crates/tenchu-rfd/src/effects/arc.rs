use super::{Point, View, impact::add, tag};
use crate::math;
use bytemuck::cast_slice;
type Vector = [f32; 4];

pub(super) fn difference(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i] - b[i])
}

pub(super) fn orient(center: &mut Vector, offset: Vector, rotation: Vector) -> Vector {
    center[3] = 0.;
    let [x, y, z, _] = rotation;
    let [a, b, c] = [x, y, z].map(|v| (v * 10000.).trunc() != 0.);
    let mut p = offset;
    p[3] = 1.;
    if !a || b || c {
        p = math::transform(&math::rotation_x(z.atan2(y)), p);
    }
    if !c || b || a {
        p = math::transform(&math::rotation_z(-x.atan2(y)), p);
    }
    add(p, *center)
}

pub(super) fn segments(view: &mut View, points: &[Vector; 8], width: &[f32; 8], rgb: u32) {
    let start = view.header(0., tag::QUADS_ADD, Some(6), math::IDENTITY);
    for j in 0..7 {
        let quad = [0, 1, 3, 2].map(|i| {
            let k = j + i / 2;
            let [x, y, z, _] = points[k];
            let alpha = (8 - k as u32) * 10;
            Point {
                position: [x, -y + [-width[k], width[k]][i % 2], z],
                color: (alpha << 24) | rgb,
                uv: [[64.5, 95.5][i % 2] / 256., [144.5, 159.5][i / 2] / 256.],
            }
        });
        view.words.extend_from_slice(cast_slice(&quad));
    }
    view.words.push(7);
    view.words[start] = (view.words.len() - start) as u32;
}
