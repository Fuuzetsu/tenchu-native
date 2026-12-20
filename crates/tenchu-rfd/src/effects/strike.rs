//! Sparks sample the preceding pair on the weapon trail. The wire
//! impact leaves a second, wider cloud on the contact plane.
pub(crate) mod blow;
pub(crate) mod ice;
use super::{
    Point, View,
    arc::{difference, orient},
    directed,
    impact::add,
    rites::schedule,
    scatter,
    story::Scene,
    tag,
};
use crate::{
    host::{Host, Memory, op},
    math,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use tenchu_assets::Result;

type Vector = [f32; 4];

pub(super) fn scale([x, y, z, w]: Vector, f: f32) -> Vector {
    [x * f, y * f, z * f, w]
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sparks {
    item: u32,
    tail: [Vector; 50],
    head: [Vector; 50],
    velocity: [Vector; 50],
    tail_alpha: [u8; 50],
    head_alpha: [u8; 50],
    timer: [i16; 50],
    life: i16,
    phase: [i16; 50],
    pad: i16,
}

pub(crate) fn sparks<S>(host: &mut Host<S>, ram: &mut Memory<'_>, item: u32) -> Result<u32> {
    schedule(
        host,
        ram,
        *b"eTub",
        [op::StepTuba, op::DrawTuba],
        &Sparks {
            item,
            life: 120,
            ..Sparks::zeroed()
        },
    )
}

impl Sparks {
    fn advance(&mut self, rng: &mut Random, origin: Vector) {
        for i in 0..50 {
            if self.phase[i] == 0 {
                self.velocity[i] = if i < 10 {
                    [
                        (rng.unit() - 0.5) * 10.,
                        (rng.unit() - 0.7) * 10.,
                        (rng.unit() - 0.5) * 10.,
                        0.,
                    ]
                } else {
                    scatter(rng, 15.)
                };
                self.head[i] = add(origin, self.velocity[i]);
                self.tail[i] = if i < 10 {
                    difference(self.head[i], self.velocity[i])
                } else {
                    origin
                };
                self.head_alpha[i] = 180;
                self.tail_alpha[i] = if i < 10 { 150 } else { 100 };
                self.timer[i] = rng.below(60) as i16;
                self.phase[i] = 1;
            } else {
                let (length, fade) = if i < 10 {
                    self.velocity[i][1] += 0.3;
                    (self.velocity[i], 10)
                } else {
                    self.velocity[i] = scale(self.velocity[i], 0.9);
                    (scale(self.velocity[i], 2.), 5)
                };
                self.head[i] = add(self.head[i], self.velocity[i]);
                self.tail[i] = difference(self.head[i], length);
                self.head_alpha[i] = self.head_alpha[i].saturating_sub(fade);
                self.tail_alpha[i] = self.tail_alpha[i].saturating_sub(fade);
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else {
                    self.phase[i] = 0;
                }
            }
        }
        self.life -= 1;
    }

    fn draw(&self, view: &mut View) {
        let start = view.solid_header(tag::LINES_ADD, 0.);
        let mut count = 0;
        for i in 0..50 {
            if self.phase[i] == 0 || self.timer[i] == 0 {
                continue;
            }
            for ([x, y, z, _], a) in [
                (self.tail[i], self.tail_alpha[i]),
                (self.head[i], self.head_alpha[i]),
            ] {
                view.words.extend([
                    x.to_bits(),
                    (-y).to_bits(),
                    z.to_bits(),
                    u32::from(a) << 24 | 0xbef6ff,
                ]);
            }
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Wire {
    origin: Vector,
    axis: Vector,
    model: u32,
    position: [Vector; 20],
    velocity: [Vector; 20],
    size: [f32; 20],
    alpha: [u8; 20],
    life: [i16; 20],
    phase: [i16; 20],
    timer: i16,
    pad: i16,
}

pub(crate) fn wire<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    origin: Vector,
    axis: Vector,
    model: u32,
) -> Result<u32> {
    let mut mist = Wire {
        origin,
        axis,
        model,
        timer: 50,
        ..Wire::zeroed()
    };
    let id = schedule(host, ram, *b"EFwi", [op::StepWire, op::DrawWire], &mist)?;
    mist.axis = [0.; 4];
    schedule(
        host,
        ram,
        *b"EFwr",
        [op::StepWireBurst, op::DrawWire],
        &mist,
    )?;
    Ok(id)
}

impl Wire {
    fn advance(&mut self, rng: &mut Random, wall: bool) {
        let (speed, life, size, restart) = if wall {
            (2., 30, 90., 20)
        } else {
            (3., 40, 30., 40)
        };
        for i in 0..20 {
            if self.phase[i] == 0 {
                self.position[i] = if wall {
                    let p = [(rng.unit() - 0.5) * 200., 0., (rng.unit() - 0.5) * 200., 0.];
                    let mut center = self.origin;
                    orient(&mut center, p, directed(self.axis, 1.))
                } else {
                    add(self.origin, scatter(rng, 60.))
                };
                self.velocity[i] = directed(
                    difference(self.position[i], self.origin),
                    rng.unit() * speed + 2.,
                );
                self.velocity[i][3] = 0.;
                self.life[i] = rng.below(life) as i16;
                self.size[i] = rng.unit() * size + size;
                self.alpha[i] = self.life[i] as u8;
                self.phase[i] = 1;
            } else {
                self.velocity[i] = scale(self.velocity[i], 0.95);
                self.position[i] = add(self.position[i], self.velocity[i]);
                self.position[i][3] = 1.;
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else if self.timer > restart {
                    self.phase[i] = 0;
                }
                self.size[i] += 0.5;
                self.alpha[i] = self.alpha[i].saturating_sub(1);
            }
        }
    }

    fn draw(&self, view: &mut View) {
        let mut center = [0., 0., 0., 1.];
        for [x, y, z, _] in self.position {
            center[0] += x;
            center[1] += -y;
            center[2] += z;
        }
        for c in &mut center[..3] {
            *c /= 20.;
        }
        let mut world = view.inverse_camera();
        world[3] = center;
        let (depth, reject) = view.test_point(math::transform(&world, [0., 0., 0., 1.]));
        if reject {
            return;
        }
        let start = view.header(depth, tag::QUADS, Some(6), world);
        let mut count = 0;
        for i in 0..20 {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let [x, y, z, _] = self.position[i];
            let s = self.size[i];
            let quad = [0, 1, 3, 2].map(|j| Point {
                position: [
                    (x + [-s, s][j / 2]) - center[0],
                    (-y + [-s, s][j % 2]) - center[1],
                    z - center[2],
                ],
                uv: [[96.5, 127.5][j % 2] / 256., [32.5, 63.5][j / 2] / 256.],
                color: u32::from(self.alpha[i]) << 24 | 0x282820,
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
    service: u32,
) -> Result<bool> {
    match service {
        op::StepTuba | op::DrawTuba => {
            let mut sparks = ram.read::<Sparks>(id + 32)?;
            if service == op::StepTuba {
                let parent = ram.read::<u32>(sparks.item + 580)?;
                let flags = ram.read::<u32>(parent + 212)?;
                if scene.end || sparks.life == 0 || flags & 0x10000400 != 0 {
                    ram.write(parent + 212, bytes_of(&(flags & !0x10000000)))?;
                    Tasks::destroy(ram, id)?;
                    return Ok(false);
                }
                let last = ram.read::<u16>(sparks.item + 166)?.wrapping_sub(1) & 7;
                let [a, b] = ram.read::<[Vector; 2]>(sparks.item + 664 + u32::from(last) * 32)?;
                let mut origin = add(scale(difference(b, a), 0.1), a);
                origin[3] = a[3];
                sparks.advance(&mut host.rng, origin);
                let [x, y, z, _] = origin;
                let strength = f32::from(sparks.tail_alpha[0]) * 0.01;
                host.lights
                    .flash([x, y, z], [2.55, 2.45, 1.9].map(|v| strength * v), 50.);
                ram.write(id + 32, bytes_of(&sparks))?;
            }
            scene.frame.draw_views(ram, |view| sparks.draw(view))?;
            Ok(true)
        }
        op::StepBlow | op::DrawBlow => blow::step(host, ram, id, scene, service == op::StepBlow),
        _ => {
            let mut mist = ram.read::<Wire>(id + 32)?;
            if service != op::DrawWire {
                if scene.end || mist.timer == 0 || ram.read::<u32>(mist.model + 212)? & 0x400 != 0 {
                    Tasks::destroy(ram, id)?;
                    return Ok(false);
                }
                let wall = service == op::StepWire;
                let active = !wall || mist.timer < 40;
                if active {
                    mist.advance(&mut host.rng, wall);
                }
                mist.timer -= 1;
                ram.write(id + 32, bytes_of(&mist))?;
                if !active {
                    return Ok(false);
                }
            }
            scene.frame.draw_views(ram, |view| mist.draw(view))?;
            Ok(false)
        }
    }
}

fn triangle(view: &mut View, vertices: [Vector; 3], colors: [u32; 3]) {
    let mut center = [0., 0., 0., 1.];
    let face = [0, 1, 2].map(|j| {
        let [x, y, z, _] = vertices[j];
        center[0] += x;
        center[1] += -y;
        center[2] += z;
        [x.to_bits(), (-y).to_bits(), z.to_bits(), colors[j]]
    });
    for c in &mut center[..3] {
        *c /= 3.;
    }
    let (depth, reject) = view.test_point(math::transform(&math::IDENTITY, center));
    if !reject {
        let start = view.solid_header(tag::TRIANGLE_ADD, depth);
        view.words.extend(face.into_iter().flatten());
        view.words[start] = (view.words.len() - start) as u32;
    }
}
