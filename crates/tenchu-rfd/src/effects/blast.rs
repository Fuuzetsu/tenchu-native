//! Story blasts update haze before fire and keep the two smoke layers
//! alive past the flash. Their draw order also determines sort tie breaks.
pub(crate) mod appear;
pub(crate) mod bursts;
pub(crate) mod columns;
mod debris;
pub(crate) mod spark;
use super::{Material, Point, Vertex, View};
use crate::{
    host::{Host, Memory, op},
    math::{transform, wrap},
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
pub(crate) use debris::{ring, rubble, shimmer};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Sprite {
    point: Vec3,
    velocity: Vec3,
    size: f32,
    tile: u8,
    alpha: u8,
    life: u8,
    phase: u8,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Spark {
    sprite: Sprite,
    angle: f32,
    spin: f32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Blast {
    origin: Vec3,
    extent: f32,
    time: i16,
    pad: i16,
    haze: [Spark; 12],
    fire: [Spark; 20],
    smoke: [Sprite; 20],
    shadows: [Sprite; 12],
}

fn schedule<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    label: [u8; 4],
    size: u32,
    service: u32,
    alternate: u32,
) -> Result<u32> {
    host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            size,
            priority: if service == op::StepRubble {
                7000
            } else {
                23000
            },
            group: 17,
            callback: callback(service),
            alternate: callback(alternate),
        },
    )
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    origin: [f32; 3],
    delay: i16,
    size: f32,
) -> Result<()> {
    let id = schedule(host, ram, *b"cExp", 3080, op::StepBlast, op::DrawBlast)?;
    let mut blast = Blast {
        origin: origin.into(),
        extent: if size == 0. { 30. } else { size },
        time: delay + 90,
        ..Blast::zeroed()
    };
    for p in &mut blast.haze {
        p.sprite.life = 5;
    }
    for p in &mut blast.smoke {
        p.life = 10;
    }
    ram.write(id + 32, bytes_of(&blast))
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    service: u32,
) -> Result<()> {
    let frame = host.cues.effects(ram, host.layout.flags)?;
    let end = ram.read::<u32>(host.sky_data.signals)? & 1 != 0;
    if matches!(service, op::StepWave..=op::DrawSpout) {
        return columns::step(host, ram, task, service, frame, end);
    }
    if matches!(service, op::StepMagicSpark..=op::DrawMagicSmoke) {
        return spark::step(host, ram, task, service, frame, end);
    }
    if matches!(service, op::StepAppear | op::DrawAppear) {
        return appear::step(host, ram, task, frame, end, service == op::StepAppear);
    }
    if matches!(service, op::StepFireBurst..=op::DrawStreaks) {
        return bursts::step(host, ram, task, service, frame, end);
    }
    if !matches!(service, op::StepBlast | op::DrawBlast) {
        return debris::step(host, ram, task, service, frame, end);
    }
    let mut blast = ram.read::<Blast>(task + 32)?;
    if service == op::StepBlast {
        if end || blast.time == 0 {
            return Tasks::destroy(ram, task);
        }
        blast.time -= 1;
        if blast.time > 90 && ram.read::<i16>(host.layout.stage)? != 7 {
            host.lights
                .flash(blast.origin.to_array(), [1., 0.8, 0.], 800.);
        }
        blast.advance(&mut host.rng);
        ram.write(task + 32, bytes_of(&blast))?;
    }
    frame.primary(ram, |view| blast.draw(view))
}

fn offset(rng: &mut Random, size: f32) -> Vec3 {
    Vec3::new(rng.unit() - 0.5, rng.unit() - 0.7, rng.unit() - 0.5) * size
}

impl Blast {
    fn advance(&mut self, rng: &mut Random) {
        for p in &mut self.haze {
            p.step(rng, self.origin, self.extent, self.time, true);
        }
        for p in &mut self.fire {
            p.step(rng, self.origin, self.extent, self.time, false);
        }
        for p in &mut self.smoke {
            p.step(rng, self.origin, self.extent, self.time, false);
        }
        for p in &mut self.shadows {
            p.step(rng, self.origin, self.extent, self.time, true);
        }
    }
    fn draw(&self, view: &mut View) {
        for p in &self.haze {
            p.draw(view, 64.5, 0x707070, Material::Alpha(6), false);
        }
        for (i, p) in self.fire.iter().enumerate() {
            let blend = if i < 10 {
                Material::Alpha(6)
            } else {
                Material::Add(6)
            };
            p.draw(view, 160.5, 0x703010, blend, true);
        }
        for p in &self.smoke {
            p.draw(view, false);
        }
        for p in &self.shadows {
            p.draw(view, true);
        }
    }
}

impl Spark {
    fn step(&mut self, rng: &mut Random, origin: Vec3, extent: f32, time: i16, haze: bool) {
        let p = &mut self.sprite;
        let init = u8::from(haze);
        if p.phase <= init {
            // Haze falls through to the spawn block while its delay is
            // still positive. It spawns a second time on the next tick.
            if haze && p.phase == 0 {
                if p.life > 0 {
                    p.life -= 1;
                } else {
                    p.phase = 1;
                }
            }
            let d = offset(rng, if haze { extent * 1.2 } else { extent });
            p.point = origin + d;
            p.velocity = d * if haze { 0.1 } else { 0.4 };
            self.angle = (rng.unit() - 0.5) * TAU;
            self.spin = (rng.unit() - 0.5) * 0.05;
            p.tile = rng.below(4) as u8;
            p.size = rng.unit() * extent + extent;
            p.alpha = 0;
            p.life = rng.below(if haze { 30 } else { 20 }) as u8;
            p.phase += 1;
        } else {
            p.velocity.y -= 0.05;
            if !haze {
                p.velocity *= 0.9;
            }
            p.point += p.velocity;
            self.angle = wrap(self.angle + self.spin);
            if p.life.is_multiple_of(5) {
                p.tile = (p.tile + 1) & 3;
            }
            p.size += extent * 0.2;
            p.alpha = p.life * 2 + if haze { 10 } else { 40 };
            if p.life != 0 {
                p.life -= 1;
            } else if time >= if haze { 95 } else { 100 } {
                p.phase = init;
            }
        }
    }

    fn draw(&self, view: &mut View, row: f32, rgb: u32, material: Material, cull: bool) {
        let p = &self.sprite;
        if p.phase != 0 && p.life != 0 {
            p.card(
                view,
                Vertex::spinning(self.angle, p.size, p.tile, row, false),
                rgb,
                material,
                cull,
            );
        }
    }
}

impl Sprite {
    fn step(&mut self, rng: &mut Random, origin: Vec3, extent: f32, time: i16, shadow: bool) {
        let init = u8::from(!shadow);
        if self.phase < init {
            if self.life > 0 {
                self.life -= 1;
            } else {
                self.phase = 1;
            }
        } else if self.phase == init {
            let d = offset(rng, extent * 2.);
            self.point = origin + d;
            self.velocity = d * if shadow { 0.01 } else { 0.08 };
            self.tile = rng.below(4) as u8;
            self.size = rng.unit() * extent * 0.5 + if shadow { extent * 0.5 } else { extent };
            self.alpha = 0;
            self.life = rng.below(if shadow { 60 } else { 90 }) as u8;
            self.phase += 1;
        } else {
            if shadow {
                self.velocity.y += 0.1;
                self.velocity *= 0.95;
            } else {
                self.velocity.y -= 0.07;
            }
            self.point += self.velocity;
            if self.life.is_multiple_of(15) && (!shadow || self.tile < 3) {
                self.tile = (self.tile + 1) & 3;
            }
            self.size += extent * 0.2;
            self.alpha = if shadow { self.life * 2 } else { self.life };
            if self.life > 0 {
                self.life -= 1;
            } else if time >= if shadow { 150 } else { 90 } {
                self.phase = init;
            }
        }
    }

    fn draw(&self, view: &mut View, shadow: bool) {
        if self.phase == 0 || self.life == 0 || self.size > 1000. {
            return;
        }
        let (left, top, width, rgb, material) = if shadow {
            (
                f32::from(self.tile % 2) * 64. + 128.5,
                f32::from(self.tile / 2) * 64. + 128.5,
                63.,
                0x707070,
                Material::Subtract(6),
            )
        } else {
            (
                f32::from(self.tile) * 32. + 0.5,
                0.5,
                31.,
                0x0a0a0a,
                Material::Alpha(6),
            )
        };
        let mut vertices = Vertex::square(
            self.size,
            [left, top, left + width, top + width].map(|v| v / 256.),
        );
        for v in &mut vertices {
            v.y = -v.y;
        }
        self.card(view, vertices, rgb, material, shadow);
    }

    fn card(
        &self,
        view: &mut View,
        vertices: [Vertex; 4],
        rgb: u32,
        material: Material,
        cull: bool,
    ) {
        let color = (u32::from(self.alpha) << 24) | rgb;
        if cull {
            view.billboard(self.point, vertices, color, material);
            return;
        }
        // Haze and smoke always submit, including outside the frustum.
        view.place(self.point);
        let depth = transform(&view.camera, view.world[3])[2];
        view.enqueue(
            depth,
            material,
            view.world,
            vertices.map(|v| Point {
                position: [v.x, v.y, 0.],
                color,
                uv: [v.u, v.v],
            }),
        );
    }
}

#[test]
fn haze_spawns_twice_despite_the_initial_five_tick_delay() {
    let mut rng = Random(1);
    let mut haze = Spark::zeroed();
    haze.sprite.life = 5;
    haze.step(&mut rng, Vec3::ZERO, 30., 140, true);
    assert_eq!((haze.sprite.phase, haze.sprite.life), (1, 26));
    haze.step(&mut rng, Vec3::ZERO, 30., 139, true);
    assert_eq!((haze.sprite.phase, haze.sprite.life), (2, 0));
    haze.step(&mut rng, Vec3::ZERO, 30., 138, true);
    assert_eq!(haze.sprite.phase, 1);
    assert_eq!(rng.0, 0x81eb59d1);
}
