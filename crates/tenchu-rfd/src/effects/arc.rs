use super::scatter;
use super::{Point, View, impact::add, tag};
use crate::math;
use crate::random::Random;
use bytemuck::{Pod, Zeroable, cast_slice};
use glam::Vec3;
use std::f32::consts::TAU;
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

pub(super) fn sparks(view: &mut View, points: &[Vector; 8], radius: f32, color: u32) {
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
            position: [
                dx + [-radius, radius][i % 2],
                dy + [-radius, radius][i / 2],
                dz,
            ],
            color,
            uv: [[224.5, 255.5][i % 2] / 256., [64.5, 95.5][i / 2] / 256.],
        });
        view.words.extend_from_slice(cast_slice(&quad));
    }
    view.words.push(8);
    view.words[start] = (view.words.len() - start) as u32;
}

pub(super) fn horizontal(
    view: &mut View,
    points: &[Vector; 8],
    width: &[f32; 8],
    delay: i16,
    rgb: u32,
) {
    let start = view.header(0., tag::QUADS_ADD, Some(6), math::IDENTITY);
    for j in 0..7 {
        let quad = [0, 1, 3, 2].map(|i| {
            let k = j + i / 2;
            let [x, y, z, _] = points[k];
            let alpha = if delay != 0 {
                (delay - i as i16 / 2) as u32 * 5
            } else {
                (8 - k as u32) * 10
            };
            Point {
                position: [x + [-width[k], width[k]][i % 2], -y, z],
                color: (alpha << 24) | rgb,
                uv: [[64.5, 95.5][i % 2] / 256., [144.5, 159.5][i / 2] / 256.],
            }
        });
        view.words.extend_from_slice(cast_slice(&quad));
    }
    view.words.push(7);
    view.words[start] = (view.words.len() - start) as u32;
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Loops {
    points: [[Vector; 8]; 3],
    life: [i16; 3],
    phase: [i16; 3],
    delay: [i16; 3],
    pad: i16,
}

impl Loops {
    pub(super) fn advance(
        &mut self,
        rng: &mut Random,
        center: &mut Vector,
        previous: Vector,
        radius: f32,
    ) {
        for i in 0..3 {
            if self.phase[i] == 0 {
                if self.delay[i] != 0 {
                    self.delay[i] -= 1;
                    continue;
                }
                let normal = scatter(rng, TAU);
                let mut heading = (rng.unit() - 0.5) * TAU;
                let advance = rng.unit() * 0.2 + 0.2;
                for p in &mut self.points[i] {
                    let mut corner = *center;
                    corner[0] += heading.sin() * radius;
                    corner[2] += heading.cos() * radius;
                    let offset = difference(corner, *center);
                    *p = orient(center, offset, normal);
                    heading = math::wrap(heading + advance);
                }
                self.life[i] = rng.below(5) as i16 + 2;
                self.phase[i] = 1;
            } else {
                let delta = difference(*center, previous);
                for p in &mut self.points[i] {
                    *p = add(add(*p, scatter(rng, 5.)), delta);
                }
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else {
                    self.phase[i] = 0;
                    self.delay[i] = rng.below(60) as i16;
                }
            }
        }
    }

    pub(super) fn draw(&self, view: &mut View, line: u32, glint: u32) {
        let visible = |i: usize| self.phase[i] != 0 && self.life[i] != 0;
        for i in (0..3).filter(|&i| visible(i)) {
            let start = view.solid_header(tag::LINES_ADD, 0.);
            for j in 0..7 {
                for k in [j, j + 1] {
                    let [x, y, z, _] = self.points[i][k];
                    let alpha = (8 - k as u32) * 14;
                    view.words.extend([
                        x.to_bits(),
                        (-y).to_bits(),
                        z.to_bits(),
                        (alpha << 24) | line,
                    ]);
                }
            }
            view.words.push(7);
            view.words[start] = (view.words.len() - start) as u32;
        }
        for i in (0..3).filter(|&i| visible(i)) {
            sparks(view, &self.points[i], 16., glint);
        }
    }
}
