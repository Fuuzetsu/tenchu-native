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
struct Cloud {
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
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Breath {
    cloud: Cloud,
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
        flame.cloud.model = model;
        flame.life = duration.wrapping_add(LIFE);
        flame.cloud.angle.fill(0.);
        flame.cloud.spin.fill(0.);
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

impl Cloud {
    fn advance(
        &mut self,
        ram: &Memory<'_>,
        rng: &mut Random,
        phases: &mut [i16; 60],
        life: i16,
        poison: bool,
    ) -> Result<()> {
        let (lifetime, spread, growth) = if poison { (60, 3., 4.) } else { (LIFE, 2., 2.) };
        for (i, phase) in phases.iter_mut().enumerate() {
            match *phase {
                0 => {
                    self.origin = model::joint_point(ram, self.model, 10)?;
                    let yaw: f32 = ram.read(self.model + 132)?;
                    let axis = [-yaw.sin() * 8., 0., -yaw.cos() * 8., 0.];
                    self.position[i] = add(self.origin, axis);
                    self.velocity[i] = add(
                        [
                            (-0.5 + rng.unit()) * spread,
                            (-0.7 + rng.unit()) * spread,
                            (-0.5 + rng.unit()) * spread,
                            0.,
                        ],
                        axis,
                    );
                    self.angle[i] = (-0.5 + rng.unit()) * std::f32::consts::TAU;
                    self.spin[i] = (-0.5 + rng.unit()) * 0.05;
                    self.timer[i] = rng.below(i32::from(lifetime)) as i16;
                    self.size[i] = rng.unit() * 5. + 2.;
                    self.tile[i] = rng.below(4) as i16;
                    let alpha = (60 - lifetime) as u8 + self.timer[i] as u8;
                    self.alpha[i] = if i < 30 { 2 * alpha } else { alpha };
                    *phase = 1;
                }
                1 => {
                    self.velocity[i][1] -= 0.05;
                    self.position[i] = add(self.position[i], self.velocity[i]);
                    self.angle[i] = math::wrap(self.angle[i] + self.spin[i]);
                    if self.timer[i] != 0 {
                        self.timer[i] -= 1;
                    }
                    self.size[i] += growth;
                    if self.timer[i] % 5 == 0 {
                        self.tile[i] += 1;
                    }
                    if self.tile[i] > 3 {
                        self.tile[i] = 0;
                    }
                    self.alpha[i] = self.alpha[i]
                        .saturating_sub(1 + u8::from(i < 30) + u8::from(life < lifetime));
                    if self.timer[i] == 0 && life > lifetime {
                        *phase = 0;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn draw(&self, view: &mut View, phases: &[i16; 60], poison: bool) {
        for (i, phase) in phases.iter().enumerate() {
            if self.timer[i] == 0 || *phase == 0 {
                continue;
            }
            let x = self.angle[i].cos() * self.size[i];
            let y = self.angle[i].sin() * self.size[i];
            let left = (f32::from(self.tile[i]) * 32. + 0.5) / 256.;
            let (top, color, material) = match i {
                0..30 if poison => (160.5, 0x104020, Material::Add(6)),
                30..45 if poison => (64.5, 0x101810, Material::Add(6)),
                45.. if poison => (224.5, 0x101810, Material::Add(6)),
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
            flame
                .cloud
                .advance(ram, rng, &mut flame.phase, flame.life, false)?;
            flame.life = flame.life.wrapping_sub(1);
            ram.write(id, bytes_of(&flame))?;
        }
        // The split-screen loop emits both copies into player one's queue.
        frame.primary(ram, |view| {
            for _ in 0..=frame.split {
                flame.cloud.draw(view, &flame.phase, false)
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
        op::BreathFrame if b == 0 => Tasks::destroy(ram, a)?,
        op::BreathFrame => step(ram, &mut host.rng, a, ram.read(b)?, c != 0)?,
        _ => unreachable!(),
    }
    Ok(0)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Poison {
    cloud: Cloud,
    phase: [i16; 60],
    life: i16,
    padding: i16,
}

pub(super) fn poison<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    duration: i16,
) -> Result<u32> {
    let mut mist = Poison::zeroed();
    mist.cloud.model = model;
    mist.life = duration.wrapping_add(60);
    super::rites::schedule(
        host,
        ram,
        *b"Poiz",
        [op::StepPoisonCloud, op::DrawPoisonCloud],
        &mist,
    )
}

pub(super) fn poison_step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &super::story::Scene,
    update: bool,
) -> Result<()> {
    let mut mist = ram.read::<Poison>(id + 32)?;
    if update {
        if scene.end || mist.life == 0 || ram.read::<u32>(mist.cloud.model + 212)? & 0x400 != 0 {
            return Tasks::destroy(ram, id);
        }
        mist.cloud
            .advance(ram, &mut host.rng, &mut mist.phase, mist.life, true)?;
        mist.life = mist.life.wrapping_sub(1);
        ram.write(id + 32, bytes_of(&mist))?;
    }
    scene
        .frame
        .draw_views(ram, |view| mist.cloud.draw(view, &mist.phase, true))
}
