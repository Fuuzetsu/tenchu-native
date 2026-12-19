//! Five seal sites share the primary camera. Outside the radius a site
//! keeps its current particles without advancing the random stream.
use super::{Frame, Material, Vertex, View, sphere};
use crate::{
    host::{Host, Memory},
    math,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Smoke {
    position: [[f32; 4]; 6],
    velocity: [[f32; 4]; 6],
    tile: [i16; 6],
    radius: [f32; 6],
    alpha: [u8; 6],
    life: [i16; 6],
    phase: [i16; 6],
    pad: [u8; 2],
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Lights {
    position: [[f32; 4]; 6],
    distance: [f32; 6],
    angle: [f32; 6],
    speed: [f32; 6],
    height: [f32; 6],
    rise: [f32; 6],
    radius: [f32; 6],
    frame: [i16; 6],
    phase: i16,
    pad: i16,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Sites {
    smoke: [Smoke; 5],
    lights: [Lights; 5],
    glow: [u32; 5],
}
impl Smoke {
    fn step(&mut self, site: [f32; 4], rng: &mut Random) {
        for i in 0..6 {
            if self.phase[i] == 0 {
                let mut p = site;
                p[0] += (rng.unit() - 0.5) * 30.;
                p[2] += (rng.unit() - 0.5) * 30.;
                self.position[i] = p;
                self.velocity[i] = [0., -rng.unit() * 0.5 - 0.4, 0., 0.];
                self.tile[i] = rng.below(4) as i16;
                self.radius[i] = rng.unit() * 16. + 20.;
                self.alpha[i] = 0;
                self.life[i] = rng.below(20) as i16;
                self.phase[i] = 1;
            } else if self.phase[i] == 1 {
                let v = &mut self.velocity[i];
                v[1] -= 0.05;
                v[0] += (rng.unit() - 0.5) * 0.4;
                v[2] += (rng.unit() - 0.5) * 0.4;
                for (p, &d) in self.position[i].iter_mut().zip(v.iter()) {
                    *p += d;
                }
                if self.life[i] % 5 == 0 {
                    self.tile[i] += 1;
                }
                if self.tile[i] > 3 {
                    self.tile[i] -= 4;
                }
                self.alpha[i] = (self.alpha[i] + 2).min((self.life[i] * 2) as u8);
                if self.life[i] != 0 {
                    self.life[i] -= 1;
                } else {
                    self.phase[i] = 0;
                }
            }
        }
    }
    fn draw(&self, view: &mut View) {
        for i in 0..6 {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let u = (f32::from(self.tile[i]) * 32. + 0.5) / 256.;
            let uv = [u, 0.5 / 256., u + 31. / 256., 31.5 / 256.];
            let color = u32::from(self.alpha[i]) << 24 | 0x780f00;
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(self.radius[i], uv),
                color,
                Material::Add(6),
            );
        }
    }
}
impl Lights {
    fn step(&mut self, site: [f32; 4], rng: &mut Random) {
        if self.phase == 0 {
            for i in 0..6 {
                self.distance[i] = 20.;
                self.angle[i] = (rng.unit() - 0.5) * TAU;
                self.speed[i] = 0.;
                self.height[i] = -20.;
                self.rise[i] = 0.;
                self.radius[i] = rng.unit() * 6. + 6.;
                self.position[i][3] = 1.;
                self.frame[i] = rng.below(10) as i16;
            }
            self.phase = 1;
            return;
        }
        for i in 0..6 {
            self.distance[i] = (self.distance[i] + (rng.unit() - 0.5)).clamp(50., 120.);
            self.speed[i] += (rng.unit() - 0.5) * 0.02;
            if self.speed[i] > 0.1 {
                self.speed[i] -= 0.01;
            }
            if self.speed[i] < 0.01 {
                self.speed[i] += 0.01;
            }
            self.angle[i] = math::wrap(self.angle[i] + self.speed[i]);
            self.rise[i] += rng.unit() - 0.5;
            self.height[i] = (self.height[i] + self.rise[i]).clamp(-50., 0.);
            self.position[i][0] = site[0] + self.angle[i].cos() * self.distance[i];
            self.position[i][2] = site[2] + self.angle[i].sin() * self.distance[i];
            self.position[i][1] = site[1] + self.height[i];
            self.frame[i] = if self.frame[i] < 9 {
                self.frame[i] + 1
            } else {
                0
            };
        }
    }
    fn draw(&self, view: &mut View) {
        if self.phase == 0 {
            return;
        }
        let uv = [0.5, 128.5, 31.5, 159.5].map(|x| x / 256.);
        for i in 0..6 {
            let color = ((self.frame[i] + 64) as u32) << 24 | 0x780f00;
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(self.radius[i], uv),
                color,
                Material::Add(6),
            );
        }
    }
}
pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [callback, alternate]: [u32; 2],
    callbacks: [u32; 2],
) -> Result<u32> {
    let t = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            group: 17,
            priority: 23000,
            size: 32 + size_of::<Sites>() as u32,
            label: *b"Seal",
        },
    )?;
    if t != 0 {
        let mut s: Sites = ram.read(t + 32)?;
        for (i, center) in host.files.regions.scenery.seals.into_iter().enumerate() {
            s.smoke[i].phase = [0; 6];
            s.lights[i].phase = 0;
            s.glow[i] = sphere::create(
                host,
                ram,
                0,
                sphere::Light {
                    center,
                    callbacks,
                    radius: 80.,
                    rgba: 0x08000f78,
                    variant: 0,
                },
            )?;
        }
        ram.write(t + 32, bytes_of(&s))?;
    }
    Ok(t)
}
pub(crate) fn run<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    t: u32,
    frame: u32,
    target: u32,
    update: bool,
    end: bool,
) -> Result<()> {
    let mut s: Sites = ram.read(t + 32)?;
    if update && end {
        for id in s.glow {
            sphere::stop_fixed(ram, id)?;
        }
        return Tasks::destroy(ram, t);
    }
    let sites = host.files.regions.scenery.seals;
    let eye = Vec3::from_array(ram.read(target)?);
    let nearby = sites.map(|p| Vec3::from_slice(&p).distance_squared(eye) <= 9_000_000.);
    if update {
        for (i, p) in sites.into_iter().enumerate() {
            if nearby[i] {
                s.smoke[i].step(p, &mut host.rng);
                s.lights[i].step(p, &mut host.rng);
            }
        }
        ram.write(t + 32, bytes_of(&s))?;
    }
    ram.read::<Frame>(frame)?.primary(ram, |view| {
        for (i, active) in nearby.into_iter().enumerate() {
            if active {
                s.smoke[i].draw(view);
                s.lights[i].draw(view);
            }
        }
    })
}
