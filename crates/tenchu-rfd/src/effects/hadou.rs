//! The hadou's outer halo and inner core follow the damage body.
//! After release, they expand at the last center for another 30 ticks.
use super::{Frame, Material, Vertex, View, directed, impact::add, scatter};
use crate::{
    host::{Host, Memory, op},
    math,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::{f32::consts::TAU, mem::offset_of};
use tenchu_assets::Result;

mod draw;
type Vector = [f32; 4];
const HEADER: u32 = 32;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Orb {
    source: u32,
    center: Vector,
    previous: Vector,
    radius: f32,
    released: i16,
    life: i16,
    core: Shell,
    halo: Shell,
    arcs: Arcs,
    id: u8,
    pad: [u8; 3],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Shell {
    radius: f32,
    center: [Vector; 3],
    size: [f32; 3],
    alpha: u8,
    pad: u8,
    timer: i16,
    phase: i16,
    tail: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Arcs {
    point: [[Vector; 8]; 4],
    rotation: [Vector; 4],
    angle: [f32; 4],
    unused: [f32; 4],
    width: [[f32; 8]; 4],
    life: [i16; 4],
    delay: [i16; 4],
    phase: [i16; 4],
}

impl Shell {
    fn advance(&mut self, outer: bool, life: i16) {
        let (growth, gain) = if outer { (1., 3) } else { (0.6, 6) };
        match self.phase {
            0 => {
                self.radius = if outer { 10. } else { 6. };
                self.alpha = if outer { 10 } else { 30 };
                self.timer = 0;
                self.phase = 1;
            }
            1 => {
                self.radius += growth;
                self.alpha += gain;
                self.timer += 1;
                if self.timer >= 30 {
                    self.timer = if outer { 10 } else { 0 };
                    self.phase = 2;
                }
            }
            2 => {
                self.timer += 1;
                if self.timer >= 20 {
                    self.timer = 0;
                }
                self.radius += if self.timer < 10 { 0.1 } else { -0.1 };
            }
            3 => {
                self.radius += growth;
                if self.alpha >= gain * 2 {
                    self.alpha -= gain * 2;
                }
            }
            _ => {}
        }
        if life < 30 {
            self.phase = 3;
        }
        self.size = [0.968, 0.866, 0.661].map(|scale| self.radius * scale);
    }
}

fn difference(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i] - b[i])
}

fn orient(center: &mut Vector, offset: Vector, rotation: Vector) -> Vector {
    center[3] = 0.;
    let [x, y, z, _] = directed(rotation, 1.);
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

impl Arcs {
    fn start(&mut self, rng: &mut Random, i: usize, center: &mut Vector, radius: f32) {
        self.rotation[i] = scatter(rng, TAU);
        self.angle[i] = (rng.unit() - 0.5) * TAU;
        let offset = [
            self.angle[i].sin() * radius,
            0.,
            self.angle[i].cos() * radius,
            0.,
        ];
        let points = &mut self.point[i];
        points[0] = orient(center, offset, self.rotation[i]);
        let mut delta = difference(*center, points[0]);
        for v in &mut delta[..3] {
            *v *= 0.08;
        }
        for j in 1..8 {
            points[j] = add(add(points[j - 1], delta), scatter(rng, 3.));
        }
        self.width[i][0] = 0.2;
        self.width[i][7] = 0.2;
        for w in &mut self.width[i][1..7] {
            *w = rng.unit() * 0.7 + 0.5;
        }
        self.life[i] = rng.below(4) as i16;
        self.phase[i] = 1;
    }

    fn advance(&mut self, rng: &mut Random, center: &mut Vector, previous: Vector, radius: f32) {
        for i in 0..4 {
            if self.phase[i] == 0 && self.delay[i] == 0 {
                self.start(rng, i, center, radius);
                continue;
            }
            let delta = difference(*center, previous);
            for point in &mut self.point[i] {
                *point = add(*point, delta);
            }
            if self.phase[i] == 0 {
                self.delay[i] -= 1;
                continue;
            }
            for point in &mut self.point[i][1..] {
                *point = add(*point, scatter(rng, 3.));
            }
            if self.life[i] != 0 {
                self.life[i] -= 1;
            } else {
                self.delay[i] = rng.below(10) as i16;
                self.phase[i] = 0;
            }
        }
    }
}

fn frame(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    id: u32,
    frame: Frame,
    update: bool,
) -> Result<()> {
    let mut orb: Orb = ram.read(id + HEADER)?;
    if update {
        if orb.life == 0 {
            return Tasks::destroy(ram, id);
        }
        if orb.released != 0 {
            orb.life -= 1;
        }
        orb.previous = orb.center;
        if orb.life == 30 {
            orb.center = ram.read(orb.source)?;
        }
        if orb.life < 30 || orb.radius < 27. {
            orb.radius += 0.9;
        }
    }
    for (outer, shell) in [(true, &mut orb.halo), (false, &mut orb.core)] {
        if update {
            shell.advance(outer, orb.life);
        }
        if shell.phase == 0 {
            continue;
        }
        for half in 0..=frame.split as usize {
            let mut view = frame.view(ram, half)?;
            shell.draw(&mut view, outer, orb.center, frame.eye(ram, half)?);
            frame.append(ram, &view)?;
        }
    }
    if update {
        orb.arcs
            .advance(rng, &mut orb.center, orb.previous, orb.radius);
    }
    frame.draw_views(ram, |view| orb.arcs.draw(view))?;
    ram.write(id + HEADER, bytes_of(&orb))
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match op {
        op::HadouOrb => {
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: b,
                    alternate: c,
                    group: 17,
                    priority: 23000,
                    size: HEADER + size_of::<Orb>() as u32,
                    label: *b"Hado",
                },
            )?;
            let center = ram.read(a)?;
            let orb = Orb {
                source: a,
                center,
                previous: center,
                life: 30,
                ..Orb::zeroed()
            };
            ram.write(id + HEADER, bytes_of(&orb))?;
            return Ok(id);
        }
        op::ReleaseHadou => ram.write(
            a + HEADER + offset_of!(Orb, released) as u32,
            bytes_of(&1i16),
        )?,
        op::HadouFrame if b == 0 => Tasks::destroy(ram, a)?,
        op::HadouFrame => frame(ram, &mut host.rng, a, ram.read(b)?, c != 0)?,
        _ => unreachable!(),
    }
    Ok(0)
}
