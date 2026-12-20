//! The two finale layouts use different flare clocks, even on the same stage.
use super::Scene;
use crate::{
    effects::{
        Material, Point, View, arc, directed, enchant, impact::add, scatter, sphere, tag,
        windows::spot,
    },
    host::{Host, Memory, op},
    math::{self, wrap},
    random::Random,
    tasks::{Spec, Tasks, callback},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

type Vector = [f32; 4];
const CORE: Vector = [1500., -1548., 0., 1.];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Gust {
    direction: Vec3,
    cut: i16,
    pad: i16,
    points: [Vec3; 16],
    active: [u8; 16],
}

pub(crate) fn wind<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    direction: [f32; 3],
    cut: i16,
) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepGust),
            alternate: callback(op::DrawGust),
            priority: 23000,
            group: 17,
            size: 676,
            label: *b"PWin",
        },
    )?;
    let gust = Gust {
        direction: direction.into(),
        cut,
        ..Gust::zeroed()
    };
    ram.write(id + 32, bytes_of(&gust))
}
impl Gust {
    fn advance(&mut self, rng: &mut Random, center: Vec3) {
        for (p, active) in self.points.iter_mut().zip(&mut self.active) {
            if *active == 0 {
                let [x, z, y, _] = scatter(rng, 384.);
                *p = center + Vec3::new(x, y, z);
                *active = 1;
            } else {
                *p += self.direction;
                let delta = *p - center;
                if delta.length() > 240. {
                    *p = center + delta;
                    *active = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View, gate: bool, layout: u16) {
        let (uv, color) = if gate {
            ([0.5, 31.5, 0.5, 31.5], 0x40606060)
        } else {
            (
                [0.5, 63.5, 192.5, 255.5],
                if layout == 1 { 0x20606060 } else { 0x60606060 },
            )
        };
        let quad = [[-150., 0.], [0., 150.], [0., -150.], [150., 0.]];
        let points = [0, 1, 2, 3].map(|i| Point {
            position: [quad[i][0], quad[i][1], 0.],
            color,
            uv: [uv[i % 2] / 256., uv[2 + i / 2] / 256.],
        });
        for &p in &self.points {
            let world = view.facing(p);
            let (depth, out) = view.test_point(world[3]);
            if !out {
                view.enqueue(depth, Material::Add(4), world, points);
            }
        }
    }
}

pub(crate) fn energy<S>(host: &mut Host<S>, ram: &mut Memory<'_>, cut: i16) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepEnergy),
            alternate: 0,
            priority: 23000,
            group: 3,
            size: 40,
            label: *b"TeEn",
        },
    )?;
    let light = spot::start(
        host,
        ram,
        spot::Light {
            from: CORE,
            to: [1498., -1138., -684., 1.],
            radii: [100.; 2],
            color: 0x40000080,
        },
    )?;
    ram.write(id + 32, bytes_of(&light))?;
    ram.write(id + 36, bytes_of(&cut))
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Shot {
    position: Vector,
    velocity: Vector,
    glow: u32,
    delay: i16,
    phase: i16,
    time: i16,
    pad: i16,
}

pub(crate) fn shot<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepEndingShot),
            alternate: 0,
            priority: 23000,
            group: 17,
            size: 76,
            label: *b"TeSh",
        },
    )?;
    ram.write(
        id + 32,
        bytes_of(&Shot {
            time: 100,
            ..Shot::zeroed()
        }),
    )
}

fn advance_shot<S>(host: &mut Host<S>, ram: &mut Memory<'_>, id: u32, end: bool) -> Result<()> {
    let mut shot = ram.read::<Shot>(id + 32)?;
    if end || shot.time == 0 {
        enchant::fade(ram, shot.glow, 30)?;
        return Tasks::destroy(ram, id);
    }
    match shot.phase {
        0 => {
            shot.position = [1502., -1147., -1678., 1.];
            shot.velocity = directed(
                arc::difference([1480., -1000., -1800., 1.], shot.position),
                10.,
            );
            ram.write(id + 32, bytes_of(&shot.position))?;
            shot.glow = enchant::create(host, ram, 0, 0, id + 32, false)?;
            shot.delay = 80;
            shot.phase = 1;
        }
        1 if shot.delay != 0 => shot.delay -= 1,
        1 => shot.phase = 2,
        _ => shot.position = add(shot.position, shot.velocity),
    }
    shot.time -= 1;
    ram.write(id + 32, bytes_of(&shot))
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Branch {
    points: [Vector; 8],
    width: [f32; 8],
    life: i16,
    active: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Discharge {
    branches: [Branch; 4],
    time: i16,
    pad: i16,
}
pub(crate) fn discharge<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepDischarge),
            alternate: callback(op::DrawDischarge),
            priority: 23000,
            group: 17,
            size: 804,
            label: *b"Disc",
        },
    )?;
    ram.write(
        id + 32,
        bytes_of(&Discharge {
            time: 300,
            ..Discharge::zeroed()
        }),
    )?;
    sphere::cut::red(ram, host.cut_sphere)
}
impl Branch {
    fn advance(&mut self, rng: &mut Random, time: i16) {
        if self.active == 0 {
            let mut center = CORE;
            let normal = scatter(rng, TAU);
            let mut angle = (rng.unit() - 0.5) * TAU;
            let mut step = wrap(rng.unit() * 0.4 + 0.2);
            let mut r = 20.;
            for p in &mut self.points {
                let mut corner = center;
                corner[0] += angle.sin() * r;
                corner[2] += angle.cos() * r;
                let offset = arc::difference(corner, center);
                *p = arc::orient(&mut center, offset, normal);
                r += r;
                angle = wrap(angle + step);
                step *= rng.unit() * 0.6 + 0.7;
            }
            self.width[0] = 0.1;
            self.width[1..].fill_with(|| rng.unit() * 2. + r * 0.001);
            self.life = (rng.below(3) + 2) as i16;
            self.active = 1;
        } else {
            for p in &mut self.points {
                *p = add(*p, scatter(rng, 40.));
            }
            if self.life != 0 {
                self.life -= 1;
            } else if time >= 10 {
                self.active = 0;
            }
        }
    }
    fn draw(&self, view: &mut View) {
        let start = view.header(0., tag::QUADS_ADD, Some(2), math::IDENTITY);
        let v = (self.life % 2) as f32 * 32. + 128.5;
        for j in 0..7 {
            let quad = [0, 1, 3, 2].map(|i| {
                let k = j + i / 2;
                let [x, y, z, _] = self.points[k];
                Point {
                    position: [x, -y + [-self.width[k], self.width[k]][i % 2], z],
                    uv: [[0.5, 31.5][i % 2] / 256., [v, v + 31.][i / 2] / 256.],
                    color: (((8 - k as u32) * 20) << 24) | 0x6e80b2,
                }
            });
            view.words.extend_from_slice(cast_slice(&quad));
        }
        view.words.push(7);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(crate) enum Lens {
    First,
    SecondA,
    SecondB,
}
pub(crate) fn lens<S>(host: &mut Host<S>, ram: &mut Memory<'_>, kind: Lens) -> Result<()> {
    let (step, draw, size) = match kind {
        Lens::First => (op::StepFirstLens, op::DrawFirstLens, 40),
        Lens::SecondA => (op::StepSecondLens, op::DrawSecondLens, 40),
        Lens::SecondB => (op::StepFinalLens, op::DrawFinalLens, 36),
    };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(step),
            alternate: callback(draw),
            priority: 23001,
            group: 17,
            size,
            label: *b"Endi",
        },
    )?;
    let event = i16::from(ram.read::<i8>(host.sky_data.event)?);
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    ram.write(id + 32, bytes_of(&[event, cut]))?;
    if size == 40 {
        ram.write(id + 36, &[0; 4])?;
    }
    Ok(())
}

fn flare<S>(
    host: &Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    if matches!(service, op::StepFirstLens | op::StepSecondLens) {
        let age = ram.read::<i32>(id + 36)?.wrapping_add(1);
        ram.write(id + 36, bytes_of(&age))?;
    }
    let first = matches!(service, op::StepFirstLens | op::DrawFirstLens);
    let [event, cut] = ram.read::<[i16; 2]>(id + 32)?;
    if scene.end
        || event != i16::from(ram.read::<i8>(host.sky_data.event)?)
        || first && scene.cut != cut
        || ram.read::<u32>(host.layout.mission_flags)? & 0x800 != 0
    {
        return Tasks::destroy(ram, id);
    }
    let frame = ram.read::<i16>(host.layout.frame)?;
    let (pattern, p, strength) = if first {
        let age = ram.read::<i32>(id + 36)?;
        if (4..=19).contains(&age) {
            return Ok(());
        }
        (2, [-0.30874875, -1.7802358, 0.], 1.)
    } else if matches!(service, op::StepSecondLens | op::DrawSecondLens) {
        match scene.cut {
            2 | 3 | 6 | 11 => (3, [-2.7750876, -1.1103512, 0.], 1.),
            // The A variant calculates a fade but passes full strength.
            12 if frame > 250 => (0x80000004, [2250., -1870., -7560.], 1.),
            _ => return Ok(()),
        }
    } else {
        match scene.cut {
            6 => (0x80000005, [1100., -4150., -12000.], 1.),
            24 if frame > 100 => {
                let age = (frame - 330).clamp(0, 10);
                (0x80000005, [700., -3700., -12600.], 1. - age as f32 * 0.1)
            }
            _ => return Ok(()),
        }
    };
    scene
        .frame
        .lens(ram, &host.files.flares, pattern, strength, p.into())?;
    ram.write(host.cues.roles.view, bytes_of(&scene.frame.split))
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    match service {
        op::StepGust | op::DrawGust => {
            let mut gust = ram.read::<Gust>(id + 32)?;
            if service == op::StepGust {
                if scene.end || scene.cut != gust.cut {
                    return Tasks::destroy(ram, id);
                }
                let camera = scene.frame.camera(ram, 0)?;
                let center = camera.eye + normalize(camera.target - camera.eye) * 200.;
                gust.advance(&mut host.rng, center);
                ram.write(id + 32, bytes_of(&gust))?;
            }
            let gate = ram.read::<i16>(host.layout.stage)? == 4;
            let layout = ram.read(host.layout.layout)?;
            scene
                .frame
                .primary(ram, |view| gust.draw(view, gate, layout))
        }
        op::StepEnergy => {
            let light = ram.read::<u32>(id + 32)?;
            if scene.end || scene.cut != ram.read::<i16>(id + 36)? {
                spot::stop(ram, light)?;
                return Tasks::destroy(ram, id);
            }
            if scene.cut >= 5 || scene.cut == 4 && ram.read::<i16>(host.layout.frame)? > 150 {
                spot::spin(ram, light, 0.025)?;
            }
            Ok(())
        }
        op::StepEndingShot => advance_shot(host, ram, id, scene.end || !scene.running),
        op::StepDischarge | op::DrawDischarge => {
            let mut d = ram.read::<Discharge>(id + 32)?;
            if service == op::StepDischarge {
                if scene.end || !scene.running || d.time == 0 {
                    return Tasks::destroy(ram, id);
                }
                for b in &mut d.branches {
                    b.advance(&mut host.rng, d.time);
                }
                d.time -= 1;
                ram.write(id + 32, bytes_of(&d))?;
            }
            scene.frame.primary(ram, |view| {
                for b in &d.branches {
                    b.draw(view);
                }
            })
        }
        _ => flare(host, ram, id, scene, service),
    }
}
