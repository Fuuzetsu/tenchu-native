//! The fireworks item and weapon impact sparks share the same particle
//! layout. Updates run in the first view, so the second sees advanced sparks.
mod draw;
mod trail;
use super::{Material, Point, View, story::Scene, tag};
use crate::{
    host::{Host, Memory, op},
    math::{transform, wrap},
    random::Random,
    tasks::{Tasks, callback},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use tenchu_assets::Result;
pub(crate) use trail::start as trail;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Burst {
    count: u32,
    position: Vector,
    start: Vector,
    mid: Vector,
    end: Vector,
    life: f32,
    speed: f32,
    size: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Firework {
    position: Vector,
    start: Vector,
    mid: Vector,
    end: Vector,
    highlight: Vector,
    phase: u16,
    count: u16,
    padding: u32,
    particles: u32,
    angle: f32,
    size: f32,
    alpha: f32,
    scale: f32,
    fade: f32,
    age: i32,
    frame_time: i32,
    duration: i32,
    unused: [u32; 11],
    flags: u32,
    reserved: [u32; 17],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spark {
    position: Vector,
    velocity: Vector,
    progress: f32,
    rate: f32,
    phase: u16,
    pad: u16,
    age: i32,
}

impl Firework {
    fn schedule<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        step: u32,
        draw: u32,
    ) -> Result<u32> {
        let label = if step == op::StepStrikeSparks {
            *b"G-ef"
        } else {
            *b"Fire"
        };
        let id = host.tasks.panel(
            ram,
            &mut host.pool,
            label,
            23000,
            [callback(step), callback(draw)],
            self,
        )?;
        if step != op::StepStrikeSparks {
            let sound = if step == op::StepFirework { 77 } else { 76 };
            host.audio.position_sound(
                ram,
                host.layout.players,
                ram.read(host.layout.stage)?,
                sound,
                Vec3::from_slice(&self.position).to_array(),
            )?;
        }
        host.pool
            .allocate(ram, id + 120, u32::from(self.count) * 48)?;
        self.particles = ram.read(id + 120)?;
        Ok(id)
    }

    fn slots(&self) -> impl Iterator<Item = u32> + use<> {
        let base = self.particles;
        (0..u32::from(self.count)).map(move |i| base + 48 * i)
    }
}
fn burst<S>(host: &mut Host<S>, ram: &mut Memory<'_>, b: Burst) -> Result<u32> {
    let mut effect = Firework {
        position: b.position,
        start: b.start,
        mid: b.mid,
        end: b.end,
        count: b.count.min(100) as u16,
        highlight: (Vec3::from_slice(&b.start) * 1.5).extend(1.).to_array(),
        size: b.size,
        alpha: 220.,
        scale: 0.958,
        fade: 0.85,
        ..Firework::zeroed()
    };
    let id = effect.schedule(host, ram, op::StepFirework, op::DrawFirework)?;
    effect.angle = host.rng.unit() * TAU;
    for addr in effect.slots() {
        let spark = Spark {
            position: b.position,
            velocity: [b.speed, 0., 0., 0.],
            rate: 1. / (host.rng.unit() * 10. + b.life),
            ..Spark::zeroed()
        };
        ram.write(addr, bytes_of(&spark))?;
    }
    ram.write(id + 32, bytes_of(&effect))?;
    Ok(id)
}

pub(crate) fn strike<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    count: u32,
    position: Vector,
    start: Vector,
    end: Vector,
) -> Result<u32> {
    let count = count.min(20) as u16;
    let mut effect = Firework {
        position,
        start,
        end,
        count,
        flags: 0x48,
        highlight: [0.8, 1., 1., 1.],
        size: f32::from(count) + 20.,
        alpha: 220.,
        scale: 1.08,
        fade: 0.88,
        duration: 35,
        ..Firework::zeroed()
    };
    let id = effect.schedule(host, ram, op::StepStrikeSparks, op::DrawStrikeSparks)?;
    effect.angle = host.rng.unit() * TAU - PI;
    for addr in effect.slots() {
        let spark = Spark {
            position,
            age: host.rng.below(5),
            rate: 1. / (host.rng.below(15) + 20) as f32,
            ..Spark::zeroed()
        };
        ram.write(addr, bytes_of(&spark))?;
    }
    ram.write(id + 32, bytes_of(&effect))?;
    Ok(id)
}

impl Spark {
    fn launch(&mut self, rng: &mut Random, strike: bool, size: f32) {
        if self.phase != 0 {
            return;
        }
        if strike {
            self.age -= 1;
            if self.age >= 0 {
                return;
            }
        }
        let elevation = rng.below(360) as f32 / 180. * PI;
        let speed = if strike {
            rng.unit() * 8. + 5.
        } else {
            self.velocity[0]
        };
        let y = elevation.sin() * speed;
        let horizontal = elevation.cos() * speed;
        let heading = rng.below(360) as f32 / 180. * PI;
        let v = Vec3::new(heading.sin() * horizontal, y, heading.cos() * horizontal);
        self.velocity = v.extend(0.).to_array();
        self.phase = 1;
        if !strike {
            self.age = 0;
            let point = Vec3::from_slice(&self.position) + normalize(v) * (size * 0.5);
            self.position = point.extend(0.).to_array();
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    let update = matches!(
        service,
        op::StepFirework | op::StepStrikeSparks | op::StepTrailPuffs
    );
    let mut live = false;
    if !update || !scene.end {
        let mut effect = ram.read::<Firework>(id + 32)?;
        let frame = &scene.frame;
        let mut views = (0..=frame.split)
            .map(|i| frame.view(ram, i as usize))
            .collect::<Result<Vec<_>>>()?;
        let selected = ram.read::<u32>(host.cues.roles.view)? as usize;
        if matches!(service, op::StepTrailPuffs | op::DrawTrailPuffs) {
            live = effect.puffs(host, ram, &mut views, selected, update)?;
        } else {
            let strike = matches!(service, op::StepStrikeSparks | op::DrawStrikeSparks);
            if update && strike {
                for c in &mut effect.highlight[..3] {
                    *c *= 0.85;
                }
                host.lights.flash(
                    Vec3::from_slice(&effect.position).to_array(),
                    Vec3::from_slice(&effect.highlight).to_array(),
                    150.,
                );
            }
            let mut sparks = Vec::with_capacity(effect.count as usize);
            for addr in effect.slots() {
                let mut spark = ram.read::<Spark>(addr)?;
                if update {
                    spark.launch(&mut host.rng, strike, effect.size);
                }
                sparks.push(spark);
            }
            if strike {
                for (screen, view) in views.iter_mut().enumerate() {
                    live |= effect.impact(
                        &host.files.ordnance,
                        &mut sparks,
                        view,
                        update && screen == 0,
                    );
                }
            } else {
                live = effect.burst(host, &mut sparks, &mut views, selected, update);
            }
            if update {
                ram.write(effect.particles, bytemuck::cast_slice(&sparks))?;
            }
        }
        for view in &views {
            frame.append(ram, view)?;
        }
        if update {
            ram.write(id + 32, bytes_of(&effect))?;
        }
    }
    if update && !live {
        host.pool.free(ram, id + 120)?;
        Tasks::destroy(ram, id)?;
    }
    Ok(())
}

pub(crate) fn sky<S>(host: &mut Host<S>, ram: &mut Memory<'_>, position: Vector) -> Result<()> {
    burst(
        host,
        ram,
        Burst {
            count: 300,
            position,
            start: [128., 0., 0., 255.],
            mid: [0., 128., 0., 255.],
            end: [16., 32., 64., 0.],
            life: 80.,
            speed: 40.,
            size: 800.,
        },
    )?;
    burst(
        host,
        ram,
        Burst {
            count: 200,
            position,
            start: [32., 32., 148., 0.],
            mid: [148., 16., 148., 255.],
            end: [64., 120., 16., 0.],
            life: 100.,
            speed: 20.,
            size: 100.,
        },
    )?;
    Ok(())
}
