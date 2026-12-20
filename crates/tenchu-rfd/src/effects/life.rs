//! Stage story emitters from life_motion.cpp, life_particles.inl and life_draw.cpp.
use super::{Material, Vertex, View};
use crate::{
    host::{Host, Memory, op},
    math::wrap,
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

const STARTING: i16 = 0;
const STEADY: i16 = 1;
const STOPPING: i16 = 2;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Particle {
    position: Vec3,
    velocity: Vec3,
    angle: f32,
    spin: f32,
    size: f32,
    alpha: u8,
    tile: u8,
    timer: u8,
    active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Life {
    mystic: u32,
    origin: [f32; 4],
    life: i16,
    mode: i16,
    sparks: [Particle; 40],
    smoke: [Particle; 20],
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [x, y, z]: [f32; 3],
    steady: bool,
    mystic: bool,
) -> Result<u32> {
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepLife),
            alternate: callback(op::DrawLife),
            label: if mystic { *b"Myst" } else { *b"Life" },
            priority: 23000,
            size: 3176,
            group: 17,
        },
    )?;
    let state = Life {
        origin: [x, y, z, 1.],
        mystic: u32::from(mystic),
        life: if steady { 20 } else { 60 },
        mode: if steady { STEADY } else { STARTING },
        ..Life::zeroed()
    };
    ram.write(task + 32, bytes_of(&state))?;
    Ok(task)
}

pub(crate) fn stop(ram: &mut Memory<'_>, task: u32) -> Result<()> {
    ram.write(task + 52, bytes_of(&[20i16, STOPPING]))
}

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    advance: bool,
) -> Result<()> {
    let mut life = ram.read::<Life>(id + 32)?;
    let frame = host.cues.effects(ram, host.layout.flags)?;
    if advance {
        if ram.read::<u32>(host.sky_data.signals)? & 1 != 0
            || (life.mode == STOPPING && life.life == 0)
            || ram.read::<u32>(host.layout.mission_flags)? & 1 == 0
        {
            return Tasks::destroy(ram, id);
        }
        life.advance(
            &mut host.rng,
            frame.wind(ram)?,
            ram.read::<i16>(host.layout.stage)? == 6,
        );
        ram.write(id + 32, bytes_of(&life))?;
    }
    frame.primary(ram, |view| life.draw(view))
}

impl Life {
    fn advance(&mut self, rng: &mut Random, wind: Option<Vec3>, stage6: bool) {
        if self.mode != STEADY && self.life > 0 {
            self.life -= 1;
        } else {
            self.mode = STEADY;
            self.life = 20;
        }
        let origin = Vec3::from_slice(&self.origin);
        let starting = self.mode == STARTING;
        let burst = starting && self.life > 20;
        let mystic = self.mystic != 0;
        let half = stage6 && !mystic;
        for p in &mut self.sparks {
            if p.active == 0 {
                if starting && self.life > 30 {
                    continue;
                }
                let (width, height, bias, size) = match (mystic, burst) {
                    (true, true) => (12., 12., 0.8, 30.),
                    (true, false) => (3., 4., 0.8, 24.),
                    (false, true) => (4., 4., 0.9, 6.),
                    (false, false) => (0.5, 0.5, 1., 4.),
                };
                let d = Vec3::new(
                    (rng.unit() - 0.5) * width,
                    (rng.unit() - bias) * height,
                    (rng.unit() - 0.5) * width,
                );
                p.position = origin + d;
                p.velocity = if half { d * 0.5 } else { d };
                if self.mode == STOPPING {
                    p.velocity *= if mystic { 3. } else { 4. };
                }
                p.angle = (rng.unit() - 0.5) * TAU;
                p.spin = (rng.unit() - 0.5) * 0.5;
                p.size = if half { size * 0.5 } else { size };
                p.tile = rng.below(4) as u8;
                p.alpha = 0;
                p.timer = rng.below(20) as u8;
                if self.mode == STOPPING || self.life < 20 {
                    p.timer = rng.below(i32::from(self.life)) as u8;
                }
                p.active = 1;
            } else {
                p.velocity *= match (starting, mystic) {
                    (false, _) => 0.95,
                    (true, true) => 0.8,
                    (true, false) => 0.6,
                };
                p.velocity.y -= if half { 0.02 } else { 0.05 };
                p.move_particle(wind, if mystic { 0.5 } else { 0.1 });
                p.size -= match (starting, mystic) {
                    (true, true) => 1.5,
                    (true, false) => 0.4,
                    (false, true) => 0.8,
                    (false, false) => 0.08,
                };
                p.alpha = p.timer * 8;
                if p.timer > 0 {
                    p.timer -= 1;
                } else {
                    p.active = 0;
                }
            }
        }
        if mystic {
            return;
        }
        for p in &mut self.smoke {
            if p.active == 0 {
                let d = Vec3::new(
                    (rng.unit() - 0.5) * 0.5,
                    (rng.unit() - 0.9) * if burst { 2. } else { 3. },
                    (rng.unit() - 0.5) * 0.5,
                );
                p.position = origin + d;
                p.velocity = d * 0.5;
                p.angle = (rng.unit() - 0.5) * TAU;
                p.spin = (rng.unit() - 0.5) * 0.1;
                p.size = 1.;
                p.tile = rng.below(4) as u8;
                p.alpha = 0;
                p.timer = rng.below(30) as u8;
                p.active = 1;
            } else {
                p.velocity *= 0.9;
                p.velocity.y -= 0.03;
                p.move_particle(wind, 0.1);
                p.size += 0.4;
                p.alpha = if starting { p.timer * 2 } else { 0 };
                if p.timer > 0 {
                    p.timer -= 1;
                } else if burst {
                    p.active = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        let mystic = self.mystic != 0;
        if self.mode != STARTING || self.life <= 30 {
            for (i, p) in self.sparks.iter().enumerate() {
                if p.timer == 0 || mystic && p.active == 0 {
                    continue;
                }
                let rgb = match (mystic, i % 3) {
                    (true, 0) => 0x305030,
                    (true, _) => 0x306040,
                    (false, 0) => 0x3040b0,
                    (false, _) => 0x2020a0,
                };
                p.draw(view, rgb, 160.5, mystic, Material::Add(6));
            }
        }
        if !mystic {
            for p in &self.smoke {
                if p.alpha != 0 && p.timer != 0 {
                    p.draw(
                        view,
                        if self.mode == STARTING {
                            0x606060
                        } else {
                            0x101010
                        },
                        32.5,
                        false,
                        Material::Alpha(6),
                    );
                }
            }
        }
    }
}

impl Particle {
    fn move_particle(&mut self, wind: Option<Vec3>, factor: f32) {
        if let Some(air) = wind {
            self.position += air * factor;
        }
        self.position += self.velocity;
        self.angle = wrap(self.angle + self.spin);
        if self.timer.is_multiple_of(6) {
            self.tile = (self.tile + 1) & 3;
        }
    }

    fn draw(&self, view: &mut View, rgb: u32, top: f32, flip: bool, material: Material) {
        let rx = self.angle.cos() * self.size;
        let ry = self.angle.sin() * self.size;
        let left = f32::from(self.tile) * 32. + 0.5;
        let vertices = std::array::from_fn(|i| {
            let (x, y) = [(-rx, ry), (ry, rx), (-ry, -rx), (rx, -ry)][i];
            Vertex {
                x,
                y: if flip { -y } else { y },
                u: (left + [0., 31.][i % 2]) / 256.,
                v: (top + [0., 31.][i / 2]) / 256.,
            }
        });
        view.billboard(
            self.position,
            vertices,
            rgb | (u32::from(self.alpha) << 24),
            material,
        );
    }
}
