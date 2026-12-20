//! Cold breath and periodic water rings attached to a character. Breath
//! keeps moving off camera. Bubbles advance only on submitted model frames.
use super::{Frame, Material, Point, Vertex, View, story::Scene as Clock};
use crate::{
    host::{Host, Memory, op},
    math, model,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec4;
use tenchu_assets::Result;

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Breath {
    model: u32,
    health: u32,
    mouth: Vector,
    positions: [Vector; 6],
    velocities: [Vector; 6],
    size: [f32; 6],
    alpha: [u8; 6],
    life: [i16; 6],
    delay: [i16; 6],
    phase: [i16; 6],
    interval: i16,
    stop: i16,
    tail: i16,
}

struct Scene {
    frame: Frame,
    render: u32,
    display: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Rings {
    positions: [Vector; 2],
    radius: f32,
    growth: f32,
    drift: Vector,
    count: u8,
    direction: u8,
    life: u8,
    mode: u8,
    tiles: [u8; 2],
    tail: u16,
}

fn add(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|i| a[i] + b[i])
}

impl Breath {
    fn advance<S>(&mut self, host: &mut Host<S>, ram: &Memory<'_>, scene: &Scene) -> Result<()> {
        let rng = &mut host.rng;
        let wind = scene.frame.wind_vector(ram)?;
        for i in 0..6 {
            match self.phase[i] {
                0 => {
                    self.size[i] = rng.unit() * 10.;
                    self.alpha[i] = 0;
                    self.life[i] = (rng.below(20) + 10) as i16;
                    self.delay[i] = rng.below(10) as i16;
                    self.phase[i] = 1;
                }
                1 if self.delay[i] != 0 => self.delay[i] = self.delay[i].wrapping_sub(1),
                1 => {
                    let mouth = model::joint_point(ram, self.model, 11)?;
                    let transform = model::attachment(
                        ram,
                        self.model,
                        11,
                        scene.display,
                        host.files.rig.tables.axes,
                    )?;
                    self.mouth = add(mouth, math::transform(&transform, [0., 4., -15., 0.]));
                    let mut jitter = || (rng.unit() - 0.5) * 6.;
                    self.positions[i] = add(self.mouth, [jitter(), jitter(), jitter(), 0.]);
                    self.velocities[i] =
                        math::transform(&transform, [rng.unit() - 0.5, 0., rng.unit() - 3., 0.]);
                    self.phase[i] = 2;
                }
                2 => {
                    let v = &mut self.velocities[i];
                    v[1] -= 0.1;
                    for component in &mut v[..3] {
                        *component *= 0.85;
                    }
                    self.positions[i] = add(self.positions[i], *v);
                    if let Some(wind) = wind {
                        self.positions[i] = add(self.positions[i], wind);
                    }
                    self.size[i] += 0.5;
                    self.alpha[i] = self.life[i].wrapping_mul(2) as u8;
                    if self.life[i] != 0 {
                        self.life[i] = self.life[i].wrapping_sub(1);
                    } else {
                        self.phase[i] = 3;
                    }
                }
                _ => {}
            }
        }
        if self.interval == 0 {
            self.interval = 120;
            self.phase.fill(0);
        } else {
            self.interval = self.interval.wrapping_sub(1);
        }
        Ok(())
    }

    fn draw(&self, view: &mut View) {
        let uv = [0.5, 192.5, 63.5, 255.5].map(|n| n / 256.);
        for i in 0..6 {
            if self.phase[i] != 0 && self.life[i] != 0 && self.alpha[i] != 0 {
                view.billboard(
                    Vec4::from_array(self.positions[i]).truncate(),
                    Vertex::square(self.size[i], uv),
                    u32::from(self.alpha[i]) << 24 | 0xffffff,
                    Material::Add(4),
                );
            }
        }
    }
}

fn breath<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    clock: &Clock,
    advance: bool,
) -> Result<()> {
    let mut cloud = ram.read::<Breath>(task + 32)?;
    let scene = Scene {
        frame: clock.frame,
        render: ram.read(host.cues.roles.render)?,
        display: ram.read(host.sky_data.display)?,
    };
    if advance {
        if clock.end || cloud.stop != 0 || ram.read::<u32>(cloud.model + 212)? & 0x400 != 0 {
            return Tasks::destroy(ram, task);
        }
        cloud.advance(host, ram, &scene)?;
        ram.write(task + 32, bytes_of(&cloud))?;
    }
    if ram.read::<u32>(cloud.model + 376)? == scene.render && ram.read::<f32>(cloud.health)? > 0. {
        scene.frame.primary(ram, |view| cloud.draw(view))?;
    }
    Ok(())
}

fn bubbles<S>(host: &mut Host<S>, ram: &mut Memory<'_>, task: u32, end: bool) -> Result<()> {
    let stage = ram.read::<u16>(host.layout.stage)?.into();
    let render = ram.read::<u32>(host.cues.roles.render)?;
    let [model, health] = ram.read::<[u32; 2]>(task + 32)?;
    if end || ram.read::<u32>(model + 212)? & 0x400 != 0 {
        Tasks::destroy(ram, task)?;
        return Ok(());
    }
    if ram.read::<u32>(model + 376)? != render || ram.read::<f32>(health)? < 1. {
        return Ok(());
    }
    let mut timer = ram.read::<i16>(task + 40)?.wrapping_add(1);
    if timer >= 20 {
        timer = 0;
    }
    ram.write(task + 40, bytes_of(&timer))?;
    if timer == 0 {
        let position = glam::Vec3::from_array(ram.read(model + 112)?);
        let (region, level) = host
            .terrain
            .water_at(stage, position, &host.files.regions.shallows);
        if region > 0 {
            // waterRegion can report a hit without writing the height.
            let height = level.unwrap_or(host.weather.bubble_height) - 1.;
            host.weather.bubble_height = height;
            Rings::start(host, ram, [model + 112, height.to_bits(), model, 0, 0])?;
        }
    }
    Ok(())
}

impl Rings {
    fn start<S>(
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        [point, height, model, direction, mode]: [u32; 5],
    ) -> Result<()> {
        let y = ram.read::<f32>(point + 4)?;
        let height = f32::from_bits(height);
        if height > y {
            return Ok(());
        }
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: callback(op::StepFootRings),
                alternate: callback(op::DrawFootRings),
                priority: 23000,
                group: 17,
                size: 96,
                label: *b"Foot",
            },
        )?;
        let mut rings = Self {
            direction: direction as u8,
            mode: mode as u8,
            growth: 0.5,
            ..Self::zeroed()
        };
        let delta = height - y;
        rings.positions[0] = model::joint_point(ram, model, 8)?;
        let scale = (rings.positions[0][1] - y) / 90.;
        if delta > 65. * scale {
            rings.life = 40;
            rings.count = 2;
            let joints = if delta > 35. * scale {
                rings.radius = 15.;
                [29, 24]
            } else {
                rings.radius = 30.;
                [28, 23]
            };
            for (p, index) in rings.positions.iter_mut().zip(joints) {
                *p = model::joint_point(ram, model, index)?;
            }
        } else {
            rings.life = 60;
            rings.count = 1;
            rings.radius = 45.;
        }
        for i in 0..rings.count as usize {
            rings.positions[i][1] = height;
            rings.tiles[i] = host.rng.below(4) as u8;
        }
        if direction != 0 {
            let angle = (direction - 1) as f32 * std::f32::consts::FRAC_PI_4;
            rings.drift = [angle.sin(), 0., angle.cos(), 1.];
        }
        ram.write(task + 32, bytes_of(&rings))
    }

    fn draw(&self, view: &mut View) {
        let life = u32::from(self.life);
        let alpha = match (self.count, life) {
            (2, 31..) => (40 - life) * 12,
            (2, _) => life * 4,
            (_, 45..) => (60 - life) * 4,
            _ => life * 2,
        };
        for i in 0..self.count as usize {
            let [x, y, z, _] = self.positions[i];
            let u = f32::from(self.tiles[i]) * 32.;
            let uv = [u + 0.5, 192.5, u + 31.5, 223.5].map(|n| n / 256.);
            let points = Vertex::square(self.radius, uv).map(|v| Point {
                position: [v.x, 0., v.y],
                color: alpha << 24 | 0x151515,
                uv: [v.u, v.v],
            });
            let mut world = math::IDENTITY;
            world[3] = [x, -y, z, 1.];
            let center = math::transform(&world, [0., 0., 0., 1.]);
            let depth = math::transform(&view.camera, center)[2];
            // Unlike the breath sprites, these are queued without a clip test.
            view.enqueue(depth, Material::Add(6), world, points);
        }
    }

    fn step(ram: &mut Memory<'_>, task: u32, scene: &Clock, advance: bool) -> Result<bool> {
        let mut rings = ram.read::<Self>(task + 32)?;
        if advance {
            rings.life = rings.life.wrapping_sub(1);
            rings.radius += rings.growth;
            if rings.direction != 0 {
                for p in &mut rings.positions[..rings.count as usize] {
                    *p = add(*p, rings.drift);
                }
            }
            ram.write(task + 32, bytes_of(&rings))?;
        }
        if scene.end || rings.life == 0 {
            Tasks::destroy(ram, task)?;
            return Ok(false);
        }
        scene.frame.draw_views(ram, |view| rings.draw(view))?;
        Ok(true)
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    match service {
        op::ColdBreath | op::Bubbles => {
            let [model, health, stage, _] = args;
            let (update, alternate, size, label) = if service == op::ColdBreath {
                (
                    op::StepColdBreath,
                    callback(op::DrawColdBreath),
                    320,
                    *b"brea",
                )
            } else {
                if matches!(stage, 26 | 27) {
                    return Ok(0);
                }
                (op::StepBubbles, 0, 44, *b"bubb")
            };
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: callback(update),
                    alternate,
                    priority: 23000,
                    group: 17,
                    size,
                    label,
                },
            )?;
            ram.write(task + 32, bytes_of(&[model, health]))?;
            return Ok(task);
        }
        op::FootRings => Rings::start(host, ram, ram.read(args[0])?)?,
        _ => unreachable!(),
    }
    Ok(0)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Clock,
    service: u32,
) -> Result<bool> {
    match service {
        op::StepColdBreath | op::DrawColdBreath => {
            breath(host, ram, id, scene, service == op::StepColdBreath)?
        }
        op::StepBubbles => bubbles(host, ram, id, scene.end)?,
        op::StepFootRings | op::DrawFootRings => {
            return Rings::step(ram, id, scene, service == op::StepFootRings);
        }
        _ => unreachable!(),
    }
    Ok(false)
}
