//! A joint enchantment lasts twice as long as one attached to a shot.
//! Its two light tasks sample the center separately from the sparks.
use super::{Frame, Material, Vertex, View, arc, impact::add, scatter, sphere};
use crate::{
    host::{Host, Memory, op},
    math::wrap,
    model,
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::{f32::consts::TAU, mem::offset_of};
use tenchu_assets::Result;

mod burst;

type Vector = [f32; 4];
const HEADER: u32 = 32;
const GROW: i16 = 0;
const STEADY: i16 = 1;
const FADE: i16 = 2;
const UPDATE: u32 = 1;
const END: u32 = 2;
const OUTSIDE_SCENE: u32 = 4;
const BURST: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Enchantment {
    model: u32,
    joint: i16,
    gap: i16,
    source: u32,
    center: Vector,
    radius: f32,
    time: i16,
    mode: i16,
    sparks: Sparks,
    arcs: Arcs,
    inner: u32,
    outer: u32,
    id: u8,
    pad: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sparks {
    position: [Vector; 40],
    velocity: [Vector; 40],
    tile: [i16; 40],
    radius: [f32; 40],
    alpha: [u8; 40],
    life: [i16; 40],
    phase: [i16; 40],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Arcs {
    point: [[Vector; 8]; 10],
    rotation: [Vector; 10],
    angle: [f32; 10],
    speed: [f32; 10],
    width: [[f32; 8]; 10],
    life: [i16; 10],
    phase: [i16; 10],
}

fn scale(mut v: Vector, factor: f32) -> Vector {
    for x in &mut v[..3] {
        *x *= factor;
    }
    v
}

impl Sparks {
    fn advance(
        &mut self,
        rng: &mut Random,
        center: Vector,
        radius: f32,
        wind: Option<Vector>,
        respawn: bool,
    ) {
        for i in 0..40 {
            if self.phase[i] == 0 {
                let delta = [
                    (rng.unit() - 0.5) * (radius * 0.5),
                    (rng.unit() - 0.5) * (radius * 0.4),
                    (rng.unit() - 0.5) * (radius * 0.5),
                    0.,
                ];
                self.position[i] = add(center, delta);
                self.velocity[i] = scale(delta, 0.02);
                self.velocity[i][1] -= radius * 0.2 * 0.02;
                self.tile[i] = rng.below(4) as i16;
                self.radius[i] = rng.unit() * 10. + 15.;
                self.alpha[i] = 0;
                self.life[i] = rng.below(20) as i16;
                self.phase[i] = 1;
            } else {
                self.velocity[i][1] -= 0.1;
                if let Some(wind) = wind {
                    self.position[i] = add(self.position[i], wind);
                }
                self.position[i] = add(self.position[i], self.velocity[i]);
                if self.life[i] % 5 == 0 {
                    self.tile[i] = (self.tile[i] + 1) & 3;
                }
                self.radius[i] -= 1.;
                self.alpha[i] = (self.life[i] * 2) as u8;
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else if respawn {
                    self.phase[i] = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..40 {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let r = self.radius[i];
            let u = (f32::from(self.tile[i]) * 32. + 0.5) / 256.;
            let vertices = std::array::from_fn(|j| Vertex {
                x: [-r, r][j % 2],
                y: [-r, r][j / 2],
                u: [u, u + 31. / 256.][j % 2],
                v: [160.5, 191.5][j / 2] / 256.,
            });
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                vertices,
                (u32::from(self.alpha[i]) << 24) | 0x504060,
                Material::Add(6),
            );
        }
    }
}

impl Arcs {
    fn advance(&mut self, rng: &mut Random, center: &mut Vector, radius: f32, fading: bool) {
        for i in 0..10 {
            if self.phase[i] == 0 {
                self.rotation[i] = scatter(rng, TAU);
                self.angle[i] = (rng.unit() - 0.5) * TAU;
                self.speed[i] = (rng.unit() - 0.5) * 0.6;
                for p in &mut self.point[i] {
                    self.angle[i] = wrap(self.angle[i] + self.speed[i]);
                    // Preserve the world-space rounding before rotating the corner.
                    let mut corner = *center;
                    corner[0] += (radius * 0.3) * self.angle[i].sin();
                    corner[2] += (radius * 0.3) * self.angle[i].cos();
                    let delta = arc::difference(corner, *center);
                    *p = arc::orient(center, delta, self.rotation[i]);
                }
                self.width[i][0] = 0.1;
                for w in &mut self.width[i][1..] {
                    *w = rng.unit() * 2. + 0.2;
                }
                self.life[i] = (rng.below(5) + 5) as i16;
                self.phase[i] = 1;
            } else {
                for p in &mut self.point[i] {
                    *p = add(*p, scatter(rng, 2.));
                }
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else if !fading {
                    self.phase[i] = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..10 {
            arc::segments(view, &self.point[i], &self.width[i], 0x6e80b2);
        }
    }
}

impl Enchantment {
    fn tick(&mut self, ram: &Memory<'_>, rng: &mut Random, wind: Option<Vector>) -> Result<()> {
        let duration = if self.model != 0 {
            self.center = model::joint_point(ram, self.model, self.joint as u32)?;
            60
        } else {
            self.center = ram.read(self.source)?;
            30
        };
        self.radius = match self.mode {
            GROW => f32::from(duration - self.time),
            STEADY => f32::from(duration),
            FADE => f32::from(self.time),
            _ => self.radius,
        };
        if matches!(self.mode, GROW | FADE) && self.time != 0 {
            self.time -= 1;
        } else {
            self.mode = STEADY;
            self.time = duration;
        }
        self.sparks.advance(
            rng,
            self.center,
            self.radius,
            wind,
            self.mode != FADE || self.time >= 20,
        );
        self.arcs
            .advance(rng, &mut self.center, self.radius, self.mode == FADE);
        Ok(())
    }
}

pub(crate) fn burst_at<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    position: Vector,
) -> Result<u32> {
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepEnchantBurst),
            alternate: callback(op::DrawEnchantBurst),
            group: 17,
            priority: 23000,
            size: HEADER + size_of::<burst::Burst>() as u32,
            label: *b"Ence",
        },
    )?;
    burst::start(ram, task, position)?;
    Ok(task)
}

pub(crate) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    joint: u32,
    source: u32,
    burst: bool,
) -> Result<u32> {
    let position = if model != 0 {
        model::joint_point(ram, model, joint)?
    } else {
        ram.read(source)?
    };
    if burst {
        return burst_at(host, ram, position);
    }
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepEnchant),
            alternate: callback(op::DrawEnchant),
            group: 17,
            priority: 23000,
            size: HEADER + size_of::<Enchantment>() as u32,
            label: *b"Ench",
        },
    )?;
    {
        let mut light = |rgba| {
            sphere::create(
                host,
                ram,
                task + HEADER + offset_of!(Enchantment, center) as u32,
                sphere::Light {
                    center: position,
                    radius: 0.,
                    rgba,
                    variant: 0,
                },
            )
        };
        let effect = Enchantment {
            model,
            joint: joint as i16,
            source,
            center: position,
            time: if model != 0 { 60 } else { 30 },
            inner: light(0x20604050)?,
            outer: light(0x10604050)?,
            ..Enchantment::zeroed()
        };
        ram.write(task + HEADER, bytes_of(&effect))?;
    }
    Ok(task)
}

fn frame(ram: &mut Memory<'_>, rng: &mut Random, id: u32, frame: Frame, flags: u32) -> Result<()> {
    if flags & BURST != 0 {
        return burst::frame(ram, rng, id, frame, flags);
    }
    let mut e: Enchantment = ram.read(id + HEADER)?;
    if flags & UPDATE != 0 {
        if flags & END != 0
            || (e.mode == FADE && e.time == 0)
            || (e.model != 0
                && (flags & OUTSIDE_SCENE != 0 || ram.read::<u32>(e.model + 212)? & 0x400 != 0))
        {
            sphere::stop(ram, e.inner)?;
            sphere::stop(ram, e.outer)?;
            return Tasks::destroy(ram, id);
        }
        e.tick(ram, rng, frame.wind_vector(ram)?)?;
        sphere::resize(ram, e.inner, e.radius * 0.6)?;
        sphere::resize(ram, e.outer, e.radius * 1.2)?;
        ram.write(id + HEADER, bytes_of(&e))?;
    }
    frame.draw_views(ram, |view| e.sparks.draw(view))?;
    // Only the sparks use the second viewport.
    frame.primary(ram, |view| {
        for _ in 0..=frame.split {
            e.arcs.draw(view)
        }
    })
}

pub(crate) fn fade(ram: &mut Memory<'_>, id: u32, duration: i16) -> Result<()> {
    if id == 0 {
        return Ok(());
    }
    ram.write(
        id + HEADER + offset_of!(Enchantment, time) as u32,
        bytes_of(&[duration, FADE]),
    )
}
pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &super::story::Scene,
    service: u32,
) -> Result<()> {
    let mut flags = 0;
    if matches!(service, op::StepEnchant | op::StepEnchantBurst) {
        flags |= UPDATE;
    }
    if matches!(service, op::StepEnchantBurst | op::DrawEnchantBurst) {
        flags |= BURST;
    }
    if scene.end {
        flags |= END;
    }
    if !scene.running && ram.read::<i16>(host.layout.stage)? == 6 {
        flags |= OUTSIDE_SCENE;
    }
    frame(ram, &mut host.rng, id, scene.frame, flags)
}
