//! Impact debris uses the first chip's rotation on every face, with
//! fresh random offsets per vertex and per viewport.
use super::{Point, Scene, Vector, View, add, difference, scale, scatter, schedule, tag};
use crate::{
    effects::sphere,
    host::{Host, Memory, op},
    math::{self, IDENTITY, Matrix, multiply, transform},
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use std::f32::consts::TAU;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Chips {
    position: [Vector; 20],
    velocity: [Vector; 20],
    rotation: [Vector; 20],
    spin: [Vector; 20],
    alpha: [u8; 20],
    life: [i16; 20],
    phase: i16,
    pad: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Streaks {
    points: [[Vector; 4]; 10],
    velocity: [[Vector; 4]; 10],
    rotation: [Vector; 10],
    tile: [i16; 10],
    alpha: [u8; 10],
    timer: [i16; 10],
    phase: [i16; 10],
    pad: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Blow {
    origin: Vector,
    rotation: Vector,
    timer: i16,
    pad: i16,
    chips: Chips,
    streaks: Streaks,
    sphere: u32,
    glow: i16,
    tail: i16,
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    origin: Vector,
    rotation: Vector,
) -> Result<u32> {
    let state = Blow {
        origin,
        rotation,
        timer: 60,
        glow: 5,
        ..Blow::zeroed()
    };
    let id = schedule(host, ram, *b"Blow", [op::StepBlow, op::DrawBlow], &state)?;
    let glow = sphere::create(
        host,
        ram,
        0,
        sphere::Light {
            center: origin,
            radius: 30.,
            rgba: 0x20404040,
            variant: 0,
        },
    )?;
    ram.write(
        id + 32 + std::mem::offset_of!(Blow, sphere) as u32,
        bytes_of(&glow),
    )?;
    Ok(id)
}

fn rotate(matrix: Matrix, [x, y, z, _]: Vector) -> Matrix {
    let m = multiply(multiply(matrix, math::rotation_x(x)), math::rotation_y(y));
    if z.to_bits() == 0 {
        m
    } else {
        multiply(m, math::rotation_z(z))
    }
}

fn shift(matrix: Matrix, [x, y, z, _]: Vector) -> Matrix {
    let mut t = IDENTITY;
    t[3] = [x, y, z, 1.];
    multiply(matrix, t)
}

impl Chips {
    fn advance(&mut self, rng: &mut Random, origin: Vector, rotation: Vector) {
        if self.phase == 0 {
            for i in 0..20 {
                self.position[i] = origin;
                self.velocity[i] = [
                    (rng.unit() - 0.5) * 30.,
                    (rng.unit() - 0.5) * 30.,
                    (rng.unit() - 2.) * 10.,
                    0.,
                ];
                self.rotation[i] = rotation;
                self.spin[i] = scatter(rng, 1.);
                self.life[i] = rng.below(10) as i16 + 40;
            }
            self.phase = 1;
        } else {
            for i in 0..20 {
                self.velocity[i] = scale(self.velocity[i], 0.97);
                self.velocity[i][1] += 0.4;
                self.position[i] = add(self.position[i], self.velocity[i]);
                self.position[i][3] = self.velocity[i][3];
                for j in 0..3 {
                    self.rotation[i][j] = math::wrap(self.rotation[i][j] + self.spin[i][j]);
                }
                self.alpha[i] = (self.life[i] * 4) as u8;
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                }
            }
        }
    }
    fn draw(&self, view: &mut View, rng: &mut Random, origin: Vector, rotation: Vector) {
        let spin = rotate(IDENTITY, self.rotation[0]);
        for i in 0..20 {
            if self.life[i] == 0 {
                continue;
            }
            let delta = difference(self.position[i], origin);
            let m = shift(rotate(shift(spin, delta), rotation), origin);
            let face = [(0., 1.5), (-1.3, -0.75), (1.3, -0.75)]
                .map(|(x, z)| transform(&m, add([x, 0., z, 1.], scatter(rng, 2.))));
            // The source ORs alpha into colors whose top byte is already full.
            super::triangle(view, face, [0xff808080, 0xff404040, 0xff404040]);
        }
    }
}

impl Streaks {
    fn advance(&mut self, rng: &mut Random, origin: Vector) {
        for i in 0..10 {
            match self.phase[i] {
                0 => {
                    let mut angles = scatter(rng, TAU);
                    angles[3] = 1.;
                    self.rotation[i] = angles;
                    for j in 0..4 {
                        let corner = [[-8., 8.][j % 2], [40., 0.][j / 2], 0., 1.];
                        let speed = [0., [3., 6.][j / 2], 0., 1.];
                        let m = rotate(shift(IDENTITY, corner), angles);
                        self.points[i][j] = transform(&shift(m, origin), corner);
                        let m = rotate(shift(IDENTITY, speed), angles);
                        self.velocity[i][j] = transform(&m, speed);
                    }
                    self.tile[i] = rng.below(2) as i16;
                    self.timer[i] = rng.below(10) as i16;
                    self.phase[i] = 1;
                }
                1 if self.timer[i] != 0 => self.timer[i] -= 1,
                1 => {
                    self.timer[i] = 5;
                    self.phase[i] = 2;
                }
                _ => {
                    for j in 0..4 {
                        self.velocity[i][j] = scale(self.velocity[i][j], 0.95);
                        self.points[i][j] = add(self.points[i][j], self.velocity[i][j]);
                    }
                    self.alpha[i] = (self.timer[i] * 10) as u8;
                    if self.timer[i] != 0 {
                        self.timer[i] -= 1;
                    }
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        let mut center = [0., 0., 0., 1.];
        for [a, b, c, d] in &self.points {
            for j in 0..3 {
                let v = (a[j] + b[j] + c[j] + d[j]) / 4.;
                if j == 1 {
                    center[j] -= v;
                } else {
                    center[j] += v;
                }
            }
        }
        for c in &mut center[..3] {
            *c /= 10.;
        }
        let mut world = IDENTITY;
        world[3] = center;
        let (depth, reject) = view.test_point(transform(&world, IDENTITY[3]));
        if reject {
            return;
        }
        let start = view.header(depth, tag::QUADS, Some(8), world);
        let mut count = 0;
        for i in 0..10 {
            if self.timer[i] == 0 || self.alpha[i] == 0 {
                continue;
            }
            let u = f32::from(self.tile[i]) * 16. + 32.5;
            let quad = [0, 1, 3, 2].map(|j| {
                let [x, y, z, _] = self.points[i][j];
                Point {
                    position: [x - center[0], -y - center[1], z - center[2]],
                    color: u32::from(self.alpha[i]) << 24 | 0x505050,
                    uv: [[u, u + 15.][j % 2] / 256., [64.5, 127.5][j / 2] / 256.],
                }
            });
            view.words.extend_from_slice(cast_slice(&quad));
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<bool> {
    let mut hit = ram.read::<Blow>(id + 32)?;
    if advance {
        if scene.end || hit.timer == 0 {
            sphere::stop_fixed(ram, hit.sphere)?;
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        hit.timer -= 1;
        if hit.sphere != 0 {
            sphere::expand_fixed(ram, hit.sphere, (hit.glow * 2) as u8)?;
        }
        if hit.glow != 0 {
            hit.glow -= 1;
        } else {
            sphere::stop_fixed(ram, hit.sphere)?;
            hit.sphere = 0;
        }
        hit.chips.advance(&mut host.rng, hit.origin, hit.rotation);
        hit.streaks.advance(&mut host.rng, hit.origin);
        ram.write(id + 32, bytes_of(&hit))?;
    }
    let chips = hit.chips.phase != 0;
    let streaks = hit.streaks.phase[0] != 0;
    if chips {
        scene.frame.draw_views(ram, |view| {
            hit.chips
                .draw(view, &mut host.rng, hit.origin, hit.rotation)
        })?;
    }
    if streaks {
        scene.frame.draw_views(ram, |view| hit.streaks.draw(view))?;
    }
    Ok(chips || streaks)
}
