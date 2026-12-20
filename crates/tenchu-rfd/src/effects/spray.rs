//! The first droplet controls the whole spray. A larger life on its
//! siblings delays their appearance, but their motion begins at once.
use super::{Material, Point, Vertex, View, story::Scene};
use crate::{
    WaterContact,
    host::{Host, Memory, op},
    math::IDENTITY,
    random::Random,
    tasks::{Spec, Tasks, callback},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const STANDING: u32 = 0;
const WATER: u32 = 1;
const FINE: u32 = 2;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Spray {
    region: i16,
    pad: i16,
    center: [f32; 4],
    spread: i16,
    reserved: i16,
    position: [[f32; 4]; 4],
    velocity: [[f32; 4]; 4],
    tile: [i16; 4],
    size: [f32; 4],
    alpha: [u8; 4],
    life: [i16; 4],
    phase: i16,
    tail: i16,
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [p, stage, mode, _]: [u32; 4],
) -> Result<()> {
    emit(host, ram, stage, mode, |ram| {
        if mode & 3 == WATER {
            ram.write(p + 12, bytes_of(&1f32))?;
        }
        ram.read(p)
    })
}

pub(crate) fn at<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    stage: u32,
    mode: u32,
    point: [f32; 4],
) -> Result<()> {
    emit(host, ram, stage, mode, |_| Ok(point))
}

pub(super) fn splash<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    point: [f32; 4],
    stage: u32,
) -> Result<()> {
    for kind in [FINE, STANDING] {
        at(host, ram, stage, kind, point)?;
    }
    Ok(())
}

fn emit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    stage: u32,
    mode: u32,
    point: impl FnOnce(&mut Memory<'_>) -> Result<[f32; 4]>,
) -> Result<()> {
    let kind = mode & 3;
    if kind != STANDING
        && !matches!(stage, 0 | 1 | 3..=5 | 12 | 16 | 26 | 28 | 29)
        && !(kind == WATER && stage == 7)
    {
        return Ok(());
    }
    let (update, draw) = match kind {
        STANDING => (op::StepStandingSpray, op::DrawStandingSpray),
        WATER => (op::StepSpray, op::DrawSpray),
        FINE => (op::StepFineSpray, op::DrawSpray),
        _ => return Err("Invalid RFD spray type".into()),
    };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(update),
            alternate: callback(draw),
            priority: 23000,
            group: 17,
            size: 32 + size_of::<Spray>() as u32,
            label: *b"sibu",
        },
    )?;
    let center = task + 36;
    let origin = point(ram)?;
    ram.write(center, bytes_of(&origin))?;
    let height = if kind == FINE && stage != 5 {
        0
    } else {
        center + 4
    };
    let region = host.terrain.water(
        ram,
        &host.files.regions.shallows,
        [center, height, stage, 0],
    )? as i16;
    let mut spray: Spray = ram.read(task + 32)?;
    spray.region = region;
    spray.phase = 0;
    if kind == WATER {
        spray.spread = (mode >> 16) as i16;
    }
    if region == 0 {
        if kind == STANDING {
            spray.life = [0; 4];
        } else {
            spray.life[0] = 0;
        }
    } else {
        let position = Vec3::from_slice(&spray.center);
        let event = match kind {
            STANDING => {
                spray.stagger(&mut host.rng);
                WaterContact::StandingSpray { position }
            }
            WATER => {
                spray.life[0] = 25;
                WaterContact::Spray {
                    position,
                    spread: spray.spread != 0,
                }
            }
            _ => {
                spray.life[0] = 25;
                WaterContact::FineSpray { position }
            }
        };
        host.water_contacts.push(event);
    }
    ram.write(task + 32, bytes_of(&spray))
}

impl Spray {
    fn stagger(&mut self, rng: &mut Random) {
        self.life[0] = 25;
        for life in &mut self.life[1..] {
            *life = rng.below(10) as i16 + 25;
        }
    }

    fn scatter(&mut self, rng: &mut Random, kind: u32) {
        let width = if kind == FINE { 5. } else { 40. };
        for i in 0..4 {
            let mut p = self.center;
            p[0] += (rng.unit() - 0.5) * width;
            p[2] += (rng.unit() - 0.5) * width;
            self.position[i] = p;
            if kind != STANDING {
                let offset = Vec3::from_slice(&p) - Vec3::from_slice(&self.center);
                let (mut velocity, rise) = if kind == FINE {
                    (offset, -3.)
                } else if self.spread == 0 {
                    (normalize(offset) * 2., -5.)
                } else {
                    (offset * 0.4, -4.5)
                };
                velocity.y = rise;
                self.velocity[i] = velocity.extend(p[3] - self.center[3]).to_array();
            }
            self.tile[i] = 0;
            self.size[i] = if kind == FINE { 36. } else { 40. };
            self.alpha[i] = if kind == STANDING { 120 } else { 45 };
        }
        if kind != STANDING {
            self.stagger(rng);
        }
        self.phase = 1;
    }

    fn advance(&mut self, kind: u32) {
        for i in 0..4 {
            if kind != STANDING {
                let v = &mut self.velocity[i];
                v[1] += if kind == FINE { 0.17 } else { 0.2 };
                for (p, d) in self.position[i].iter_mut().zip(*v) {
                    *p += d;
                }
                if kind == WATER {
                    for d in &mut v[..3] {
                        *d *= 0.91;
                    }
                }
            }
            if self.tile[i] < 3 && self.life[i] % 10 == 0 {
                self.tile[i] += 1;
            }
            if self.life[i] <= 25 {
                if kind == STANDING {
                    if self.tile[i] != 0 && self.size[i] >= 1.2 {
                        self.size[i] -= 1.2;
                    }
                } else {
                    self.size[i] += if kind == FINE { 0.1 } else { 2. };
                }
                let step = if kind == STANDING { 3 } else { 2 };
                if self.alpha[i] >= step {
                    self.alpha[i] -= step;
                }
            }
            if self.life[i] != 0 {
                self.life[i] -= 1;
            }
        }
    }

    fn standing(&self, view: &mut View, i: usize, u: f32) {
        if self.life[i] == 0 {
            return;
        }
        let [x, y, z, _] = self.position[i];
        let mut world = IDENTITY;
        world[3] = [x, -y, z, 1.];
        let (depth, outside) = view.test_point(world[3]);
        if outside {
            return;
        }
        let color = (u32::from(self.alpha[i] / 5) << 24) | 0x505050;
        let vertices = std::array::from_fn(|n| {
            let x = [-40., 40.][n % 2];
            let h = if n < 2 { -self.size[i] } else { self.size[i] };
            let position = if i.is_multiple_of(2) {
                [0., h, x]
            } else {
                [x, h, 0.]
            };
            Point {
                position,
                color,
                uv: [
                    [u, u + 47. / 256.][n % 2],
                    [112.5 / 256., 159.5 / 256.][n / 2],
                ],
            }
        });
        view.enqueue(depth, Material::Alpha(4), world, vertices);
    }

    fn draw(&self, view: &mut View, stage: u32, standing: bool) {
        for i in 0..4 {
            if self.life[i] > 25 {
                continue;
            }
            let u = (f32::from(self.tile[i]) * 48. + 64.5) / 256.;
            if standing {
                self.standing(view, i, u);
                continue;
            }
            let size = self.size[i];
            let vertices = std::array::from_fn(|n| Vertex {
                x: [-size, size][n / 2],
                y: [-size, size][n % 2],
                u: [u, u + 47. / 256.][n / 2],
                v: [160.5 / 256., 207.5 / 256.][n % 2],
            });
            let rgb = if stage == 5 { 0x400000 } else { 0x3c3c3c };
            let color = (u32::from(self.alpha[i].saturating_mul(2)) << 24) | rgb;
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                vertices,
                color,
                Material::Add(4),
            );
        }
    }
}

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    scene: &Scene,
    service: u32,
) -> Result<bool> {
    let mut spray: Spray = ram.read(task + 32)?;
    let kind = match service {
        op::StepStandingSpray | op::DrawStandingSpray => STANDING,
        op::StepFineSpray => FINE,
        _ => WATER,
    };
    let draw = if matches!(service, op::DrawStandingSpray | op::DrawSpray) {
        spray.phase != 0
    } else {
        if scene.end || spray.life[0] == 0 {
            Tasks::destroy(ram, task)?;
            return Ok(false);
        }
        let draw = match spray.phase {
            0 => {
                spray.scatter(&mut host.rng, kind);
                false
            }
            1 => {
                spray.advance(kind);
                true
            }
            _ => false,
        };
        ram.write(task + 32, bytes_of(&spray))?;
        draw
    };
    if draw {
        let stage = ram.read::<u16>(host.layout.stage)?.into();
        scene
            .frame
            .draw_water(ram, &mut host.graphics.effects, |view| {
                spray.draw(view, stage, kind == STANDING)
            })?;
    }
    Ok(draw)
}
