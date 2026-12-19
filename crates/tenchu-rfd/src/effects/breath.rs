//! Five breath streams share one task. Stopping the emitter leaves
//! the existing particles in flight for forty more ticks.
use super::{Frame, Material, Vertex, View, impact::add};
use crate::{
    host::{Host, Memory, op},
    math, model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const SLOTS: u32 = 5;
const HEADER: u32 = 32;
const STRIDE: u32 = size_of::<Breath>() as u32;
const ACTIVE: u32 = HEADER + SLOTS * STRIDE;
const LIFE: i16 = 40;
type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Breath {
    model: u32,
    origin: Vector,
    position: [Vector; 60],
    velocity: [Vector; 60],
    angle: [f32; 60],
    spin: [f32; 60],
    size: [f32; 60],
    tile: [i16; 60],
    alpha: [u8; 60],
    timer: [i16; 60],
    life: i16,
    phase: [i16; 60],
    slot: i16,
}

pub(crate) fn start(ram: &mut Memory<'_>, manager: u32, model: u32, duration: i16) -> Result<u32> {
    if manager == 0 {
        return Ok(0);
    }
    for slot in 0..SLOTS {
        let active = manager + ACTIVE + slot * 2;
        if ram.read::<i16>(active)? != 0 {
            continue;
        }
        let id = manager + HEADER + slot * STRIDE;
        let mut flame: Breath = ram.read(id)?;
        flame.model = model;
        flame.life = duration.wrapping_add(LIFE);
        flame.angle.fill(0.);
        flame.spin.fill(0.);
        flame.phase.fill(0);
        flame.slot = slot as i16;
        ram.write(active, bytes_of(&1i16))?;
        ram.write(id, bytes_of(&flame))?;
        return Ok(id);
    }
    Ok(0)
}

pub(crate) fn stop(ram: &mut Memory<'_>, manager: u32, id: u32) -> Result<()> {
    let flame: Breath = ram.read(id)?;
    if ram.read::<i16>(manager + ACTIVE + flame.slot as u32 * 2)? != 0 {
        ram.write(
            id + std::mem::offset_of!(Breath, life) as u32,
            bytes_of(&LIFE),
        )?;
    }
    Ok(())
}

impl Breath {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        for i in 0..60 {
            match self.phase[i] {
                0 => {
                    self.origin = model::joint_point(ram, self.model, 10)?;
                    let yaw: f32 = ram.read(self.model + 132)?;
                    let axis = [-yaw.sin() * 8., 0., -yaw.cos() * 8., 0.];
                    self.position[i] = add(self.origin, axis);
                    self.velocity[i] = add(
                        [
                            (-0.5 + rng.unit()) * 2.,
                            (-0.7 + rng.unit()) * 2.,
                            (-0.5 + rng.unit()) * 2.,
                            0.,
                        ],
                        axis,
                    );
                    self.angle[i] = (-0.5 + rng.unit()) * std::f32::consts::TAU;
                    self.spin[i] = (-0.5 + rng.unit()) * 0.05;
                    self.timer[i] = rng.below(i32::from(LIFE)) as i16;
                    self.size[i] = rng.unit() * 5. + 2.;
                    self.tile[i] = rng.below(4) as i16;
                    let alpha = 20 + self.timer[i] as u8;
                    self.alpha[i] = if i < 30 { 2 * alpha } else { alpha };
                    self.phase[i] = 1;
                }
                1 => {
                    self.velocity[i][1] -= 0.05;
                    self.position[i] = add(self.position[i], self.velocity[i]);
                    self.angle[i] = math::wrap(self.angle[i] + self.spin[i]);
                    if self.timer[i] != 0 {
                        self.timer[i] -= 1;
                    }
                    self.size[i] += 2.;
                    if self.timer[i] % 5 == 0 {
                        self.tile[i] += 1;
                    }
                    if self.tile[i] > 3 {
                        self.tile[i] = 0;
                    }
                    self.alpha[i] = self.alpha[i]
                        .saturating_sub(1 + u8::from(i < 30) + u8::from(self.life < LIFE));
                    if self.timer[i] == 0 && self.life > LIFE {
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn draw(&self, view: &mut View) {
        for i in 0..60 {
            if self.timer[i] == 0 || self.phase[i] == 0 {
                continue;
            }
            let x = self.angle[i].cos() * self.size[i];
            let y = self.angle[i].sin() * self.size[i];
            let left = (f32::from(self.tile[i]) * 32. + 0.5) / 256.;
            let (top, color, material) = match i {
                0..30 => (160.5, 0x703010, Material::Add(6)),
                30..45 => (64.5, 0x707070, Material::Alpha(6)),
                _ => (224.5, 0x484040, Material::Alpha(6)),
            };
            let vertices = std::array::from_fn(|j| Vertex {
                x: [-x, y, -y, x][j],
                y: [-y, -x, x, y][j],
                u: [left, left + 31. / 256.][j % 2],
                v: [top, top + 31.][j / 2] / 256.,
            });
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                vertices,
                (u32::from(self.alpha[i]) << 24) | color,
                material,
            );
        }
    }
}

fn step(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    manager: u32,
    frame: Frame,
    update: bool,
) -> Result<()> {
    for slot in 0..SLOTS {
        let active = manager + ACTIVE + slot * 2;
        if ram.read::<i16>(active)? == 0 {
            continue;
        }
        let id = manager + HEADER + slot * STRIDE;
        let mut flame: Breath = ram.read(id)?;
        if update {
            if flame.life == 0 {
                ram.write(active, bytes_of(&0i16))?;
                continue;
            }
            flame.advance(ram, rng)?;
            flame.life = flame.life.wrapping_sub(1);
            ram.write(id, bytes_of(&flame))?;
        }
        // The split-screen loop emits both copies into player one's queue.
        frame.primary(ram, |view| {
            for _ in 0..=frame.split {
                flame.draw(view)
            }
        })?;
    }
    Ok(())
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match op {
        op::BreathManager => {
            return host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: a,
                    alternate: b,
                    priority: 23000,
                    size: (ACTIVE + SLOTS * 2).next_multiple_of(4),
                    label: *b"MFma",
                    group: 17,
                },
            );
        }
        op::StartBreath => return start(ram, a, b, c as i16),
        op::StopBreath => stop(ram, a, b)?,
        op::BreathFrame if b == 0 => Tasks::destroy(ram, a)?,
        op::BreathFrame => step(ram, &mut host.rng, a, ram.read(b)?, c != 0)?,
        _ => unreachable!(),
    }
    Ok(0)
}
