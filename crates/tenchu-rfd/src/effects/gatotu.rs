//! Gatotu charge and release overlap. The smoke task polls its
//! parent's phase until the blade has stopped emitting new particles.
use super::{
    Material, Point, Vertex, View,
    arc::{difference, orient},
    blade::{Blade, Fire, Source, Tint},
    charge::project,
    directed,
    impact::add,
    rites::schedule,
    scatter,
    story::Scene,
    strike::{scale, wire},
    tag,
};
use crate::{
    graphics::packet::argb,
    host::{Host, Memory, op},
    math::{self, IDENTITY},
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Weapon {
    owner: u32,
    model: u32,
    item: u32,
}
impl Weapon {
    fn sample(self, ram: &Memory<'_>) -> Result<[Vector; 2]> {
        let last = ram.read::<u16>(self.item + 166)?.wrapping_sub(1) & 7;
        ram.read(self.item + 664 + u32::from(last) * 32)
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Gatotu {
    weapon: Weapon,
    full: i16,
    slot: i16,
    phase: i16,
    timer: i16,
    life: i16,
    pad: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Glow {
    radius: f32,
    alpha: u8,
    pad: u8,
    phase: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sparks {
    position: [Vector; 10],
    radius: [f32; 10],
    speed: [f32; 10],
    angle: [f32; 10],
    spin: [f32; 10],
    rotation: [Vector; 10],
    alpha: [u8; 10],
    phase: [i16; 10],
    pad: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Charge {
    weapon: Weapon,
    tip: Vector,
    base: Vector,
    release: u32,
    life: i16,
    pad: i16,
    smoke: Fire,
    age: i16,
    gap: i16,
    glow: Glow,
    sparks: Sparks,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Flash {
    center: Vector,
    radius: f32,
    alpha: u8,
    pad: u8,
    age: i16,
    phase: i16,
    tail: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fan {
    points: [Vector; 3],
    phase: i16,
    pad: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Beam {
    end: Vector,
    start: Vector,
    velocity: Vector,
    alpha: u8,
    pad: u8,
    phase: i16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Release {
    weapon: Weapon,
    full: i16,
    pad: i16,
    tip: Vector,
    base: Vector,
    life: i16,
    gap: i16,
    flash: Flash,
    fan: Fan,
    beam: Beam,
}

impl Gatotu {
    fn release<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
        let state = Release {
            weapon: self.weapon,
            full: self.full,
            life: 30,
            ..Release::zeroed()
        };
        schedule(
            host,
            ram,
            *b"GTTt",
            [op::StepGatotuRelease, op::DrawGatotuRelease],
            &state,
        )?;
        self.phase = 1;
        Ok(())
    }
}

pub(crate) fn action<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    slot: u32,
    owner: u32,
) -> Result<u32> {
    let slot = if slot == 2 { 0 } else { slot };
    let address = host.cues.roles.gatotu + slot * 4;
    if op != op::StartGatotu {
        let id = ram.read::<u32>(address)?;
        if id != 0 {
            let mut parent = ram.read::<Gatotu>(id + 32)?;
            if op == op::CancelGatotu {
                parent.phase = 2;
            } else if parent.phase == 0 {
                parent.release(host, ram)?;
            }
            ram.write(id + 32, bytes_of(&parent))?;
        }
        return Ok(0);
    }
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepGatotu),
            alternate: 0,
            priority: 23000,
            group: 17,
            label: *b"Gato",
            size: 32 + size_of::<Gatotu>() as u32,
        },
    )?;
    let weapon = Weapon {
        owner,
        model: owner + 160,
        item: ram.read(owner + 876)?,
    };
    let parent = Gatotu {
        weapon,
        slot: slot as i16,
        timer: 120,
        life: 35,
        ..Gatotu::zeroed()
    };
    ram.write(id + 32, bytes_of(&parent))?;
    let charge = Charge {
        weapon,
        release: id + 48,
        life: 20,
        ..Charge::zeroed()
    };
    schedule(
        host,
        ram,
        *b"GTTt",
        [op::StepGatotuCharge, op::DrawGatotuCharge],
        &charge,
    )?;
    ram.write(address, bytes_of(&id))?;
    Ok(id)
}

fn glow(view: &mut View, center: Vector, r: f32, alpha: u8) {
    let mut quad = Vertex::square(r, [224.5, 64.5, 255.5, 95.5].map(|v| v / 256.));
    for vertex in &mut quad {
        vertex.y = -vertex.y;
    }
    view.billboard(
        Vec3::from_slice(&center),
        quad,
        argb(u32::from(alpha) << 24 | 0x464447),
        Material::Add(6),
    );
}

impl Charge {
    fn advance(&mut self, rng: &mut Random, wind: Option<Vector>, released: bool) {
        if released {
            self.life -= 1;
        }
        self.smoke.particles().advance(
            rng,
            [Blade::new(self.base, self.tip); 2],
            wind,
            Source::Gatotu {
                age: self.age,
                released,
            },
        );
        if self.age < 35 {
            self.age += 1;
        }
        if self.glow.phase == 0 {
            self.glow.radius = 30.;
            self.glow.alpha = 40;
            self.glow.phase = 1;
        }
        self.glow.radius += 0.2;
        if self.life < 20 {
            self.glow.alpha = self.glow.alpha.saturating_sub(2);
        }
        let s = &mut self.sparks;
        for i in 0..10 {
            if s.phase[i] == 0 {
                s.radius[i] = rng.unit() * 60.;
                s.speed[i] = rng.unit() * 2. + 2.;
                s.angle[i] = (rng.unit() - 0.5) * TAU;
                s.spin[i] = (rng.unit() - 0.5) * 0.2;
                s.rotation[i] = scatter(rng, TAU);
                s.phase[i] = 1;
            }
            if s.radius[i] >= s.speed[i] {
                s.radius[i] -= s.speed[i];
            } else if self.life >= 20 {
                s.phase[i] = 0;
            }
            s.angle[i] = math::wrap(s.angle[i] + s.spin[i]);
            s.alpha[i] = (120. - s.radius[i] * 2.) as u8;
            let p = [
                s.angle[i].sin() * s.radius[i],
                0.,
                s.angle[i].cos() * s.radius[i],
                0.,
            ];
            s.position[i] = orient(&mut self.base, p, directed(s.rotation[i], 1.));
        }
    }
    fn draw(&mut self, view: &mut View) {
        self.smoke.particles().draw(view, Tint::Gatotu);
        if self.glow.phase != 0 {
            glow(view, self.base, self.glow.radius, self.glow.alpha);
        }
        for i in 0..10 {
            if self.sparks.phase[i] != 0 {
                glow(view, self.sparks.position[i], 3., self.sparks.alpha[i]);
            }
        }
    }
}

impl Release {
    fn advance(&mut self) {
        if self.life <= 15 {
            let mut side = add(self.base, difference(self.base, self.tip));
            self.fan.points[0] = self.tip;
            side[1] -= 30.;
            self.fan.points[1] = side;
            self.fan.points[2] = add(self.base, difference(self.base, self.tip));
            self.fan.points[2][1] += 30.;
            self.fan.phase = 1;
        }
        let flash = &mut self.flash;
        if flash.phase == 0 {
            flash.radius = 50.;
            flash.phase = 1;
        }
        if flash.age < 10 {
            flash.center = self.base;
            flash.radius -= 5.;
            flash.alpha += 8;
        } else {
            flash.radius += 10.;
            flash.alpha = flash.alpha.saturating_sub(8);
        }
        flash.age += 1;
        if self.full != 0 && self.life <= 15 {
            let beam = &mut self.beam;
            if beam.phase == 0 {
                beam.end = add(self.tip, difference(self.tip, self.base));
                beam.start = self.base;
                beam.velocity = scale(difference(beam.end, beam.start), 0.1);
                beam.alpha = 128;
                beam.phase = 1;
            } else {
                if self.life > 10 {
                    beam.end = add(beam.end, beam.velocity);
                }
                if self.life <= 5 {
                    beam.alpha = (self.life * 20) as u8;
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        if self.fan.phase != 0 {
            let divisor = if view.split { 2. } else { 1. };
            let mut center = [0., 0., 0., 1.];
            let face = [0, 1, 2].map(|i| {
                let [x, y, z, _] = self.fan.points[i];
                let (u, v, _) = project(view, &IDENTITY, [x, -y, z, 1.]);
                center[0] += x;
                center[1] -= y;
                center[2] += z;
                Point {
                    position: [x, -y, z],
                    color: if i == 0 { 0x80ffffff } else { 0xffffff },
                    uv: [u * 2. / divisor + 5., v + 5.],
                }
            });
            for v in &mut center[..3] {
                *v /= 3.;
            }
            let (depth, reject) = view.test_point(math::transform(&IDENTITY, center));
            if !reject {
                let start = view.header(depth, tag::CAPTURE_STRIP, None, IDENTITY);
                view.words.extend_from_slice(cast_slice(&face));
                view.words.push(3);
                view.words[start] = (view.words.len() - start) as u32;
            }
        }
        if self.flash.phase != 0 {
            glow(view, self.flash.center, self.flash.radius, self.flash.alpha);
        }
        if self.beam.phase != 0 {
            let mut center = [0., 0., 0., 1.];
            let quad = [0, 1, 2, 3].map(|i| {
                let [x, y, z, _] = [self.beam.end, self.beam.start][i / 2];
                let y = -y + [-20., 20.][i % 2];
                let a = if i < 2 { self.beam.alpha } else { 0 };
                center[0] += x;
                center[1] += y;
                center[2] += z;
                Point {
                    position: [x, y, z],
                    color: u32::from(a) << 24 | 0x808080,
                    uv: [[255.5, 128.5][i / 2] / 256., [240.5, 255.5][i % 2] / 256.],
                }
            });
            for c in &mut center[..3] {
                *c /= 4.;
            }
            let (depth, reject) = view.test_point(math::transform(&IDENTITY, center));
            if !reject {
                view.enqueue(depth, Material::Alpha(8), IDENTITY, quad);
            }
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
    match service {
        op::StepGatotu => {
            let mut g = ram.read::<Gatotu>(id + 32)?;
            if scene.end || g.life == 0 || ram.read::<u32>(g.weapon.model + 212)? & 0x400 != 0 {
                ram.write(host.cues.roles.gatotu + g.slot as u32 * 4, &[0; 4])?;
                Tasks::destroy(ram, id)?;
                return Ok(false);
            }
            match g.phase {
                0 if g.timer != 0 => g.timer -= 1,
                0 => {
                    g.full += 1;
                    g.release(host, ram)?;
                }
                1 => g.life -= 1,
                _ => g.life = 0,
            }
            ram.write(id + 32, bytes_of(&g))?;
        }
        op::StepGatotuCharge | op::DrawGatotuCharge => {
            let mut charge = ram.read::<Charge>(id + 32)?;
            if service == op::StepGatotuCharge {
                if scene.end || charge.life == 0 {
                    Tasks::destroy(ram, id)?;
                    return Ok(false);
                }
                [charge.base, charge.tip] = charge.weapon.sample(ram)?;
                let released = ram.read::<i16>(charge.release)? != 0;
                charge.advance(&mut host.rng, scene.frame.wind_vector(ram)?, released);
                ram.write(id + 32, bytes_of(&charge))?;
            }
            scene.frame.draw_views(ram, |view| charge.draw(view))?;
        }
        _ => {
            let mut release = ram.read::<Release>(id + 32)?;
            if service == op::StepGatotuRelease {
                if scene.end || release.life == 0 {
                    Tasks::destroy(ram, id)?;
                    return Ok(false);
                }
                [release.base, release.tip] = release.weapon.sample(ram)?;
                release.life -= 1;
                if matches!(release.life, 15 | 10 | 5) {
                    let model = release.weapon.model;
                    wire(host, ram, ram.read(model + 112)?, [0., -1., 0., 0.], model)?;
                }
                release.advance();
                ram.write(id + 32, bytes_of(&release))?;
            }
            scene.frame.draw_views(ram, |view| release.draw(view))?;
            return Ok(release.fan.phase != 0);
        }
    }
    Ok(false)
}
