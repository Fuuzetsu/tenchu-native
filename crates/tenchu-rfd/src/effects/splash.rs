//! Animated water patches. A group advances as a whole when the first
//! emitter is in an active area. The garden pool follows the camera.
pub(crate) mod cave;
use super::{Material, Point, Vertex, View, story::Scene};
use crate::{
    host::{Host, Memory, op},
    math,
    random::Random,
    tasks::{Spec, Tasks, callback},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::{Vec3, Vec4};
use tenchu_assets::{
    Result,
    darkness::splash::{Site, Style},
};

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Pool {
    position: [Vector; 8],
    velocity: [Vector; 8],
    life: [u8; 8],
    tile: [u8; 8],
    delay: u8,
    pad: [u8; 3],
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Burst {
    size: [f32; 8],
    position: [Vector; 8],
    velocity: [Vector; 8],
    tile: [u8; 8],
    surface: [i8; 8],
    level: f32,
    life: u8,
    pad: [u8; 3],
}

impl Pool {
    fn advance(&mut self, site: &Site, style: &Style, rng: &mut Random) {
        let slots = usize::from(style.slots);
        self.delay = self.delay.wrapping_add(1);
        if self.delay > style.interval {
            self.delay = 0;
            if let Some(i) = self.life[..slots].iter().position(|&life| life == 0) {
                self.life[i] = style.lifetime;
                let p = &mut self.position[i];
                *p = site.position;
                let radius = i32::from(style.scatter);
                if radius != 0 {
                    p[0] += -(radius as f32) + rng.below(radius * 2) as f32;
                    p[2] += -(radius as f32) + rng.below(radius * 2) as f32;
                }
                self.velocity[i] = if site.direction == 0 {
                    [0., 0., 0., 1.]
                } else {
                    let angle = f32::from(site.direction - 1) * std::f32::consts::FRAC_PI_4;
                    let speed = f32::from(style.speed) * 0.1
                        + rng.below(i32::from(style.variation)) as f32 * 0.1;
                    [angle.sin() * speed, 0., angle.cos() * speed, 1.]
                };
                self.tile[i] = rng.below(4) as u8;
            }
        }
        for i in 0..slots {
            if self.life[i] != 0 {
                self.life[i] -= 1;
                self.position[i] = (Vec4::from_array(self.position[i])
                    + Vec4::from_array(self.velocity[i]))
                .to_array();
            }
        }
    }

    fn draw(&self, view: &mut View, style: &Style) {
        for i in 0..usize::from(style.slots) {
            let life = i32::from(self.life[i]);
            if life == 0 {
                continue;
            }
            let age = i32::from(style.lifetime) - life;
            let size = style.radius + style.growth * age as f32;
            let u = (f32::from(self.tile[i]) * 32. + 0.5) / 256.;
            let uv = [u, 192.5 / 256., u + 31. / 256., 223.5 / 256.];
            let alpha = if age < 8 {
                age * ((i32::from(style.lifetime) - 8) / 8)
            } else {
                life
            };
            let color = ((alpha as f32 * 1.5) as u32) << 24 | style.color.swap_bytes() >> 8;
            view.horizontal(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(size, uv),
                color,
                Material::Add(6),
            );
        }
    }
}

impl Burst {
    fn advance(&mut self, sites: &[Vector; 12], rng: &mut Random) {
        if self.life == 0 {
            self.life = 240;
            let center = sites[rng.below(12) as usize];
            self.level = center[1];
            for i in 0..8 {
                self.position[i] = center;
                let x = rng.below(6) as f32 - 3.;
                let z = rng.below(6) as f32 - 3.;
                self.velocity[i] = [x, -10. - rng.below(20) as f32, z, 1.];
                self.size[i] = rng.below(6) as f32 * 10. + 20.;
                self.tile[i] = rng.below(4) as u8;
                self.surface[i] = -1;
            }
        } else {
            for i in 0..8 {
                self.velocity[i][1] += 0.4;
                self.position[i] = (Vec4::from_array(self.position[i])
                    + Vec4::from_array(self.velocity[i]))
                .to_array();
                self.size[i] += 3.;
                if self.position[i][1] >= self.level - self.size[i] {
                    self.surface[i] = match self.surface[i] {
                        ..0 => 120,
                        0 => 0,
                        t => t - 1,
                    };
                }
            }
        }
        self.life -= 1;
    }

    fn draw_all(bursts: &[Self; 3], view: &mut View) {
        // Only the first drop initializes Z. A surface pass leaves its
        // near and far edges for the subsequent vertical quads.
        let mut z = [0.; 4];
        for burst in bursts {
            for i in 0..8 {
                let [x, y, t, _] = burst.position[i];
                let mut world = math::IDENTITY;
                world[3] = [x, -y, t, 1.];
                let center = math::transform(&world, [0., 0., 0., 1.]);
                let depth = math::transform(&view.camera, center)[2];
                let u = f32::from(burst.tile[i]) * 48.;
                let uv = [u + 64.5, 160.5, u + 111.5, 207.5].map(|v| v / 256.);
                let corners = Vertex::square(burst.size[i], uv);
                let mut points = std::array::from_fn(|j| {
                    let v = corners[j];
                    Point {
                        position: [v.x, v.y, z[j]],
                        color: 0x80202020,
                        uv: [v.u, v.v],
                    }
                });
                view.enqueue(depth, Material::Add(4), world, points);
                if burst.surface[i] > 0 {
                    for (j, p) in points.iter_mut().enumerate() {
                        z[j] = corners[j].y;
                        p.position = [corners[j].x, -burst.level, z[j]];
                        p.color = ((burst.surface[i] as u32) << 24) | 0x202020;
                    }
                    view.enqueue(depth, Material::Add(4), world, points);
                }
            }
        }
    }
}

fn groups(stage: u32) -> Result<std::ops::Range<usize>> {
    match stage {
        0 | 28 => Ok(0..5),
        1 => Ok(5..6),
        3 => Ok(6..7),
        4 => Ok(7..9),
        _ => Err("Unexpected RFD water patch stage".into()),
    }
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>, stage: u32) -> Result<()> {
    let range = groups(stage)?;
    let size = 32
        + range.len() * 4
        + if stage == 4 {
            size_of::<[Burst; 3]>()
        } else {
            0
        };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label: *b"Wate",
            group: 17,
            priority: 23000,
            size: size as u32,
            callback: callback(op::StepSplashPool),
            alternate: callback(op::DrawSplashPool),
        },
    )?;
    for (i, g) in range.enumerate() {
        let len = host.files.splash.groups[g].len() * size_of::<Pool>();
        host.pool
            .allocate(ram, id + 32 + 4 * i as u32, len as u32)?;
    }
    Ok(())
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<bool> {
    let stage = ram.read::<u16>(host.layout.stage)?;
    let range = groups(stage.into())?;
    let area = Activity::sample(host, ram)?;
    let [x, _, z, _] = scene.frame.eye(ram, 0)?;
    let tables = &host.files.splash;
    let mut visible = false;
    for (i, g) in range.enumerate() {
        let sites = &tables.groups[g];
        let handle = id + 32 + 4 * i as u32;
        let active = if g == 7 {
            x > 2701. && x < 10314. && z > -7258. && z < 5000.
        } else {
            area.visible(
                Vec3::from_slice(&sites[0].position),
                &host.terrain,
                &host.files.regions,
            )
        };
        if active {
            visible = true;
            let base = ram.read::<u32>(handle)?;
            // The pool renderer always selects view zero, even on its
            // second split-screen pass. Bursts select each view normally.
            let mut view = scene.frame.view(ram, 0)?;
            for pass in 0..=scene.frame.split {
                for (j, site) in sites.iter().enumerate() {
                    let addr = base + (j * size_of::<Pool>()) as u32;
                    let style = &tables.styles[usize::from(site.style)];
                    let mut pool = ram.read::<Pool>(addr)?;
                    if advance && pass == 0 {
                        pool.advance(site, style, &mut host.rng);
                        ram.write(addr, bytes_of(&pool))?;
                    }
                    if !scene.end {
                        pool.draw(&mut view, style);
                    }
                }
            }
            scene.frame.append(ram, &view)?;
            if g == 7 {
                let mut bursts = ram.read::<[Burst; 3]>(id + 40)?;
                if advance {
                    for b in &mut bursts {
                        b.advance(&tables.bursts, &mut host.rng);
                    }
                    ram.write(id + 40, bytes_of(&bursts))?;
                }
                if !scene.end {
                    scene
                        .frame
                        .draw_views(ram, |view| Burst::draw_all(&bursts, view))?;
                }
            }
        }
        if scene.end {
            host.pool.free(ram, handle)?;
        }
    }
    if scene.end {
        Tasks::destroy(ram, id)?;
    }
    Ok(visible && !scene.end)
}
