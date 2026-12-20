//! A fire burst starts four independent tasks. The plume and smoke only
//! join group 17 on their first emission, after ten ticks in group 2.
use crate::{
    effects::{Frame, Material, Point, View, scatter, tag},
    host::{Host, Memory, op},
    math::{self, wrap},
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Particle {
    point: Vec3,
    velocity: Vec3,
    size: f32,
    angle: f32,
    spin: f32,
    tile: u8,
    remaining: u8,
    alpha: u8,
    active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Streak {
    head: Vec3,
    tail: Vec3,
    velocity: Vec3,
    alpha: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Burst {
    center: Vec3,
    life: i16,
    pad: i16,
}
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Fire,
    Plume,
    Smoke,
}

fn velocity(rng: &mut Random, bias: f32) -> Vec3 {
    Vec3::new(rng.unit() - 0.5, rng.unit() - bias, rng.unit() - 0.5) * 5.
}

impl Layer {
    fn update(self, p: &mut Particle, rng: &mut Random, burst: &Burst) {
        let step = if self == Self::Fire { 0.05 } else { 0.07 };
        let life = burst.life;
        if p.active == 0 {
            p.point = burst.center;
            if self == Self::Smoke {
                p.point += Vec3::from_slice(&scatter(rng, 100.));
            }
            p.velocity = velocity(rng, 0.7);
            if self == Self::Smoke {
                p.velocity.y *= 0.5;
            }
            if self != Self::Fire {
                p.point += p.velocity;
            }
            if self != Self::Smoke {
                p.angle = (rng.unit() - 0.5) * TAU;
                p.spin = (rng.unit() - 0.5) * step;
            }
            p.remaining = rng.below(if self == Self::Fire { 20 } else { 60 }) as u8;
            let size = rng.unit() * 5.;
            p.size = match self {
                Self::Fire => size + 60.,
                Self::Plume => size + 20. + life as f32,
                Self::Smoke => size + 40.,
            };
            p.tile = if self == Self::Plume {
                0
            } else {
                rng.below(4) as u8
            };
            p.alpha = p.remaining + if self == Self::Fire { 40 } else { 0 };
            p.active = 1;
        } else {
            p.velocity.y -= step;
            p.point += p.velocity;
            if self != Self::Smoke {
                p.angle = wrap(p.angle + p.spin);
            }
            p.remaining = p.remaining.saturating_sub(1);
            p.size += 4.;
            if p.remaining
                .is_multiple_of(if self == Self::Fire { 5 } else { 10 })
            {
                p.tile = (p.tile + 1) % 4;
            }
            if self != Self::Smoke || !(60..=110).contains(&life) {
                p.alpha = p.alpha.saturating_sub(1);
            }
            if self == Self::Fire && life < 25 {
                p.alpha = p.alpha.saturating_sub(1);
            }
            let stop = match self {
                Self::Fire => 25,
                Self::Plume => 40,
                Self::Smoke => 110,
            };
            if p.remaining == 0 && life > stop {
                p.active = 0;
            }
        }
    }
    fn batch(self, view: &mut View, particles: &[Particle], add: bool) {
        let (row, rgb) = match self {
            Self::Fire => (96.5, 0x605050),
            Self::Plume => (64.5, 0x686868),
            Self::Smoke => (32.5, 0x0a0a0a),
        };
        let mut center = Vec3::ZERO;
        for p in particles {
            center += Vec3::new(p.point.x, -p.point.y, p.point.z);
        }
        if add {
            center /= 10.;
        } else {
            center *= 1. / particles.len() as f32;
        }
        let mut world = view.world;
        world[3] = center.extend(1.).into();
        let start = if add {
            let (depth, out) = view.test_point(world[3]);
            if out {
                return;
            }
            view.header(depth, tag::QUADS_ADD, Some(6), world)
        } else {
            view.header(0., tag::QUADS, Some(6), world)
        };
        let mut count = 0;
        for p in particles {
            if p.active == 0 || p.remaining == 0 {
                continue;
            }
            let [x, y, z] = p.point.to_array();
            let r = p.size;
            let corners = if self == Self::Smoke {
                [[x - r, -y], [x, -y + r], [x, -y - r], [x + r, -y]]
            } else {
                [
                    [x - r, -y - r],
                    [x - r, -y + r],
                    [x + r, -y - r],
                    [x + r, -y + r],
                ]
            };
            let points = corners.map(|[x, y]| Vec3::new(x, y, z) - center);
            if !add {
                let [a, b, c, d] = points;
                let clip = math::transform(&world, ((a + b + c + d) * 0.25).extend(1.).into());
                if view.test_point(clip).1 {
                    continue;
                }
            }
            let u = (p.tile as f32 * 32. + 0.5) / 256.;
            let quad = [0, 1, 3, 2].map(|i| Point {
                position: points[i].into(),
                color: ((p.alpha as u32) << 24) | rgb,
                uv: [[u, u + 31. / 256.][i % 2], [row, row + 31.][i / 2] / 256.],
            });
            view.words.extend_from_slice(cast_slice(&quad));
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
    }
    fn draw(self, view: &mut View, particles: &[Particle]) {
        let n = particles.len() / 2;
        self.batch(view, &particles[..n], false);
        if self == Self::Fire {
            self.batch(view, &particles[n..], true);
        }
    }
}

impl Streak {
    fn advance(&mut self, rng: &mut Random, center: Vec3, init: bool) {
        if init {
            self.tail = center;
            self.velocity = velocity(rng, 0.8);
            self.head = self.tail + self.velocity;
            self.alpha = 224;
        } else {
            self.tail = self.head;
            self.velocity.y += 0.05;
            self.head += self.velocity;
            if self.alpha > 2 {
                self.alpha -= 2;
            }
        }
    }
    fn draw(&self, view: &mut View) {
        let delta = (self.head - self.tail) * 8.;
        let back = self.tail - delta;
        let point = self.head + delta;
        let [x, y, z] = point.to_array();
        let (depth, _) = view.test_point(point.extend(0.).into());
        let positions = [
            [x, -y, z],
            [back.x, -back.y - 8., z],
            [x, -y - 8., z],
            [back.x, -back.y, z],
        ];
        let colors = [
            (self.alpha << 24) | 0x807070,
            ((self.alpha / 2) << 24) | 0x806060,
        ];
        let quad = [0, 1, 2, 3].map(|i| Point {
            position: positions[i],
            color: colors[i % 2],
            uv: [[0.5, 31.5][i % 2] / 256., [96.5, 127.5][i / 2] / 256.],
        });
        view.enqueue(depth, Material::Add(6), math::IDENTITY, quad);
    }
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, center: Vec3) -> Result<()> {
    for (step, draw, label, size, life) in [
        (op::StepFireBurst, op::DrawFireBurst, *b"aeFi", 1072, 60),
        (op::StepPlume, op::DrawPlume, *b"aeFi", 1072, 80),
        (op::StepHaze, op::DrawHaze, *b"aeSm", 1340, 160),
        (op::StepStreaks, op::DrawStreaks, *b"aeSp", 1508, 240),
    ] {
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: callback(step),
                alternate: callback(draw),
                label,
                size,
                group: 2,
                priority: if life == 160 { 23001 } else { 23000 },
            },
        )?;
        ram.write(
            id + 32,
            bytes_of(&Burst {
                center,
                life,
                pad: 0,
            }),
        )?;
    }
    Ok(())
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
    frame: Frame,
    end: bool,
) -> Result<()> {
    let advance = matches!(
        service,
        op::StepFireBurst | op::StepPlume | op::StepHaze | op::StepStreaks
    );
    let mut burst = ram.read::<Burst>(id + 32)?;
    let life = burst.life;
    if advance {
        if end || life == 0 {
            return Tasks::destroy(ram, id);
        }
        burst.life -= 1;
        ram.write(id + 32, bytes_of(&burst))?;
    }
    let layer = match service {
        op::StepFireBurst | op::DrawFireBurst => Layer::Fire,
        op::StepPlume | op::DrawPlume => Layer::Plume,
        op::StepHaze | op::DrawHaze => Layer::Smoke,
        _ => {
            let mut streaks = ram.read::<[Streak; 30]>(id + 48)?;
            if advance {
                if life == 240 {
                    ram.write(id + 26, &[17])?;
                }
                for streak in &mut streaks {
                    streak.advance(&mut host.rng, burst.center, life == 240);
                }
                ram.write(id + 48, bytes_of(&streaks))?;
            }
            if life == 240 {
                return Ok(());
            }
            return frame.draw_views(ram, |view| {
                for streak in &streaks[..15] {
                    streak.draw(view);
                }
            });
        }
    };
    let (begin, n) = match layer {
        Layer::Fire => (60, 20),
        Layer::Plume => (70, 20),
        Layer::Smoke => (150, 30),
    };
    let mut particles = [Particle::zeroed(); 30];
    let particles = &mut particles[..n];
    let data = bytemuck::cast_slice_mut::<Particle, u8>(particles);
    data.copy_from_slice(&ram.bytes(id + 48, data.len())?);
    if advance && life <= begin {
        if life == begin {
            ram.write(id + 26, &[17])?;
        }
        burst.life = life;
        for p in &mut *particles {
            layer.update(p, &mut host.rng, &burst);
        }
        ram.write(id + 48, cast_slice(particles))?;
    }
    if burst.life <= begin {
        frame.draw_views(ram, |v| layer.draw(v, particles))?;
    }
    Ok(())
}
