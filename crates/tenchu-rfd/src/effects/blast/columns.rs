//! Rising columns share the launch and braking sequence, but only rocks
//! reject offscreen columns. The wave consumes fresh chip jitter per view.
use super::schedule;
use crate::{
    effects::{Frame, Material, Point, View, scatter, tag},
    graphics::packet::argb,
    host::{Host, Memory, op},
    math::{self, transform},
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Column {
    point: Vec3,
    base: Vec3,
    speed: f32,
    size: f32,
    tile: i16,
    timer: i16,
    alpha: u8,
    active: u8,
    pad: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Chip {
    point: Vec3,
    velocity: Vec3,
    rotation: Vec3,
    timer: i16,
    alpha: u8,
    active: u8,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Wave {
    center: Vec3,
    life: i16,
    pad: i16,
    columns: [Column; 64],
    chips: [Chip; 32],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Rock {
    center: Vec3,
    timer: i16,
    phase: i16,
    life: i16,
    pad: i16,
    columns: [Column; 40],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spout {
    center: [f32; 4],
    radius: f32,
    first: u32,
    second: u32,
    life: i16,
    dim: i16,
    columns: [Column; 32],
}
const _: () = assert!(32 + std::mem::offset_of!(Spout, dim) == 62);

#[derive(Clone, Copy)]
enum Source {
    Wave,
    Rock,
    Spout {
        radius: f32,
        colors: [u32; 2],
        dim: bool,
    },
}

fn scatter_point(rng: &mut Random, radius: f32, height: f32) -> (Vec3, f32) {
    let range = rng.unit() * radius;
    let angle = (rng.unit() - 0.5) * TAU;
    (
        Vec3::new(angle.sin() * range, height, angle.cos() * range),
        range,
    )
}

impl Source {
    fn advance(self, columns: &mut [Column], rng: &mut Random, center: Vec3, life: i16) {
        let (field, y, launch, size, minimum, braking, growth, alpha) = match self {
            Self::Rock => (100., 50., 0.05, 10., 30., 0.3, 1., 2),
            Self::Wave => (200., 50., 0.07, 20., 60., 0.6, 2., 2),
            Self::Spout { radius: r, .. } => {
                (r, r * 0.25, 0.07, r * 0.1, r * 0.3, r * 0.003, r * 0.01, 4)
            }
        };
        for c in columns {
            if c.active == 0 {
                let (offset, range) = scatter_point(rng, field, y);
                c.point = offset + center;
                c.base = c.point;
                c.speed = -(2. * field - range) * launch;
                c.tile = rng.below(4) as i16;
                c.size = rng.unit() * size + minimum;
                c.timer = rng.below(50) as i16;
                c.active = 1;
            } else {
                if c.speed < -braking {
                    c.speed += braking;
                }
                c.point.y += c.speed;
                c.point.y -= growth * 2.;
                c.size += growth;
                c.alpha = c.timer as u8 * alpha;
                if c.timer != 0 {
                    c.timer -= 1;
                } else if life > 50 {
                    c.active = 0;
                }
            }
        }
    }

    fn draw(self, view: &mut View, columns: &[Column]) {
        for (i, c) in columns.iter().enumerate() {
            if c.active == 0 || c.timer == 0 {
                continue;
            }
            let center = (c.point + c.base) * 0.5;
            let mut world = view.facing(center);
            let mut test = world[3];
            let alpha = c.alpha as u32;
            let color = match self {
                Self::Rock => (alpha << 24) | [0x0a050a, 0x202020][i % 2],
                Self::Wave => ((alpha * 2) << 24) | [0x0a000a, 0x202020][i % 2],
                Self::Spout { colors, dim, .. } => {
                    world = math::IDENTITY;
                    world[3] = test;
                    // The spout source overwrites XYZ but never sets the test point's W.
                    test[3] = 0.;
                    test = transform(&world, test);
                    ((alpha >> u32::from(dim)) << 24) | argb(colors[i % 2])
                }
            };
            let (depth, out) = view.test_point(test);
            if matches!(self, Self::Rock) && out {
                continue;
            }
            let u = (c.tile as f32 * 32. + 0.5) / 256.;
            let points = [0, 1, 2, 3].map(|j| {
                let d = [c.point, c.base][j / 2] - center;
                let offset = [-c.size, c.size];
                Point {
                    position: [d.x + offset[j % 2], -d.y * 2. + offset[j / 2], d.z],
                    uv: [u + (j % 2) as f32 * (31. / 256.), [0.5, 31.5][j / 2] / 256.],
                    color,
                }
            });
            view.enqueue(depth, Material::Alpha(6), world, points);
        }
    }
}
impl Chip {
    fn advance(&mut self, rng: &mut Random, center: Vec3, life: i16) {
        if self.active == 0 {
            let (offset, range) = scatter_point(rng, 200., 50.);
            self.point = offset + center;
            self.velocity = Vec3::new(offset.x, -(400. - range), offset.z) * 0.02;
            self.rotation = Vec3::from_slice(&scatter(rng, TAU));
            self.timer = rng.below(50) as i16;
            self.active = 1;
        } else {
            self.velocity.y += 0.2;
            self.point += self.velocity;
            self.point.y -= 4.;
            self.alpha = (self.timer + 50) as u8;
            if self.timer != 0 {
                self.timer -= 1;
            } else if life > 40 {
                self.active = 0;
            }
        }
    }
    fn draw(&self, view: &mut View, rng: &mut Random) {
        if self.active == 0 || self.timer == 0 {
            return;
        }
        let [x, y, z] = self.rotation.to_array();
        let mut world = math::multiply(math::rotation_x(x), math::rotation_y(y));
        if z.to_bits() != 0 {
            world = math::multiply(world, math::rotation_z(z));
        }
        world[3] = self.point.extend(1.).into();
        let points = [[0., 3.], [-2.6, -1.5], [2.6, -1.5]].map(|[x, z]| {
            let [dx, dy, dz, _] = scatter(rng, 2.);
            let [x, y, z, _] = transform(&world, [x + dx, dy, z + dz, 1.]);
            Vec3::new(x, -y, z)
        });
        let [a, b, c] = points;
        let (depth, _) = view.test_point(((a + b + c) / 3.).extend(1.).into());
        let start = view.solid_header(tag::TRIANGLE, depth);
        for (i, p) in points.iter().enumerate() {
            view.words.extend(p.to_array().map(f32::to_bits));
            let color = ((self.alpha as u32 * 2) << 24) | if i == 0 { 0x101010 } else { 0 };
            view.words.push(color);
        }
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(crate) fn wave<S>(host: &mut Host<S>, ram: &mut Memory<'_>, point: [f32; 3]) -> Result<()> {
    let id = schedule(host, ram, *b"Wave", 5524, op::StepWave, op::DrawWave)?;
    ram.write(
        id + 32,
        bytes_of(&Wave {
            center: point.into(),
            life: 70,
            ..Wave::zeroed()
        }),
    )
}

pub(crate) fn spout<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [p, size, first, second]: [u32; 4],
) -> Result<u32> {
    spawn_spout(
        host,
        ram,
        ram.read(p)?,
        f32::from_bits(size),
        [first, second],
        0,
    )
}

pub(in crate::effects) fn spawn_spout<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    center: [f32; 4],
    radius: f32,
    [first, second]: [u32; 2],
    dim: i16,
) -> Result<u32> {
    let id = schedule(host, ram, *b"Spou", 1952, op::StepSpout, op::DrawSpout)?;
    let spout = Spout {
        center,
        radius,
        dim,
        first: first & 0xffffff,
        second: second & 0xffffff,
        life: 70,
        ..Spout::zeroed()
    };
    ram.write(id + 32, bytes_of(&spout))?;
    Ok(id)
}
pub(crate) fn rock<S>(host: &mut Host<S>, ram: &mut Memory<'_>, center: Vec3) -> Result<u32> {
    let id = schedule(host, ram, *b"Rock", 2824, op::StepRock, op::DrawRock)?;
    ram.write(
        id + 456,
        bytes_of(&Rock {
            center,
            life: 90,
            ..Rock::zeroed()
        }),
    )?;
    Ok(id)
}
impl Rock {
    fn advance<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        model: u32,
        end: bool,
    ) -> Result<bool> {
        if end || self.life == 0 {
            self.phase = self.phase.max(100);
        }
        let y = model + 116;
        match self.phase {
            0 => {
                host.load_prop(ram, model, 68, 0)?;
                let mut point = self.center;
                point.y += 200.;
                ram.write(model + 112, bytes_of(&point.extend(1.).to_array()))?;
                self.timer = 5;
                self.phase = 1;
            }
            1..=3 => {
                if self.phase == 2 {
                    let height = ram.read::<f32>(y)? - 20.;
                    ram.write(y, bytes_of(&height))?;
                }
                if self.timer != 0 {
                    self.timer -= 1;
                } else {
                    self.timer = [0, 9, 20, 0][self.phase as usize];
                    self.phase += 1;
                }
            }
            4 => {
                let height = ram.read::<f32>(y)? + 5.;
                ram.write(y, bytes_of(&height))?;
            }
            100 => self.phase = 101,
            _ => {
                host.release_prop(ram, model)?;
                return Ok(false);
            }
        }
        Source::Rock.advance(&mut self.columns, &mut host.rng, self.center, self.life);
        self.life = (self.life - 1).max(0);
        Ok(true)
    }
}

pub(super) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
    frame: Frame,
    end: bool,
) -> Result<()> {
    match service {
        op::StepWave | op::DrawWave => {
            let mut wave = ram.read::<Wave>(id + 32)?;
            if service == op::StepWave {
                if end || wave.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                Source::Wave.advance(&mut wave.columns, &mut host.rng, wave.center, wave.life);
                for chip in &mut wave.chips {
                    chip.advance(&mut host.rng, wave.center, wave.life);
                }
                wave.life -= 1;
                ram.write(id + 32, bytes_of(&wave))?;
            }
            frame.draw_views(ram, |v| Source::Wave.draw(v, &wave.columns))?;
            frame.draw_views(ram, |v| {
                for chip in &wave.chips {
                    chip.draw(v, &mut host.rng);
                }
            })?;
            ram.write(host.cues.roles.view, bytes_of(&frame.split))
        }
        op::StepSpout | op::DrawSpout => {
            let mut spout = ram.read::<Spout>(id + 32)?;
            let source = Source::Spout {
                radius: spout.radius,
                colors: [spout.second, spout.first],
                dim: spout.dim == 1,
            };
            if service == op::StepSpout {
                if end || spout.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                source.advance(
                    &mut spout.columns,
                    &mut host.rng,
                    Vec3::from_slice(&spout.center),
                    spout.life,
                );
                spout.life -= 1;
                ram.write(id + 32, bytes_of(&spout))?;
            }
            frame.draw_views(ram, |v| source.draw(v, &spout.columns))
        }
        _ => {
            let mut rock = ram.read::<Rock>(id + 456)?;
            if service == op::StepRock {
                if !rock.advance(host, ram, id + 48, end)? {
                    return Tasks::destroy(ram, id);
                }
                ram.write(id + 456, bytes_of(&rock))?;
            }
            if (1..100).contains(&rock.phase) {
                host.draw_prop(ram, id + 48, 2)?;
                frame.draw_views(ram, |v| Source::Rock.draw(v, &rock.columns))?;
            }
            Ok(())
        }
    }
}
