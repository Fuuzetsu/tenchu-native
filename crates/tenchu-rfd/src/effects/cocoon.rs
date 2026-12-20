//! Stage nine's cocoon draws rings and mist on view zero. Only the
//! directional flare samples both cameras. Foot effects advance during
//! scene transitions even when the boss and sparks are stationary.
use super::{
    Material, Point, Vertex, View,
    arc::difference,
    directed,
    flare::{Camera, angles},
    impact::add,
    rites::{kekkai, schedule},
    scatter,
    story::Scene,
    strike::scale,
    tag,
};
use crate::{
    graphics::packet::argb,
    host::{Host, Memory, op},
    math::{self, IDENTITY},
    model,
    random::Random,
    tasks::{Spec, Tasks, callback},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_4, PI, TAU};
use tenchu_assets::Result;
type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Boss {
    center: Vector,
    inner: f32,
    outer: f32,
    age: [u8; 3],
    feet: u8,
    position: [Vector; 20],
    active: [u8; 20],
    tile: [u8; 20],
    spawn: u8,
    fading: u8,
    pad: u16,
    color: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Mayu {
    center: Vector,
    point: [[Vector; 12]; 4],
    velocity: [Vector; 4],
    width: [[f32; 12]; 4],
    life: [u8; 4],
    phase: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Foot {
    position: [Vector; 2],
    radius: f32,
    growth: f32,
    velocity: Vector,
    count: u8,
    life: u8,
    mode: u8,
    tile: [u8; 2],
    pad: [u8; 3],
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<u32> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label: *b"St09",
            callback: callback(op::StepStageNine),
            alternate: callback(op::DrawStageNine),
            group: 17,
            priority: 20000,
            size: 32 + size_of::<Boss>() as u32,
        },
    )?;
    let assets = &host.files.ordnance;
    let boss = Boss {
        center: Vec3::from(assets.cocoon_lights[0].position)
            .extend(1.)
            .to_array(),
        age: [0, 40, 80],
        color: 255,
        ..Boss::zeroed()
    };
    ram.write(id + 32, bytes_of(&boss))?;
    let spark = Mayu {
        center: assets.cocoon_centers[1],
        ..Mayu::zeroed()
    };
    schedule(host, ram, *b"MAYU", [op::StepMayu, op::DrawMayu], &spark)?;
    Ok(id)
}

fn direction(a: Vector, b: Vector, speed: f32) -> Vector {
    let mut d = difference(a, b);
    d[3] = b[3];
    directed(d, speed)
}

fn foot<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    p: Vector,
    height: f32,
    model: u32,
    center: Vector,
    mode: u8,
) -> Result<u32> {
    if height > p[1] {
        return Ok(0);
    }
    let height = height - 0.5;
    let delta = height - p[1];
    let root = model::joint_point(ram, model, 8)?;
    let ratio = (root[1] - p[1]) / 90.;
    let mut f = Foot {
        mode,
        growth: 0.7,
        velocity: direction(p, center, 3.),
        ..Foot::zeroed()
    };
    f.velocity[1] = 0.;
    if delta > 60. * ratio {
        f.count = 2;
        f.life = 25;
        let joint = if delta > 30. * ratio {
            f.radius = 15.;
            29
        } else {
            f.radius = 35.;
            28
        };
        f.position = [
            model::joint_point(ram, model, joint)?,
            model::joint_point(ram, model, joint - 5)?,
        ];
    } else {
        f.count = 1;
        f.life = 55;
        f.radius = 50.;
        f.position[0] = root;
    }
    for i in 0..usize::from(f.count) {
        f.position[i][1] = height;
        f.tile[i] = host.rng.below(4) as u8;
    }
    schedule(
        host,
        ram,
        *b"St09",
        [op::StepStageNineFoot, op::DrawStageNineFoot],
        &f,
    )
}

impl Foot {
    fn draw(&self, view: &mut View) {
        let (start, fade, slope) = if self.count > 1 {
            (19, 6, 8)
        } else {
            (39, 16, 4)
        };
        let life = u32::from(self.life);
        let alpha = if life > start {
            (fade - (life - start)) * slope * (start / fade)
        } else {
            life * slope
        };
        for i in 0..usize::from(self.count) {
            let u = f32::from(self.tile[i]) * 32. + 0.5;
            view.horizontal(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(self.radius, [u, 192.5, u + 31., 223.5].map(|v| v / 256.)),
                alpha << 24 | 0x202020,
                Material::Subtract(6),
            );
        }
    }
}

impl Boss {
    fn advance(&mut self, rng: &mut Random, camera: &Camera, flare: Vec3) {
        self.inner = math::wrap(self.inner + 0.0052359877);
        self.outer = math::wrap(self.outer + 0.0034906585);
        let a = self.color >> 24;
        if self.fading == 0 {
            if a < 94 {
                self.color += 2 << 24;
            } else {
                self.fading = 1;
            }
        } else if a > 34 {
            self.color -= 2 << 24;
        } else {
            self.fading = 0;
        }
        for age in &mut self.age {
            *age = (*age + 1) % 121;
        }
        for (active, position) in self.active.iter_mut().zip(&mut self.position) {
            if *active == 0 {
                continue;
            }
            let p = Vec3::from_slice(position);
            let next = normalize(flare - p) * 60. + p;
            *position = next.extend(0.).to_array();
            if flare.distance(next) < 50. {
                *active = 0;
            }
        }
        self.spawn += 1;
        if self.spawn > 2 {
            self.spawn = 0;
            if let Some(i) = self.active.iter().position(|&v| v == 0) {
                self.active[i] = 1;
                let p = normalize(camera.target - camera.eye) * 200. + camera.eye;
                self.position[i] = p.extend(0.).to_array();
                for axis in &mut self.position[i][..3] {
                    *axis += rng.below(400) as f32 - 200.;
                }
                self.tile[i] = rng.below(4) as u8;
            }
        }
    }

    fn rings(&self, view: &mut View) {
        let [x, y, z, _] = self.center;
        let mut world = IDENTITY;
        world[3] = [x, -y, z, 1.];
        let mut ring = |coords: [(f32, f32); 4], uv, color, texture| {
            let points = coords.map(|(x, z)| Vec3::new(x, 0., z));
            kekkai::submit(view, world, points, uv, color, texture, true);
        };
        let r = 500.;
        ring(
            [(-r, r), (r, r), (-r, -r), (r, -r)],
            [225.5, 65.5, 255.5, 95.5],
            argb(self.color),
            6,
        );
        for (angle, radius) in [(self.inner, r), (self.outer, r / 128. * 56.)] {
            let (x, z) = kekkai::offset(angle, radius);
            ring(
                [(x, z), (-z, x), (z, -x), (-x, -z)],
                [128.5, 0.5, 255.5, 127.5],
                0x64400000,
                4,
            );
        }
    }

    fn mist(&self, view: &mut View) {
        // Motion and RNG cover all twenty slots. Only ten reach the queue.
        for i in 0..10 {
            if self.active[i] != 0 {
                let u = f32::from(self.tile[i]) * 32. + 0.5;
                view.billboard(
                    Vec3::from_slice(&self.position[i]),
                    Vertex::square(300., [u, 192.5, u + 31., 223.5].map(|v| v / 256.)),
                    0x10202020,
                    Material::Add(6),
                );
            }
        }
    }
    fn footsteps<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
        self.feet += 1;
        if self.feet <= 6 {
            return Ok(());
        }
        self.feet = 0;
        let clear = ram.read::<u32>(host.cues.roles.clear)?;
        let partner = if clear == 0 {
            0
        } else {
            ram.read::<u32>(clear + 40)?
        };
        for actor in [ram.read::<u32>(host.layout.players)?, partner] {
            if actor == 0 {
                continue;
            }
            let p = ram.read::<Vector>(actor + 600)?;
            let dx = self.center[0] - p[0];
            let dz = self.center[2] - p[2];
            if (dx * dx + dz * dz).sqrt() < 500. {
                foot(host, ram, p, self.center[1], actor + 160, self.center, 0)?;
            }
        }
        Ok(())
    }
}

fn turn(from: f32, mut to: f32) -> f32 {
    if from > 0. && to < 0. {
        to += TAU;
    } else if from < 0. && to > 0. {
        to -= TAU;
    } else {
        return (to - from).abs();
    }
    let delta = (to - from).abs();
    if delta > PI { TAU - delta } else { delta }
}

impl Mayu {
    fn advance(&mut self, rng: &mut Random) {
        for i in 0..4 {
            let points = &mut self.point[i];
            if self.phase[i] == 0 {
                let delta = [
                    (rng.unit() - 0.5) * 200.,
                    (rng.unit() - 0.5) * 200.,
                    rng.unit() * -100.,
                    0.,
                ];
                points[0] = add(self.center, delta);
                self.velocity[i] = direction(points[0], self.center, rng.unit() * 64.);
                for j in 1..12 {
                    points[j] = add(add(points[j - 1], self.velocity[i]), scatter(rng, 32.));
                }
                self.width[i].fill(4.);
                self.life[i] = rng.below(6) as u8 + 6;
                self.phase[i] = 1;
            } else {
                points.copy_within(0..11, 1);
                points[0] = add(add(points[0], self.velocity[i]), scatter(rng, 32.));
                for width in &mut self.width[i][1..11] {
                    *width = rng.unit() + 12.;
                }
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else {
                    self.phase[i] = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..4 {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let points = &self.point[i];
            let mut center = [0., 0., 0., 1.];
            for &[x, y, z, _] in points {
                center[0] += x;
                center[1] -= y;
                center[2] += z;
            }
            for v in &mut center[..3] {
                *v /= 12.;
            }
            let mut world = view.inverse_camera();
            world[3] = center;
            let start = view.header(0., tag::QUADS_SUB, Some(6), world);
            let mut quad = |[x, y, z, _]: Vector| {
                let vertices = [0, 1, 3, 2].map(|j| Point {
                    position: [
                        (-center[0] + x) + [-112., 112.][j % 2],
                        (-center[1] - y) + [-112., 112.][j / 2],
                        -center[2] + z,
                    ],
                    color: 0x04680000,
                    uv: [[64.5, 95.5][j % 2] / 256., [96.5, 127.5][j / 2] / 256.],
                });
                view.words.extend_from_slice(cast_slice(&vertices));
            };
            for (j, &p) in points.iter().enumerate() {
                quad(p);
                // The second flash uses half the displacement itself.
                if j != 0 {
                    quad(scale(difference(p, points[j - 1]), 0.5));
                }
            }
            view.words.push(23);
            view.words[start] = (view.words.len() - start) as u32;
        }
        for i in 0..4 {
            if self.phase[i] == 0 {
                continue;
            }
            let start = view.header(0., tag::QUADS, Some(2), IDENTITY);
            for j in 0..11 {
                let quad = [0, 1, 3, 2].map(|k| {
                    let index = j + k / 2;
                    let [x, y, z, _] = self.point[i][index];
                    let w = self.width[i][index];
                    Point {
                        position: [x + [-w, w][k % 2], -y, z],
                        color: (((12 - index) * 2) as u32) << 24 | 0x808080,
                        uv: [[32.5, 63.5][k % 2] / 256., [128.5, 159.5][k / 2] / 256.],
                    }
                });
                view.words.extend_from_slice(cast_slice(&quad));
            }
            view.words.push(11);
            view.words[start] = (view.words.len() - start) as u32;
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
    let blocked = scene.running || ram.read::<i8>(host.cues.roles.swaps)? != 0;
    if matches!(service, op::StepStageNineFoot | op::DrawStageNineFoot) {
        let mut f = ram.read::<Foot>(id + 32)?;
        if service == op::StepStageNineFoot {
            f.life = f.life.wrapping_sub(1);
            f.radius += f.growth;
            for p in &mut f.position[..usize::from(f.count)] {
                *p = add(*p, f.velocity);
            }
            ram.write(id + 32, bytes_of(&f))?;
        }
        if scene.end || f.life == 0 {
            Tasks::destroy(ram, id)?;
        } else if !blocked {
            // Split screen submits twice to the primary view.
            for _ in 0..=scene.frame.split {
                scene.frame.primary(ram, |view| f.draw(view))?;
            }
        }
        return Ok(false);
    }
    let advance = matches!(service, op::StepStageNine | op::StepMayu);
    if advance {
        if scene.end {
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        if blocked {
            return Ok(false);
        }
    }
    if matches!(service, op::StepMayu | op::DrawMayu) {
        let mut m = ram.read::<Mayu>(id + 32)?;
        if advance {
            m.advance(&mut host.rng);
            ram.write(id + 32, bytes_of(&m))?;
        }
        if ram.read::<i8>(host.sky_data.event)? >= 2 {
            scene.frame.primary(ram, |view| m.draw(view))?;
        }
        return Ok(false);
    }
    let mut boss = ram.read::<Boss>(id + 32)?;
    let camera = scene.frame.camera(ram, 0)?;
    let flare = Vec3::from_slice(&host.files.ordnance.cocoon_centers[0]);
    if advance {
        boss.advance(&mut host.rng, &camera, flare);
    }
    let light = host.files.ordnance.cocoon_lights[usize::from(host.rng.below(6) == 0)];
    host.lights.set(4, light.into());
    scene.frame.primary(ram, |view| boss.rings(view))?;
    let aim = angles(flare - camera.eye);
    let forward = angles(camera.target - camera.eye);
    let distance = turn(aim.x, forward.x).max(turn(aim.y, forward.y));
    if distance < FRAC_PI_4 {
        scene.frame.lens(
            ram,
            &host.files.flares,
            0x80000007,
            1. - distance / FRAC_PI_4,
            flare,
        )?;
    }
    scene.frame.primary(ram, |view| boss.mist(view))?;
    if advance {
        boss.footsteps(host, ram)?;
        ram.write(id + 32, bytes_of(&boss))?;
    }
    Ok(distance < FRAC_PI_4)
}
