//! Muzzle flash, delayed smoke and both trails share a firing point,
//! but run as independent tasks. Stop requests shorten only the trails.
mod draw;
mod hit;
pub(crate) mod mc;
pub(crate) use hit::start as impact;

use super::{
    directed,
    impact::{Cloud5, add},
    scatter,
    story::Scene,
};
use crate::{
    host::{Host, Memory, op},
    math, model,
    random::Random,
    tasks::{Spec, Tasks, callback, pair},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::{f32::consts::TAU, mem::offset_of};
use tenchu_assets::Result;

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Flash {
    origin: Vector,
    point: [Vector; 10],
    velocity: [Vector; 10],
    angle: [f32; 10],
    spin: [f32; 10],
    radius: [f32; 10],
    tile: [i16; 10],
    alpha: [u8; 10],
    life: [i16; 10],
    timer: i16,
    phase: [i16; 10],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Cloud10 {
    origin: Vector,
    point: [Vector; 10],
    velocity: [Vector; 10],
    radius: [f32; 10],
    tile: [i16; 10],
    alpha: [u8; 10],
    life: [i16; 10],
    timer: i16,
    phase: [i16; 10],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct SmokeTrail {
    origin: Vector,
    point: [Vector; 20],
    direction: [Vector; 20],
    velocity: [Vector; 20],
    radius: [f32; 20],
    tile: [i16; 20],
    alpha: [u8; 20],
    life: [i16; 20],
    timer: i16,
    phase: [i16; 20],
    pad: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Sparks {
    origin: Vector,
    point: [Vector; 10],
    anchor: [Vector; 10],
    velocity: [Vector; 10],
    timer: i16,
    phase: i16,
}

fn drift(rng: &mut Random) -> Vector {
    [rng.unit() - 0.5, rng.unit() - 0.7, rng.unit() - 0.5, 0.]
}

fn ignite(rng: &mut Random) -> (i16, f32, i16, u8) {
    let life = rng.below(10) as i16;
    (
        life,
        rng.unit() * 5. + 20.,
        rng.below(4) as i16,
        90 + life as u8,
    )
}

fn age(life: &mut i16, tile: &mut i16, interval: i16) {
    if *life != 0 {
        *life -= 1;
    }
    if *life % interval == 0 {
        *tile = (*tile + 1) & 3;
    }
}

fn dim(timer: i16, life: &mut i16, tile: &mut i16, alpha: &mut u8, phase: &mut i16) {
    age(life, tile, 5);
    *alpha = alpha.saturating_sub(if timer < 10 { 2 } else { 1 });
    if *life == 0 && timer > 10 {
        *phase = 0;
    }
}

impl Flash {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..10 {
            match self.phase[i] {
                0 => {
                    self.point[i] = self.origin;
                    self.velocity[i] = add(directed(self.velocity[i], 3.), drift(rng));
                    self.angle[i] = (rng.unit() - 0.5) * TAU;
                    self.spin[i] = (rng.unit() - 0.5) * 0.05;
                    (self.life[i], self.radius[i], self.tile[i], self.alpha[i]) = ignite(rng);
                    self.phase[i] = 1;
                }
                1 => {
                    self.velocity[i][1] -= 0.05;
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    self.angle[i] = math::wrap(self.angle[i] + self.spin[i]);
                    self.radius[i] += 2.;
                    dim(
                        self.timer,
                        &mut self.life[i],
                        &mut self.tile[i],
                        &mut self.alpha[i],
                        &mut self.phase[i],
                    );
                }
                _ => {}
            }
        }
    }
}

impl Cloud5 {
    fn fire_trail(&mut self, rng: &mut Random) {
        for i in 0..5 {
            match self.phase[i] {
                0 => {
                    self.point[i] = add(self.origin, scatter(rng, 20.));
                    self.velocity[i] = directed(self.velocity[i], 5.);
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    (self.life[i], self.radius[i], self.tile[i], self.alpha[i]) = ignite(rng);
                    self.phase[i] = 1;
                }
                1 => {
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    self.radius[i] -= 2.;
                    dim(
                        self.timer,
                        &mut self.life[i],
                        &mut self.tile[i],
                        &mut self.alpha[i],
                        &mut self.phase[i],
                    );
                }
                _ => {}
            }
        }
    }
}

impl Cloud10 {
    fn smoke(&mut self, rng: &mut Random) {
        for i in 0..10 {
            match self.phase[i] {
                0 => {
                    self.point[i] = add(self.origin, scatter(rng, 50.));
                    self.velocity[i] = drift(rng);
                    self.velocity[i][1] *= 0.5;
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    self.life[i] = rng.below(60) as i16;
                    self.radius[i] = rng.unit() * 5. + 10.;
                    self.tile[i] = rng.below(4) as i16;
                    self.alpha[i] = self.life[i] as u8;
                    self.phase[i] = 1;
                }
                1 => {
                    self.velocity[i][1] -= 0.07;
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    age(&mut self.life[i], &mut self.tile[i], 10);
                    self.radius[i] += 2.;
                    if self.timer != 60 {
                        self.alpha[i] = self.alpha[i].saturating_sub(1);
                    }
                    if self.life[i] == 0 && self.timer > 60 {
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
        }
    }
}

impl SmokeTrail {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..20 {
            match self.phase[i] {
                0 => {
                    self.point[i] = add(self.origin, scatter(rng, 20.));
                    self.direction[i] = directed(self.direction[i], 1.);
                    self.point[i] = add(self.point[i], self.direction[i]);
                    self.velocity[i] = add(drift(rng), self.direction[i]);
                    self.life[i] = rng.below(40) as i16;
                    self.radius[i] = rng.unit() * 3. + 5.;
                    self.tile[i] = rng.below(4) as i16;
                    self.alpha[i] = self.life[i] as u8;
                    self.phase[i] = 1;
                }
                1 => {
                    // The next puff inherits all preceding live particles' movement.
                    self.origin = add(self.origin, self.direction[i]);
                    self.velocity[i][1] -= 0.07;
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    age(&mut self.life[i], &mut self.tile[i], 10);
                    self.radius[i] += 2.;
                    self.alpha[i] = self.alpha[i].saturating_sub(1);
                    if self.life[i] == 0 && self.timer > 25 {
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
        }
    }
}

impl Sparks {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..10 {
            if self.phase == 0 {
                self.velocity[i] = directed(self.velocity[i], 5.);
                self.anchor[i] = add(self.anchor[i], scatter(rng, 4.));
                self.point[i] = self.anchor[i];
            }
            self.point[i] = add(self.point[i], self.velocity[i]);
        }
        self.phase = 1;
    }
}

fn schedule<S, T: Pod>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    label: [u8; 4],
    priority: i16,
    [callback, alternate]: [u32; 2],
    state: &T,
) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            priority,
            callback,
            alternate,
            group: 17,
            size: 32 + size_of::<T>() as u32,
        },
    )?;
    ram.write(id + 32, bytes_of(state))
}

fn fire<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    mut forward: Vector,
) -> Result<()> {
    let display = ram.read(host.sky_data.display)?;
    host.stop_gun_trails = false;
    let local = if ram.read::<u16>(model + 216)? == 22 {
        [-44.5537, -0.8063, 16.9351, 1.]
    } else {
        [-17.96358, -6.95063, -0.54375, 1.]
    };
    let basis = model::attachment(ram, model, 5, display, math::IDENTITY)?;
    let mut origin = math::transform(&basis, local);
    if Vec3::from_slice(&forward).length() < 0.00001 {
        let joint = model::joint_point(ram, model, 5)?;
        forward = std::array::from_fn(|i| origin[i] - joint[i]);
    }
    origin[3] = 1.;
    host.gunfire.push(crate::Gunfire::Muzzle {
        position: Vec3::from_slice(&origin),
        direction: Vec3::from_slice(&forward),
    });
    let [flash, smoke, streak, puffs, sparks] = [
        pair(op::StepGunFlash, op::DrawGunFlash),
        pair(op::StepGunSmoke, op::DrawGunSmoke),
        pair(op::StepGunFireTrail, op::DrawGunFireTrail),
        pair(op::StepGunSmokeTrail, op::DrawGunSmokeTrail),
        pair(op::StepGunSparks, op::DrawGunSparks),
    ];
    schedule(
        host,
        ram,
        *b"GunF",
        23000,
        flash,
        &Flash {
            origin,
            velocity: [forward; 10],
            timer: 15,
            ..Flash::zeroed()
        },
    )?;
    schedule(
        host,
        ram,
        *b"GunS",
        23001,
        smoke,
        &Cloud10 {
            origin,
            timer: 110,
            ..Cloud10::zeroed()
        },
    )?;
    forward[3] = 0.;
    schedule(
        host,
        ram,
        *b"GunT",
        23000,
        streak,
        &Cloud5 {
            origin,
            velocity: [forward; 5],
            timer: 15,
            ..Cloud5::zeroed()
        },
    )?;
    schedule(
        host,
        ram,
        *b"GunT",
        23000,
        puffs,
        &SmokeTrail {
            origin,
            direction: [forward; 20],
            timer: 66,
            ..SmokeTrail::zeroed()
        },
    )?;
    schedule(
        host,
        ram,
        *b"GunS",
        23000,
        sparks,
        &Sparks {
            origin,
            anchor: [origin; 10],
            velocity: [forward; 10],
            timer: 5,
            ..Sparks::zeroed()
        },
    )
}

pub(super) fn burst<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    end: bool,
) -> Result<()> {
    let model = ram.read::<u32>(task + 32)?;
    let tick = ram.read::<i16>(task + 36)?;
    let (frames, last) = if ram.read::<u32>(host.layout.flags)? & 0x08000000 != 0 {
        ([62, 73, 84, 95, 114], 115)
    } else {
        ([75, 88, 101, 114, 137], 137)
    };
    if end || tick > last || ram.read::<u32>(model + 212)? & 0x400 != 0 {
        return Tasks::destroy(ram, task);
    }
    if frames.contains(&tick) {
        fire(host, ram, model, [0.; 4])?;
    }
    ram.write(task + 36, bytes_of(&(tick + 1)))
}

fn joint_shot<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [model, joint, input, flash]: [u32; 4],
) -> Result<()> {
    let speed = directed(ram.read(input)?, 10.);
    let distance = if flash != 0 { 2. } else { 4. };
    let [x, y, z, w] = speed;
    let origin = add(
        model::joint_point(ram, model, joint)?,
        [x * distance, y * distance, z * distance, w],
    );
    mc::start(host, ram, origin, speed)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, _, _] = args;
    match op {
        op::GunFire => fire(host, ram, a, ram.read(b)?)?,
        op::EndGunTrails => host.stop_gun_trails = true,
        op::NakSpark => {
            let id = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: callback(op::StepNakSpark),
                    priority: 23000,
                    size: 40,
                    label: *b"NakS",
                    alternate: 0,
                    group: 2,
                },
            )?;
            ram.write(id + 32, bytes_of(&a))?;
            return Ok(id);
        }
        op::JointMcGun => joint_shot(host, ram, args)?,
        op::GunHit => impact(host, ram, ram.read(a)?, b != 0)?,
        _ => unreachable!(),
    }
    Ok(0)
}

pub(super) fn layer<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &super::story::Scene,
    kind: u32,
    update: bool,
) -> Result<bool> {
    let frame = scene.frame;
    let starts = frame.cursors(ram)?;
    let view = if kind < 5 {
        step(host, ram, scene, id, kind, update)?
    } else {
        hit::step(host, ram, scene, id, kind - 5, update)?
    };
    frame.tag(
        ram,
        &mut host.graphics.effects,
        starts,
        crate::EffectLayer::Gunfire,
    )?;
    Ok(view)
}

fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    scene: &Scene,
    id: u32,
    kind: u32,
    update: bool,
) -> Result<bool> {
    let frame = scene.frame;
    let data = id + 32;
    let (offset, visible, stop_at) = match kind {
        0 => (offset_of!(Flash, timer), 15, i16::MAX),
        1 => (offset_of!(Cloud10, timer), 100, i16::MAX),
        2 => (offset_of!(Cloud5, timer), 15, 10),
        3 => (offset_of!(SmokeTrail, timer), 60, 25),
        4 => (offset_of!(Sparks, timer), i16::MAX, i16::MAX),
        _ => unreachable!(),
    };
    let clock = data + offset as u32;
    let timer = ram.read::<i16>(clock)?;
    if update && (scene.end || timer == 0) {
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    let mut set_view = false;
    if timer <= visible {
        match kind {
            0 => {
                let mut flash: Flash = ram.read(data)?;
                if update {
                    flash.advance(&mut host.rng);
                    ram.write(data, bytes_of(&flash))?;
                }
                frame.draw_views(ram, |view| flash.draw(view))?;
            }
            1 => {
                let mut smoke: Cloud10 = ram.read(data)?;
                if update {
                    smoke.smoke(&mut host.rng);
                    ram.write(data, bytes_of(&smoke))?;
                }
                frame.draw_views(ram, |view| smoke.draw(view, super::impact::Style::GunSmoke))?;
            }
            2 => {
                let mut fire: Cloud5 = ram.read(data)?;
                if update {
                    fire.fire_trail(&mut host.rng);
                    ram.write(data, bytes_of(&fire))?;
                }
                frame.draw_views(ram, |view| fire.draw_trail(view))?;
            }
            3 => {
                let mut smoke: SmokeTrail = ram.read(data)?;
                if update {
                    smoke.advance(&mut host.rng);
                    ram.write(data, bytes_of(&smoke))?;
                }
                frame.draw_views(ram, |view| smoke.draw(view))?;
            }
            4 => {
                let mut sparks: Sparks = ram.read(data)?;
                if update {
                    sparks.advance(&mut host.rng);
                    ram.write(data, bytes_of(&sparks))?;
                }
                if sparks.phase != 0 {
                    for (tip, base) in sparks.point.into_iter().zip(sparks.anchor) {
                        host.gunfire.push(crate::Gunfire::Spark {
                            head: Vec3::from_slice(&tip),
                            tail: Vec3::from_slice(&base),
                            alpha: 128,
                        });
                    }
                    frame.draw_views(ram, |view| sparks.draw(view))?;
                    set_view = true;
                }
            }
            _ => unreachable!(),
        }
    }
    if update {
        let mut next = timer.wrapping_sub(1);
        if host.stop_gun_trails {
            next = next.min(stop_at);
        }
        ram.write(clock, bytes_of(&next))?;
    }
    Ok(set_view)
}
