use super::scatter;
use super::{Point, View, impact::add, tag};
use crate::math;
use crate::random::Random;
use bytemuck::{Pod, Zeroable, cast_slice};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;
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

pub(super) fn orbit(rng: &mut Random, center: &mut Vector, radius: f32, points: &mut [Vector]) {
    let normal = scatter(rng, TAU);
    let mut heading = (rng.unit() - 0.5) * TAU;
    let advance = rng.unit() * 0.2 + 0.2;
    for p in points {
        let mut corner = *center;
        corner[0] += heading.sin() * radius;
        corner[2] += heading.cos() * radius;
        let offset = difference(corner, *center);
        *p = orient(center, offset, normal);
        heading = math::wrap(heading + advance);
    }
}

pub(super) fn segments(view: &mut View, points: &[Vector; 8], width: &[f32; 8], rgb: u32) {
    strip(view, points, width, 0, rgb, 6, Stroke::Vertical);
}

pub(super) fn sparks(view: &mut View, points: &[Vector; 8], radius: f32, color: u32) {
    glints(view, points, radius, color, [224.5, 64.5], Stroke::Vertical);
}

fn quad_center(quad: &[Point; 4]) -> Vector {
    let [a, b, d, c] = quad.map(|v| Vec3::from_array(v.position));
    ((a + b + c + d) * 0.25).extend(1.).to_array()
}

pub(super) fn glints(
    view: &mut View,
    points: &[Vector],
    radius: f32,
    color: u32,
    [u, v]: [f32; 2],
    stroke: Stroke,
) {
    let mut center = Vec3::ZERO;
    for &[x, y, z, _] in points {
        center += Vec3::new(x, -y, z);
    }
    center *= 1. / points.len() as f32;
    let mut world = view.world;
    world[3] = center.extend(1.).to_array();
    let start = view.header(0., stroke.batch(), Some(6), world);
    let mut drawn = 0;
    for &[x, y, z, _] in points {
        let [dx, dy, dz] = (Vec3::new(x, -y, z) - center).to_array();
        let quad = [0, 1, 3, 2].map(|i| Point {
            position: [
                dx + [-radius, radius][i % 2],
                dy + [-radius, radius][i / 2],
                dz,
            ],
            color,
            uv: [[u, u + 31.][i % 2] / 256., [v, v + 31.][i / 2] / 256.],
        });
        if stroke == Stroke::Portal {
            // The projected test point becomes the next billboard's origin, even after rejection.
            let p = math::transform(&view.camera, math::transform(&world, quad_center(&quad)));
            center = Vec3::from_slice(&p);
            if view.reject(p) {
                continue;
            }
        }
        drawn += 1;
        view.words.extend_from_slice(cast_slice(&quad));
    }
    view.words.push(drawn);
    view.words[start] = (view.words.len() - start) as u32;
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Stroke {
    Vertical,
    Horizontal,
    Portal,
    Ray(bool),
    Bolt(bool),
}
impl Stroke {
    fn batch(self) -> u32 {
        if matches!(self, Self::Ray(true) | Self::Bolt(true)) {
            tag::QUADS_SUB
        } else {
            tag::QUADS_ADD
        }
    }
}

pub(super) fn strip(
    view: &mut View,
    points: &[Vector],
    width: &[f32],
    delay: i16,
    rgb: u32,
    texture: u32,
    stroke: Stroke,
) {
    let start = view.header(0., stroke.batch(), Some(texture), math::IDENTITY);
    let mut drawn = 0;
    for j in 0..points.len() - 1 {
        let quad = [0, 1, 3, 2].map(|i| {
            let k = j + i / 2;
            let [x, y, z, _] = points[k];
            let alpha = if delay != 0 {
                (delay - i as i16 / 2) as u32 * 5
            } else {
                (points.len() - k) as u32
                    * if stroke == Stroke::Portal {
                        40
                    } else if points.len() == 18 || matches!(stroke, Stroke::Bolt(_)) {
                        20
                    } else {
                        10
                    }
            };
            Point {
                position: if stroke != Stroke::Vertical {
                    [x + [-width[k], width[k]][i % 2], -y, z]
                } else {
                    [x, -y + [-width[k], width[k]][i % 2], z]
                },
                color: (alpha << 24) | rgb,
                uv: [[64.5, 95.5][i % 2] / 256., [144.5, 159.5][i / 2] / 256.],
            }
        });
        if stroke == Stroke::Portal && view.test_point(quad_center(&quad)).1 {
            continue;
        }
        drawn += 1;
        view.words.extend_from_slice(cast_slice(&quad));
    }
    view.words.push(drawn);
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
    pub(super) fn swap_timers(&mut self) {
        std::mem::swap(&mut self.phase, &mut self.delay);
    }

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
                orbit(rng, center, radius, &mut self.points[i]);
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

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Discharge {
    points: [[Vector; 8]; 20],
    offset: [Vector; 20],
    widths: [[f32; 8]; 20],
    lives: [i16; 20],
    delay: [i16; 20],
    phases: [i16; 20],
}

pub(super) fn scale(mut delta: Vector, factor: f32) -> Vector {
    for v in &mut delta[..3] {
        *v *= factor;
    }
    delta
}

impl Discharge {
    pub(super) fn advance(
        &mut self,
        rng: &mut Random,
        center: Vector,
        endpoint: impl Fn(bool) -> Result<(Vector, f32)>,
    ) -> Result<()> {
        // The second bank consumes random numbers even while hidden.
        for i in 0..20 {
            if self.phases[i] == 0 {
                if self.delay[i] != 0 {
                    self.delay[i] -= 1;
                    continue;
                }
                let (point, amount) = endpoint(i >= 10)?;
                let width = if i < 10 { 16. } else { 30. };
                let delta = scale(difference(point, center), amount);
                self.offset[i] = add(scatter(rng, width), delta);
                let points = &mut self.points[i];
                points[0] = add(center, delta);
                for j in 1..8 {
                    points[j] = add(add(points[j - 1], self.offset[i]), scatter(rng, 16.));
                }
                self.widths[i].fill_with(|| (rng.unit() + 1.) * 3.);
                self.lives[i] = rng.below(5) as i16 + 2;
                self.phases[i] = 1;
            } else {
                for p in &mut self.points[i] {
                    *p = add(*p, scatter(rng, 6.));
                }
                self.widths[i][1..7].fill_with(|| (rng.unit() + 1.) * 3.);
                if self.lives[i] != 0 {
                    self.lives[i] -= 1;
                } else {
                    self.delay[i] = rng.below(20) as i16;
                    self.phases[i] = 0;
                }
            }
        }
        Ok(())
    }

    pub(super) fn draw_arm(&self, view: &mut View, count: usize) {
        for i in 0..count {
            strip(
                view,
                &self.points[i],
                &self.widths[i],
                self.delay[i],
                0x505080,
                6,
                Stroke::Horizontal,
            );
        }
        for points in &self.points[..count] {
            sparks(view, points, 20., 0x06505080);
        }
    }
    pub(super) fn draw_sword(&self, view: &mut View) {
        for i in 0..20 {
            strip(
                view,
                &self.points[i],
                &self.widths[i],
                self.delay[i],
                0x602020,
                2,
                Stroke::Vertical,
            );
        }
        for points in &self.points {
            glints(
                view,
                points,
                16.,
                0x026e80b2,
                [160.5, 96.5],
                Stroke::Vertical,
            );
        }
    }
}
