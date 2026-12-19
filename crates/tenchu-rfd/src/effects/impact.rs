//! Projectile impacts start four independent tasks. Each timer includes
//! the last draw. An alternate view never consumes random draws.
use super::{Frame, Material, Point, View, tag};
use crate::{
    host::{Host, Memory},
    math::{self, IDENTITY},
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::Result;

type Vector = [f32; 4];

struct Layer {
    name: [u8; 4],
    size: u32,
    timer: u32,
    duration: i16,
}

const LAYERS: [Layer; 4] = [
    Layer {
        name: *b"ItmL",
        size: 60,
        timer: 54,
        duration: 4,
    },
    Layer {
        name: *b"ItmH",
        size: 268,
        timer: 254,
        duration: 25,
    },
    Layer {
        name: *b"ItmS",
        size: 1752,
        timer: 1708,
        duration: 17,
    },
    // Only the first ten fragment phase flags are part of the allocation.
    Layer {
        name: *b"ItmH",
        size: 580,
        timer: 558,
        duration: 34,
    },
];

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    position: u32,
    callbacks: u32,
) -> Result<()> {
    let origin: Vector = ram.read(position)?;
    host.impacts.push(Vec3::from_slice(&origin));
    let steps = ram.read::<[[u32; 2]; 4]>(callbacks)?;
    for (layer, [callback, alternate]) in LAYERS.iter().zip(steps) {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate,
                priority: 23000,
                group: 17,
                size: layer.size,
                label: layer.name,
            },
        )?;
        ram.write(task + 32, bytes_of(&origin))?;
        ram.write(task + layer.timer, bytes_of(&layer.duration))?;
    }
    Ok(())
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Flash {
    origin: Vector,
    radius: f32,
    alpha: u8,
    pad: u8,
    timer: i16,
    phase: i16,
    tail: i16,
}

fn quad([x, y, z]: [f32; 3], r: f32, color: u32, u: f32, v: f32) -> [Point; 4] {
    let s = 31. / 256.;
    [
        Point {
            position: [x - r, y, z],
            color,
            uv: [u, v],
        },
        Point {
            position: [x, y + r, z],
            color,
            uv: [u + s, v],
        },
        Point {
            position: [x, y - r, z],
            color,
            uv: [u, v + s],
        },
        Point {
            position: [x + r, y, z],
            color,
            uv: [u + s, v + s],
        },
    ]
}

impl Flash {
    fn draw(&self, view: &mut View) {
        // The depth test uses the camera origin, but the card is translated.
        let (depth, reject) = view.test_point(IDENTITY[3]);
        if reject || self.phase == 0 {
            return;
        }
        let [x, y, z, _] = self.origin;
        let mut world = IDENTITY;
        world[3] = [x, -y, z, 1.];
        let color = (u32::from(self.alpha) << 24) | 0x908070;
        let points = quad([0.; 3], self.radius, color, 224.5 / 256., 64.5 / 256.);
        view.enqueue(depth, Material::Add(6), world, points);
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Cloud5 {
    pub(super) origin: Vector,
    pub(super) point: [Vector; 5],
    pub(super) velocity: [Vector; 5],
    pub(super) radius: [f32; 5],
    pub(super) tile: [i16; 5],
    pub(super) alpha: [u8; 5],
    pub(super) pad: u8,
    pub(super) life: [i16; 5],
    pub(super) timer: i16,
    pub(super) phase: [i16; 5],
    pub(super) tail: i16,
}

pub(super) fn add(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i] + b[i])
}

impl Cloud5 {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..5 {
            match self.phase[i] {
                0 => {
                    let v = [
                        (rng.unit() - 0.5) * 6.,
                        (rng.unit() - 0.8) * 4.,
                        (rng.unit() - 0.5) * 6.,
                        0.,
                    ];
                    self.point[i] = add(self.origin, v);
                    self.velocity[i] = v;
                    self.life[i] = rng.below(15) as i16;
                    self.tile[i] = rng.below(4) as i16;
                    self.alpha[i] = (self.life[i] * 4 + 10) as u8;
                    self.radius[i] = rng.unit() * 20. + 10.;
                    self.phase[i] = 1;
                }
                1 => {
                    let v = &mut self.velocity[i];
                    for c in &mut v[..3] {
                        *c *= 0.95;
                    }
                    v[1] -= 0.02;
                    self.point[i] = add(self.point[i], *v);
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else if self.timer > 15 {
                        self.phase[i] = 0;
                    }
                    if self.life[i] % 5 == 0 {
                        self.tile[i] += 1;
                    }
                    if self.tile[i] > 3 {
                        self.tile[i] = 0;
                    }
                    if self.alpha[i] >= 4 {
                        self.alpha[i] -= 4;
                    }
                    self.radius[i] += 1.;
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View) {
        Cloud {
            point: &self.point,
            radius: &self.radius,
            tile: &self.tile,
            alpha: &self.alpha,
            phase: &self.phase,
            life: &self.life,
        }
        .draw(view, Style::Item)
    }
}

pub(super) enum Style {
    Item,
    GunSmoke,
}

pub(super) struct Cloud<'a> {
    pub point: &'a [Vector],
    pub radius: &'a [f32],
    pub tile: &'a [i16],
    pub alpha: &'a [u8],
    pub phase: &'a [i16],
    pub life: &'a [i16],
}

impl Cloud<'_> {
    pub(super) fn draw(&self, view: &mut View, style: Style) {
        // Inactive slots still contribute to the shared depth and visibility test.
        let mut center = [0., 0., 0., 1.];
        for &[x, y, z, _] in self.point {
            center[0] += x;
            center[1] += -y;
            center[2] += z;
        }
        for c in &mut center[..3] {
            *c /= self.point.len() as f32;
        }
        let mut world = view.inverse_camera();
        world[3] = center;
        let (test, tint, inset) = match style {
            Style::Item => (center, 0x606060, 0.),
            Style::GunSmoke => ([0., 0., 0., 1.], 0x0a0a0a, 0.5),
        };
        let (depth, reject) = view.test_point(math::transform(&world, test));
        if reject {
            return;
        }
        let start = view.header(depth, tag::QUADS, Some(6), world);
        let mut count = 0;
        for i in 0..self.point.len() {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let [x, y, z, _] = self.point[i];
            let color = (u32::from(self.alpha[i]) << 24) | tint;
            let u = (f32::from(self.tile[i]) * 32. + inset) / 256.;
            let [mut a, mut b, mut c, mut d] =
                quad([x, -y, z], self.radius[i], color, u, 32.5 / 256.);
            for point in [&mut a, &mut b, &mut c, &mut d] {
                for (v, offset) in point.position.iter_mut().zip(center) {
                    *v -= offset;
                }
            }
            view.words.extend_from_slice(cast_slice(&[a, b, d, c]));
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

struct Streaks<const COUNT: usize, const POINTS: usize> {
    points: [[Vector; POINTS]; COUNT],
    velocity: [Vector; COUNT],
    alpha: [u8; COUNT],
    life: [i16; COUNT],
    phase: [i16; COUNT],
}

impl<const N: usize, const P: usize> Streaks<N, P> {
    const VELOCITY: u32 = 48 + (N * P * 16) as u32;
    const ALPHA: u32 = Self::VELOCITY + (N * 16) as u32;
    const LIFE: u32 = Self::ALPHA + N as u32;
    const PHASE: u32 = Self::LIFE + 2 * N as u32 + 2;

    fn layer(
        ram: &mut Memory<'_>,
        id: u32,
        frame: Frame,
        rng: &mut Random,
        timer: Option<i16>,
    ) -> Result<()> {
        let mut lines = Self {
            points: ram.read(id + 48)?,
            velocity: ram.read(id + Self::VELOCITY)?,
            alpha: ram.read(id + Self::ALPHA)?,
            life: ram.read(id + Self::LIFE)?,
            phase: ram.read(id + Self::PHASE)?,
        };
        if let Some(timer) = timer {
            lines.advance(rng, ram.read(id + 32)?, timer);
            ram.write(id + 48, bytes_of(&lines.points))?;
            ram.write(id + Self::VELOCITY, bytes_of(&lines.velocity))?;
            ram.write(id + Self::ALPHA, bytes_of(&lines.alpha))?;
            ram.write(id + Self::LIFE, bytes_of(&lines.life))?;
            ram.write(id + Self::PHASE, bytes_of(&lines.phase))?;
        }
        frame.draw_views(ram, |view| lines.draw(view))
    }

    fn advance(&mut self, rng: &mut Random, origin: Vector, timer: i16) {
        let fragment = P == 2;
        let (speed, lifetime, fade) = if fragment { (5., 28, 5) } else { (6., 15, 16) };
        for i in 0..N {
            let points = &mut self.points[i];
            let v = &mut self.velocity[i];
            match self.phase[i] {
                0 => {
                    for c in &mut v[..3] {
                        *c = (rng.unit() - 0.5) * speed;
                    }
                    v[3] = 0.;
                    points.fill(origin);
                    points[P - 1] = add(origin, *v);
                    self.alpha[i] = (rng.below(16) + 239) as u8;
                    self.life[i] = rng.below(lifetime) as i16;
                    self.phase[i] = 1;
                }
                1 => {
                    if fragment {
                        v[1] += 0.1;
                        if v[1] < -1. {
                            for c in &mut v[..3] {
                                *c *= 0.9;
                            }
                        }
                    }
                    points.copy_within(1.., 0);
                    points[P - 1] = add(points[P - 1], *v);
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else if i32::from(timer) > lifetime {
                        self.phase[i] = 0;
                    }
                    self.alpha[i] = self.alpha[i].saturating_sub(fade);
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View) {
        // The original emits the packet depth before computing its first midpoint.
        let start = view.solid_header(tag::LINES_ADD, 0.);
        let mut count = 0;
        for i in 0..N {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let [x, y, z, _] = self.points[i][0];
            let [u, v, w, _] = self.points[i][P - 1];
            let mid = [(x + u) / 2., (-y + -v) / 2., (z + w) / 2., 1.];
            if view.test_point(mid).1 {
                continue;
            }
            let alpha = u32::from(self.alpha[i]) << 24;
            let [a, b] = if P == 2 {
                [alpha | 0x605850, alpha | 0x807880]
            } else {
                [0xffe890, alpha | 0xff8850]
            };
            view.words.extend([
                x.to_bits(),
                (-y).to_bits(),
                z.to_bits(),
                a,
                u.to_bits(),
                (-v).to_bits(),
                w.to_bits(),
                b,
            ]);
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, layer, scene, mode]: [u32; 4],
) -> Result<u32> {
    let address = id + LAYERS[layer as usize].timer;
    let frame: Frame = ram.read(scene)?;
    let timer = if mode != 0 {
        let value = ram.read::<i16>(address)?;
        if mode & 2 != 0 || value == 0 {
            Tasks::destroy(ram, id)?;
            return Ok(0);
        }
        Some(value)
    } else {
        None
    };
    match layer {
        0 => {
            let mut flash: Flash = ram.read(id + 32)?;
            if timer.is_some() {
                match flash.phase {
                    0 => {
                        let [x, y, z, _] = flash.origin;
                        host.lights.flash([x, y, z], [2.4, 2.4, 2.], 100.);
                        flash.alpha = 200;
                        flash.radius = 16.;
                        flash.phase = 1;
                    }
                    1 => {
                        flash.alpha = flash.alpha.wrapping_sub(50);
                        flash.radius -= 2.;
                    }
                    _ => {}
                }
                ram.write(id + 32, bytes_of(&flash))?;
            }
            frame.draw_views(ram, |view| flash.draw(view))?;
        }
        1 => {
            let mut smoke: Cloud5 = ram.read(id + 32)?;
            if timer.is_some() {
                smoke.advance(&mut host.rng);
                ram.write(id + 32, bytes_of(&smoke))?;
            }
            frame.draw_views(ram, |view| smoke.draw(view))?;
        }
        2 => Streaks::<20, 4>::layer(ram, id, frame, &mut host.rng, timer)?,
        3 => Streaks::<10, 2>::layer(ram, id, frame, &mut host.rng, timer)?,
        _ => unreachable!(),
    }
    if let Some(timer) = timer {
        ram.write(address, bytes_of(&timer.wrapping_sub(1)))?;
    }
    Ok(u32::from(layer >= 2))
}
