//! Joint-mounted lights and the wand's flare. Glow tasks read their
//! centers by address until stopped by the owning scene effect.
use super::{
    Frame, Material, Point, View,
    impact::add,
    scatter,
    sphere::{self, Light},
};
use crate::{
    host::{Host, Memory, op},
    math,
    model::{self, weapons},
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::TAU;
use tenchu_assets::{Result, darkness::lighting::flares::Flares};

type Vector = [f32; 4];
const RADIUS: u32 = 52;
const ALPHA: u32 = 124;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Joint {
    model: u32,
    joint: i16,
    pad: u16,
    center: Vector,
    cut: i16,
    tail: u16,
    glow: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Healing {
    model: u32,
    centers: [Vector; 8],
    glows: [u32; 8],
    color: u32,
    alpha: u8,
    gap: u8,
    phase: i16,
    time: i16,
    tail: i16,
}

impl Joint {
    fn step(self, ram: &mut Memory<'_>, task: u32, kind: u32, stage: u32) -> Result<()> {
        if stage & 0x10000 != 0
            || self.cut != stage as i16
            || ram.read::<u32>(self.model + 212)? & 0x400 != 0
        {
            // Early cancellation of a flash leaves the child running.
            if kind != 2 {
                sphere::stop(ram, self.glow)?;
            }
            return Tasks::destroy(ram, task);
        }
        let center = model::joint_point(ram, self.model, self.joint as u32)?;
        ram.write(task + 40, bytes_of(&center))?;
        let radius = ram.read::<f32>(self.glow + RADIUS)?;
        match kind {
            0 if radius < 20. => sphere::resize(ram, self.glow, radius + 0.5),
            2 if radius < 300. => sphere::resize(ram, self.glow, radius + 20.),
            2 => {
                sphere::stop(ram, self.glow)?;
                Tasks::destroy(ram, task)
            }
            3 if radius < 30. => sphere::resize(ram, self.glow, radius + 0.5),
            _ => Ok(()),
        }
    }
}

impl Healing {
    fn step<S>(
        mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        task: u32,
        stage: u32,
        callbacks: [u32; 2],
    ) -> Result<()> {
        if stage >> 16 != 2 || self.time == 0 || ram.read::<u32>(self.model + 212)? & 0x400 != 0 {
            for glow in self.glows {
                sphere::stop(ram, glow)?;
            }
            return Tasks::destroy(ram, task);
        }
        for (center, joint) in self.centers.iter_mut().zip(host.files.flares.healing) {
            *center = model::joint_point(ram, self.model, joint.into())?;
        }
        ram.write(task + 36, bytes_of(&self.centers))?;
        if self.phase == 0 {
            for (i, glow) in self.glows.iter_mut().enumerate() {
                *glow = sphere::create(
                    host,
                    ram,
                    task + 36 + 16 * i as u32,
                    Light {
                        center: self.centers[i],
                        callbacks,
                        radius: 60.,
                        rgba: self.color,
                        variant: 0,
                    },
                )?;
            }
            self.alpha = 0;
            self.phase = 1;
        } else {
            if self.alpha < 20 && self.time % 3 == 0 {
                self.alpha += 1;
            } else if self.time < 60 {
                self.alpha = (self.time / 3) as u8;
            }
            for glow in self.glows {
                ram.write(glow + ALPHA, &[self.alpha])?;
            }
        }
        self.time = self.time.wrapping_sub(1);
        ram.write(task + 32, bytes_of(&self))
    }
}

pub(super) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    value: u32,
    kind: u32,
    cut: i16,
) -> Result<u32> {
    let callback = callback(match kind {
        0 => op::StepJewel,
        1 | 4 => op::StepJointGlow,
        2 => op::StepBellFlash,
        3 => op::StepBellGrowth,
        _ => op::StepHealing,
    });
    let (label, radius, rgba) = match kind {
        0 => (*b"Jewe", 5., 0x20401030),
        1 => (*b"Jewe", 20., 0x20401030),
        2 => (*b"Bell", 5., 0x10504040),
        3 => (*b"Bell", 5., 0x20504040),
        4 => (*b"Bell", 30., 0x20504040),
        5 => (*b"Heal", 60., 0x404840),
        6 => (*b"Heal", 60., 0x201040),
        _ => return Err("Invalid RFD joint light".into()),
    };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            priority: 23000,
            group: 17,
            label,
            size: if kind < 5 { 64 } else { 208 },
        },
    )?;
    if kind >= 5 {
        let heal = Healing {
            model,
            color: rgba,
            time: value as i16,
            ..Healing::zeroed()
        };
        ram.write(task + 32, bytes_of(&heal))?;
    } else {
        let center = model::joint_point(ram, model, value)?;
        ram.write(task + 40, bytes_of(&center))?;
        let glow = sphere::create(
            host,
            ram,
            task + 40,
            Light {
                callbacks: host.cues.roles.glow,
                center,
                radius,
                rgba,
                variant: 30,
            },
        )?;
        let data = Joint {
            model,
            joint: value as i16,
            center,
            cut,
            glow,
            ..Joint::zeroed()
        };
        ram.write(task + 32, bytes_of(&data))?;
    }
    Ok(task)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Wand {
    item: u32,
    position: Vector,
    phase: i16,
    time: i16,
    cut: i16,
    pad: u16,
    glow: u32,
    particles: [[Vector; 4]; 10],
    velocity: [[Vector; 4]; 10],
    rotations: [Vector; 10],
    alpha: [u8; 10],
    delay: [i16; 10],
    phases: [i16; 10],
    tail: u16,
}

fn offset(point: Vector, rotation: Vector, origin: Option<Vector>) -> Vector {
    let mut m = math::IDENTITY;
    m[3] = point;
    m = math::multiply(m, math::rotation_x(rotation[0]));
    m = math::multiply(m, math::rotation_y(rotation[1]));
    if rotation[2].to_bits() != 0 {
        m = math::multiply(m, math::rotation_z(rotation[2]));
    }
    if let Some([x, y, z, _]) = origin {
        let mut shift = math::IDENTITY;
        shift[3] = [x, y, z, 1.];
        m = math::multiply(m, shift);
    }
    // Both the translation and the final transform use the original corner.
    math::transform(&m, point)
}

impl Wand {
    fn schedule<S>(host: &mut Host<S>, ram: &mut Memory<'_>, item: u32, cut: i16) -> Result<u32> {
        let alternate = callback(op::DrawWand);
        let callback = callback(op::StepWand);
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate,
                priority: 23000,
                group: 17,
                label: *b"TWan",
                size: 32 + size_of::<Self>() as u32,
            },
        )?;
        let position = weapons::trail_pair(ram, item, true)?[1];
        ram.write(task + 36, bytes_of(&position))?;
        let glow = sphere::create(
            host,
            ram,
            task + 36,
            Light {
                callbacks: host.cues.roles.glow,
                center: position,
                radius: 10.,
                rgba: 0x20504050,
                variant: 30,
            },
        )?;
        let wand = Self {
            item,
            position,
            time: 60,
            cut,
            glow,
            ..Self::zeroed()
        };
        ram.write(task + 32, bytes_of(&wand))?;
        Ok(task)
    }

    fn advance(&mut self, rng: &mut Random, tables: &Flares) {
        for i in 0..10 {
            match self.phases[i] {
                0 => {
                    let mut rotation = scatter(rng, TAU);
                    rotation[3] = 1.;
                    self.rotations[i] = rotation;
                    self.particles[i] = tables
                        .corners
                        .map(|p| offset(p, rotation, Some(self.position)));
                    self.velocity[i] = tables.velocity.map(|v| offset(v, rotation, None));
                    self.alpha[i] = 96;
                    self.delay[i] = rng.below(10) as i16;
                    self.phases[i] = 1;
                }
                1 if self.delay[i] != 0 => self.delay[i] -= 1,
                1 => self.phases[i] = 2,
                2 => {
                    for (p, v) in self.particles[i].iter_mut().zip(&mut self.velocity[i]) {
                        for n in &mut v[..3] {
                            *n *= 0.8;
                        }
                        v[3] = 0.;
                        *p = add(*p, *v);
                    }
                    let alpha = self.alpha[i];
                    self.alpha[i] = if alpha > 12 {
                        alpha - 4
                    } else {
                        alpha.saturating_sub(1)
                    };
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View) {
        let mut world = view.inverse_camera();
        world[3][3] = 1.;
        // The visibility test uses the origin.
        let center = math::transform(&world, [0., 0., 0., 1.]);
        for i in 0..10 {
            if self.alpha[i] == 0 {
                continue;
            }
            let (depth, outside) = view.test_point(center);
            if outside {
                continue;
            }
            let vertices = std::array::from_fn(|j| {
                let [x, y, z, _] = self.particles[i][j];
                Point {
                    position: [x, -y, z],
                    color: u32::from(self.alpha[i]) << 24 | 0xffffff,
                    uv: [[192.5, 223.5][j % 2] / 256., [32.5, 63.5][j / 2] / 256.],
                }
            });
            view.enqueue(depth, Material::Subtract(6), world, vertices);
        }
    }

    fn step<S>(
        mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        task: u32,
        cut: i16,
        frame: Frame,
        flags: u32,
    ) -> Result<u32> {
        let mut flare = 0;
        if flags & 1 != 0 {
            if flags & 2 != 0 || self.time == 0 || self.cut != cut {
                sphere::stop(ram, self.glow)?;
                Tasks::destroy(ram, task)?;
                return Ok(0);
            }
            self.position = weapons::trail_pair(ram, self.item, true)?[1];
            ram.write(task + 36, bytes_of(&self.position))?;
            if self.phase == 0 {
                let radius = ram.read::<f32>(self.glow + RADIUS)?;
                if radius < 200. {
                    sphere::resize(ram, self.glow, radius + 4.)?;
                    let alpha = ram.read::<u8>(self.glow + ALPHA)?.wrapping_add(2);
                    ram.write(self.glow + ALPHA, &[alpha])?;
                    let power = f32::from(alpha) / 128.;
                    frame.project_flare(ram, &host.files.flares, 0x80000006, power, task + 36)?;
                    flare = 1;
                } else {
                    self.phase = 1;
                }
            }
            self.time -= 1;
            self.advance(&mut host.rng, &host.files.flares);
            ram.write(task + 32, bytes_of(&self))?;
        }
        frame.primary(ram, |view| self.draw(view))?;
        Ok(flare)
    }
}

pub(super) fn wand<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    item: u32,
    cut: i16,
) -> Result<u32> {
    Wand::schedule(host, ram, item, cut)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    service: u32,
    scene: &super::story::Scene,
) -> Result<bool> {
    let state = u32::from(scene.cut as u16)
        | (u32::from(scene.end) << 16)
        | (u32::from(scene.running) << 17);
    match service {
        op::StepHealing => {
            ram.read::<Healing>(task + 32)?
                .step(host, ram, task, state, host.cues.roles.glow)?
        }
        op::StepWand | op::DrawWand => {
            let flags = u32::from(service == op::StepWand) | u32::from(scene.end) << 1;
            return Ok(ram.read::<Wand>(task + 32)?.step(
                host,
                ram,
                task,
                scene.cut,
                scene.frame,
                flags,
            )? != 0);
        }
        _ => {
            let kind = match service {
                op::StepJewel => 0,
                op::StepBellFlash => 2,
                op::StepBellGrowth => 3,
                _ => 1,
            };
            ram.read::<Joint>(task + 32)?.step(ram, task, kind, state)?;
        }
    }
    Ok(false)
}
