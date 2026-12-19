use super::*;
use crate::effects::{Point, tag};
use bytemuck::cast_slice;

impl Shell {
    pub(super) fn draw(&mut self, view: &mut View, outer: bool, center: Vector, eye: Vector) {
        let axis = directed(difference(eye, center), self.radius * 0.25);
        let mut point = center;
        for p in &mut self.center {
            point = add(point, axis);
            *p = point;
        }
        let color = (u32::from(self.alpha) << 24) | if outer { 0x6e80b2 } else { 0 };
        let material = if outer {
            Material::Add(6)
        } else {
            Material::Alpha(6)
        };
        for (point, r) in
            std::iter::once((center, self.radius)).chain(self.center.into_iter().zip(self.size))
        {
            let vertices = std::array::from_fn(|i| Vertex {
                x: [-r, r][i % 2],
                y: [-r, r][i / 2],
                u: [0.5, 31.5][i % 2] / 256.,
                v: [128.5, 159.5][i / 2] / 256.,
            });
            view.billboard(Vec3::from_slice(&point), vertices, color, material);
        }
    }
}

pub(in crate::effects) fn segments(
    view: &mut View,
    points: &[Vector; 8],
    width: &[f32; 8],
    rgb: u32,
) {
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

fn sparks(view: &mut View, points: &[Vector; 8]) {
    let mut center = Vec3::ZERO;
    for [x, y, z, _] in *points {
        center += Vec3::new(x, -y, z);
    }
    center /= 8.;
    let mut world = view.world;
    world[3] = center.extend(1.).to_array();
    let start = view.header(0., tag::QUADS_ADD, Some(6), world);
    for [x, y, z, _] in *points {
        let [dx, dy, dz] = (Vec3::new(x, -y, z) - center).to_array();
        let quad = [0, 1, 3, 2].map(|i| Point {
            position: [dx + [-10., 10.][i % 2], dy + [-10., 10.][i / 2], dz],
            color: 0x04788a80,
            uv: [[224.5, 255.5][i % 2] / 256., [64.5, 95.5][i / 2] / 256.],
        });
        view.words.extend_from_slice(cast_slice(&quad));
    }
    view.words.push(8);
    view.words[start] = (view.words.len() - start) as u32;
}

impl Arcs {
    pub(super) fn draw(&self, view: &mut View) {
        for i in 0..4 {
            if self.phase[i] != 0 {
                segments(view, &self.point[i], &self.width[i], 0x6280b2);
            }
        }
        for i in 0..4 {
            if self.phase[i] != 0 && self.life[i] != 0 {
                sparks(view, &self.point[i]);
            }
        }
    }
}
