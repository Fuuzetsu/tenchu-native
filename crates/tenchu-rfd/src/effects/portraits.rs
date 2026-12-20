//! Smoke, flame and capture distortion in the character selectors.
//! Each layer updates the whole population, then draws the first half.
use super::{Frame, Material, Point, View};
use crate::{
    graphics::{
        packet::{TexturedPacket, fixed},
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    math::{transform, wrap},
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const HAZE: u32 = 1;
const SMOKE: u32 = 2;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Wisp {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    angle: f32,
    spin: f32,
    size: f32,
    tile: u8,
    alpha: u8,
    fade: u8,
    active: u8,
}
impl Wisp {
    fn advance(&mut self, rng: &mut Random) {
        if self.active == 0 {
            *self = Self {
                x: rng.unit() * 640.,
                y: rng.unit() * 448. + 50.,
                dx: (rng.unit() - 0.5) * 0.5,
                dy: (rng.unit() - 1.) * 0.5,
                angle: (rng.unit() - 0.5) * std::f32::consts::TAU,
                spin: (rng.unit() - 0.5) * 0.05,
                tile: rng.below(4) as u8,
                size: rng.unit() * 100. + 150.,
                fade: rng.below(60) as u8,
                alpha: 0,
                active: 1,
            };
            return;
        }
        self.dy -= 0.01;
        self.x += self.dx;
        self.y += self.dy;
        if self.x < -50. || self.x >= 690. || self.y < -50. || self.y >= 498. {
            self.active = 0;
        }
        self.angle = wrap(self.angle + self.spin);
        self.size += 0.01;
        if self.fade != 0 {
            self.fade -= 1;
            self.alpha += 1;
        } else if self.alpha != 0 {
            self.alpha -= 1;
        } else {
            self.active = 0;
        }
    }

    fn draw(&self, queue: &mut Queue, depth: i32) {
        if self.active == 0 {
            return;
        }
        let x = (self.x as i32 + 1728) << 4;
        let y = ((self.y as i32 >> 1) + 1936) << 4;
        let c = fixed(self.angle.cos() * self.size);
        let s = fixed(self.angle.sin() * self.size);
        let u = i16::from(self.tile) * 512 + 8;
        let color = (u32::from(self.alpha / 3) << 24) | 0x3e6478;
        let mut packet = TexturedPacket::rectangle([0; 4], [u, 520, u + 496, 1016], depth, color);
        packet.position = [
            [x - c, y - (s >> 1), depth, 0],
            [x + s, y - (c >> 1), depth, 0],
            [x - s, y + (c >> 1), depth, 0],
            [x + c, y + (s >> 1), depth, 0],
        ];
        queue.textured(&packet, false);
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Layer {
    origin: [f32; 4],
    burst: u32,
    width: f32,
    count: u32,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Particle {
    position: [f32; 3],
    velocity: [f32; 3],
    angle: f32,
    spin: f32,
    size: f32,
    alpha: u8,
    tile: u8,
    active: u8,
    life: u8,
}

impl Particle {
    fn start(&mut self, layer: &Layer, haze: bool, rng: &mut Random) {
        let burst = layer.burst != 0;
        let spread = layer.burst > 9;
        let width = if spread {
            layer.width * 1.13
        } else {
            layer.width
        };
        self.position = [
            layer.origin[0] + (rng.unit() - 0.5) * width,
            layer.origin[1] + (rng.unit() - if spread { 0.1 } else { 1. }),
            layer.origin[2],
        ];
        let scale = if burst { 1.5 } else { 0.5 };
        self.velocity = [
            (rng.unit() - 0.5) * scale,
            (rng.unit() - if spread { 0.8 } else { 0.1 }) * scale,
            0.,
        ];
        if !haze {
            self.angle = (rng.unit() - 0.5) * std::f32::consts::PI;
            self.spin = (rng.unit() - 0.5) * 0.5;
        }
        self.life = rng.below(30) as u8;
        self.size = if burst { 8. } else { 4. };
        self.alpha = if burst {
            rng.below(240) as u8
        } else {
            self.life << 3
        };
        self.tile = rng.below(4) as u8;
        self.active = 1;
    }

    fn step(&mut self, layer: &Layer, haze: bool, wind: [f32; 4], rng: &mut Random) {
        if self.active == 0 {
            self.start(layer, haze, rng);
            return;
        }
        let burst = layer.burst != 0;
        for v in &mut self.velocity {
            *v *= if burst { 0.8 } else { 0.95 };
        }
        self.velocity[1] -= 0.05;
        for ((x, v), w) in self.position.iter_mut().zip(self.velocity).zip(wind) {
            *x += w;
            *x += v;
            if haze {
                *x += v;
            }
        }
        if self.life != 0 {
            self.life -= 1;
        } else {
            self.active = 0;
        }
        if !haze {
            self.angle = wrap(self.angle + self.spin);
            self.size -= if burst { 0.4 } else { 0.08 };
            if self.alpha >= 8 {
                self.alpha -= 8;
            }
        }
        if self.life.is_multiple_of(6) {
            self.tile = (self.tile + 1) % 4;
        }
    }

    fn project(&self, view: &mut View, quad: [[f32; 2]; 4]) -> [[f32; 2]; 4] {
        let [x, y, z] = self.position;
        view.world[3] = [x, -y, z, 1.];
        let [width, height] = view.capture;
        quad.map(|[x, y]| {
            let world = transform(&view.world, [x, y, 0., 1.]);
            let camera = transform(&view.camera, world);
            let [mut u, mut v, _, w] = transform(&view.projection, camera);
            if w != 0. {
                u /= w;
                v /= w;
            }
            [
                width / 4. * u + width / 4.,
                -(height / 2.) * v + height / 2.,
            ]
        })
    }

    fn flame(&self, queue: &mut Queue, view: &mut View, i: u32, count: u32) -> Result<()> {
        let c = self.angle.cos() * self.size;
        let s = self.angle.sin() * self.size;
        let positions = self.project(view, [[-c, -s], [s, -c], [-s, c], [c, s]]);
        let u = (f32::from(self.tile) * 32. + 0.5) / 256.;
        let color = (u32::from(self.alpha) << 24)
            | 0x753f19
            | if i.is_multiple_of(3) { 0x0f0f0f } else { 0 };
        queue.select(6)?;
        queue.blend = if i < count / 4 {
            Blend::Translucent
        } else {
            Blend::Additive
        };
        queue.screen_quad(
            positions,
            0xffc00 as f32 / 150994944.,
            color,
            [u, 160.5 / 256., u + 31. / 256., 191.5 / 256.],
        );
        Ok(())
    }

    fn haze(&self, view: &mut View, rng: &mut Random) {
        let r = self.size;
        let corners = [[-r, -r], [r, -r], [-r, r], [r, r]];
        let pixels = self.project(view, corners);
        let points = std::array::from_fn(|i| {
            let [x, y] = corners[i];
            let u = ((rng.unit() - 0.5) * 10. + pixels[i][0]) * 2.;
            let v = (rng.unit() - 0.5) * 10. + pixels[i][1];
            Point {
                position: [x, y, 0.],
                color: 0x80ffffff,
                uv: [u.clamp(0., view.capture[0]), v.clamp(0., view.capture[1])],
            }
        });
        view.enqueue(0., Material::Capture, view.world, points);
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [task, kind, flags, effects]: [u32; 4],
) -> Result<u32> {
    if service == op::HeroLayer {
        let [callback, alternate, origin, width, count] = ram.read::<[u32; 5]>(task)?;
        let (priority, label, size, group) = match kind {
            0 => (28000, *b"life", 0x63dc, 2),
            HAZE => (27000, *b"life", 0x63dc, 2),
            SMOKE => (23000, *b"seSM", 0xdd8, 3),
            _ => return Err("Invalid RFD selector layer".into()),
        };
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate,
                priority,
                label,
                size,
                group,
            },
        )?;
        if kind == SMOKE {
            ram.write(id + 32, bytes_of(&count))?;
        } else {
            if count > 500 {
                return Err("Invalid RFD portrait particle count".into());
            }
            let mut origin = ram.read::<[f32; 4]>(origin)?;
            origin[3] = 1.;
            let layer = Layer {
                origin,
                burst: 15,
                width: f32::from_bits(width),
                count,
            };
            ram.write(id + 32, bytes_of(&layer))?;
        }
        return Ok(id);
    }
    let advance = flags & 1 != 0;
    let stopped = if kind == SMOKE {
        ram.read::<i16>(task + 0xdd4)? != 0
    } else {
        flags & 2 != 0
    };
    if advance && stopped {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    let queue = &mut host.graphics.queue;
    if kind == SMOKE {
        let depth = ram.read::<i32>(task + 32)?;
        let mut wisps = ram.read::<[Wisp; 100]>(task + 40)?;
        if advance {
            for w in &mut wisps {
                w.advance(&mut host.rng);
            }
            ram.write(task + 40, bytes_of(&wisps))?;
        }
        queue.select(6)?;
        queue.blend = Blend::Additive;
        for w in &wisps[..50] {
            w.draw(queue, depth);
        }
        return Ok(0);
    }
    let frame: Frame = ram.read(effects)?;
    let wind = frame.wind_vector(ram)?.unwrap_or_default();
    let mut view = frame.view(ram, 0)?;
    let mut layer: Layer = ram.read(task + 32)?;
    let mut particles = ram.read::<[Particle; 500]>(task + 60)?;
    if advance {
        for p in &mut particles[..layer.count as usize] {
            p.step(&layer, kind == HAZE, wind, &mut host.rng);
        }
        ram.write(task + 60, bytes_of(&particles))?;
    }
    for i in 0..layer.count / 2 {
        let p = &particles[i as usize];
        if kind == HAZE {
            p.haze(&mut view, &mut host.rng);
        } else {
            p.flame(queue, &mut view, i, layer.count)?;
        }
    }
    frame.append(ram, &view)?;
    if advance && layer.burst != 0 {
        layer.burst -= 1;
        ram.write(task + 32, bytes_of(&layer))?;
    }
    Ok(0)
}
