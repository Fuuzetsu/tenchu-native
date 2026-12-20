//! KimTo draws both arm trails, a delayed ring, a dust cloud and
//! four independently scheduled tornadoes tied to the same stop flag.
use super::{
    Material, Vertex, View, arc::difference, impact::add, ribbon::spline, rites::schedule,
    story::Scene, strike::scale, tag,
};
use crate::{
    host::{Host, Memory, op},
    math::{IDENTITY, wrap},
    model,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;
type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Tornado {
    source: u32,
    rotation: Vector,
    center: [Vector; 12],
    outer: [[Vector; 12]; 12],
    inner: [[Vector; 12]; 12],
    height: [f32; 12],
    radius: [f32; 12],
    growth: [f32; 12],
    angle: [f32; 12],
    spin: [f32; 12],
    alpha: [f32; 12],
    life: [i16; 12],
    half: [i16; 12],
    phase: [i16; 12],
    timer: i16,
    pad: i16,
    stop: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ribbons {
    tip: [[Vector; 6]; 2],
    inner: [[Vector; 6]; 2],
    subdivisions: i16,
    phase: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ring {
    center: Vector,
    radius: f32,
    alpha: u8,
    pad: u8,
    delay: i16,
    phase: i16,
    tail: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Dust {
    position: [Vector; 20],
    velocity: [Vector; 20],
    tile: [i16; 20],
    radius: [f32; 20],
    alpha: [u8; 20],
    phase: [i16; 20],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Storm {
    model: u32,
    center: Vector,
    unused: i16,
    stop: i16,
    ribbons: Ribbons,
    ring: Ring,
    dust: Dust,
    slot: u32,
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, model: u32) -> Result<u32> {
    let id = schedule(
        host,
        ram,
        *b"KimT",
        [op::StepKimTo, op::DrawKimTo],
        &Storm {
            model,
            ..Storm::zeroed()
        },
    )?;
    let tornado = Tornado {
        source: model + 112,
        rotation: ram.read(model + 128)?,
        center: [ram.read(model + 112)?; 12],
        timer: 30,
        stop: id + 54,
        ..Tornado::zeroed()
    };
    for _ in 0..4 {
        schedule(
            host,
            ram,
            *b"Torn",
            [op::StepTornado, op::DrawTornado],
            &tornado,
        )?;
    }
    Ok(id)
}

pub(super) enum Ribbon {
    Tornado(f32),
    Arms,
    Oni,
    Wave,
}
pub(super) fn strip(
    view: &mut View,
    outer: &[Vector],
    inner: &[Vector],
    steps: usize,
    kind: Ribbon,
) {
    let tag = if matches!(kind, Ribbon::Wave) {
        tag::CAPTURE_STRIP_ADD
    } else {
        tag::CAPTURE_STRIP
    };
    let start = view.header(0., tag, None, IDENTITY);
    let mut last = [[0.; 2]; 2];
    let count = (outer.len() - 1) * steps * 2;
    for segment in 0..outer.len() - 1 {
        for index in 0..steps * 2 {
            let edge = index % 2;
            let t = (index / 2) as f32 / steps as f32;
            let [x, y, z, _] = spline([outer, inner][edge], segment, t);
            let point = view.ribbon_uv([x, -y, z, 1.]);
            let (color, uv) = if matches!(kind, Ribbon::Wave) {
                let alpha = if edge == 1 {
                    0
                } else {
                    (80. - (segment * 16 + index) as f32 * 80. / 128.) as u32 * 4
                };
                ((alpha << 24 | 0xc0c0ff), point)
            } else if let Ribbon::Tornado(a) = kind {
                let alpha = (a - (index + segment * 2) as f32 * a / 24.) as i16;
                ((((alpha * 3 / 2) as u32) << 24) | 0xaaaaaa, point)
            } else {
                let previous = std::mem::replace(&mut last[edge], point);
                let uv = if segment == 0 && index < 2 {
                    point
                } else {
                    previous
                };
                let (alpha, tint) = if matches!(kind, Ribbon::Oni) {
                    ((count - (segment * index + index)) * 2 - 2, 0xe0e0e0)
                } else {
                    (
                        (count - (index + steps * segment * 2)) * 255 / count,
                        0xc08080,
                    )
                };
                (((alpha as u32) << 24) | tint, uv)
            };
            view.words.extend([
                x.to_bits(),
                (-y).to_bits(),
                z.to_bits(),
                color,
                uv[0].to_bits(),
                uv[1].to_bits(),
            ]);
        }
    }
    view.words.push(count as u32);
    view.words[start] = (view.words.len() - start) as u32;
}

impl Tornado {
    fn advance(&mut self, rng: &mut Random, source: Vector) {
        for i in 0..12 {
            let spawn = self.phase[i] == 0;
            if spawn {
                self.center[i] = source;
                self.radius[i] = rng.unit() * 30. + 150.;
                self.growth[i] = 0.1;
                self.angle[i] = (rng.unit() - 0.5) * TAU;
                self.spin[i] = (rng.unit() - 0.5) * 0.4;
                if self.spin[i] >= 0. {
                    self.spin[i] += 0.4;
                } else {
                    self.spin[i] -= 0.4;
                }
                self.life[i] = rng.below(30) as i16;
                self.half[i] = self.life[i] / 2;
                let rise = f32::from(30 - self.life[i]) * 4. * 3.;
                self.radius[i] *= rise / 160.;
                let mut p = source;
                p[1] -= rise;
                p[0] += self.angle[i].sin() * self.radius[i];
                p[2] += self.angle[i].cos() * self.radius[i];
                self.outer[i].fill(p);
                self.height[i] = rng.unit() * 30. + 20.;
                self.alpha[i] = 0.;
                self.phase[i] = 1;
            } else {
                self.outer[i].copy_within(0..11, 1);
                self.growth[i] += 0.1;
                self.radius[i] += self.growth[i];
                self.angle[i] = wrap(self.angle[i] + self.spin[i]);
                let p = &mut self.outer[i][0];
                p[0] = self.center[i][0] + self.angle[i].sin() * self.radius[i];
                p[2] = self.center[i][2] + self.angle[i].cos() * self.radius[i];
                p[1] -= 4.;
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else if self.timer >= 30 {
                    self.phase[i] = 0;
                }
                self.alpha[i] = if self.life[i] >= self.half[i] {
                    f32::from((self.half[i] * 2 - self.life[i]) * 9)
                } else {
                    f32::from(self.life[i]) * 9.
                };
            }
            self.inner[i] = self.outer[i].map(|mut p| {
                if !spawn {
                    p[0] -= (p[0] - self.center[i][0]) * 0.2;
                    p[2] -= (p[2] - self.center[i][2]) * 0.2;
                }
                p[1] += self.height[i];
                p
            });
        }
    }
    fn draw(&self, view: &mut View) {
        for i in 0..12 {
            if self.phase[i] != 0 {
                strip(
                    view,
                    &self.outer[i],
                    &self.inner[i],
                    2,
                    Ribbon::Tornado(self.alpha[i]),
                );
            }
        }
    }
}

impl Ribbons {
    fn sample(&mut self, ram: &Memory<'_>, model: u32) -> Result<()> {
        for (side, joint) in [15, 19].into_iter().enumerate() {
            let tip = model::joint_point(ram, model, joint)?;
            let inner = model::joint_point(ram, model, joint - 1)?;
            self.tip[side][0] = add(tip, scale(difference(tip, inner), 0.5));
            self.inner[side][0] = inner;
            // The new joint sample goes in before the history shifts.
            for edge in [&mut self.tip[side], &mut self.inner[side]] {
                if self.phase == 0 {
                    let first = edge[0];
                    edge.fill(first);
                } else {
                    edge.copy_within(0..5, 1);
                }
            }
        }
        self.subdivisions = 6;
        self.phase = 1;
        Ok(())
    }
}

impl Ring {
    fn advance(&mut self, center: Vector) {
        match self.phase {
            0 => {
                self.radius = 80.;
                self.alpha = 20;
                self.delay = 30;
                self.phase = 1;
            }
            1 if self.delay != 0 => self.delay -= 1,
            1 => {
                self.center = center;
                self.center[1] -= 5.;
                self.phase = 2;
            }
            _ => {
                self.radius += 40.;
                if self.alpha >= 5 {
                    self.alpha -= 5;
                } else {
                    self.phase = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        if self.phase <= 1 {
            return;
        }
        let r = self.radius;
        let mut vertices = Vertex::square(0., [0.5, 0.125, 0.625, 0.25]);
        for (v, (x, y)) in vertices
            .iter_mut()
            .zip([(r, 0.), (0., r), (0., -r), (-r, 0.)])
        {
            v.x = x;
            v.y = y;
        }
        view.horizontal(
            Vec3::from_slice(&self.center),
            vertices,
            u32::from(self.alpha) << 24 | 0xffffff,
            Material::Add(6),
        );
    }
}

impl Dust {
    fn advance(&mut self, rng: &mut Random, center: Vector) {
        for i in 0..20 {
            if self.phase[i] == 0 {
                let delta = [(rng.unit() - 0.5) * 80., 0., (rng.unit() - 0.5) * 80., 1.];
                self.position[i] = add(center, delta);
                self.velocity[i] = scale(delta, 0.1);
                self.tile[i] = rng.below(4) as i16;
                self.radius[i] = 10.;
                self.alpha[i] = rng.below(40) as u8;
                self.phase[i] = 1;
            } else {
                self.velocity[i] = scale(self.velocity[i], 0.95);
                self.velocity[i][1] -= 0.05;
                self.position[i] = add(self.position[i], self.velocity[i]);
                self.radius[i] += 20.;
                if self.alpha[i] >= 3 {
                    self.alpha[i] -= 3;
                } else {
                    self.phase[i] = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        for i in 0..20 {
            if self.phase[i] == 0 {
                continue;
            }
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            let mut quad =
                Vertex::square(self.radius[i], [u, 32.5, u + 31., 63.5].map(|v| v / 256.));
            for q in &mut quad {
                std::mem::swap(&mut q.x, &mut q.y);
            }
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                quad,
                u32::from(self.alpha[i]) << 24 | 0x202020,
                Material::Alpha(6),
            );
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<bool> {
    if matches!(service, op::StepTornado | op::DrawTornado) {
        let mut t = ram.read::<Tornado>(id + 32)?;
        if service == op::StepTornado {
            if scene.end || t.timer == 0 || ram.read::<i16>(t.stop)? != 0 {
                Tasks::destroy(ram, id)?;
                return Ok(false);
            }
            t.advance(&mut host.rng, ram.read(t.source)?);
            ram.write(id + 32, bytes_of(&t))?;
        }
        scene.frame.draw_views(ram, |view| t.draw(view))?;
        return Ok(true);
    }
    let mut storm = ram.read::<Storm>(id + 32)?;
    if service == op::StepKimTo {
        if scene.end || storm.stop != 0 || ram.read::<u32>(storm.model + 212)? & 0x400 != 0 {
            if storm.stop == 0 {
                ram.write(id + 54, bytes_of(&1i16))?;
            }
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        storm.center = ram.read(storm.model + 112)?;
        storm.ribbons.sample(ram, storm.model)?;
        storm.ring.advance(storm.center);
        storm.dust.advance(&mut host.rng, storm.center);
        ram.write(id + 32, bytes_of(&storm))?;
    }
    let r = &storm.ribbons;
    scene.frame.draw_views(ram, |view| {
        if r.phase != 0 {
            for side in 0..2 {
                strip(
                    view,
                    &r.tip[side],
                    &r.inner[side],
                    r.subdivisions as usize,
                    Ribbon::Arms,
                );
            }
        }
        storm.ring.draw(view);
        storm.dust.draw(view);
    })?;
    Ok(r.phase != 0 || storm.ring.phase != 0)
}
