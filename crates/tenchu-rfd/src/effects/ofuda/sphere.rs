use super::{Frame, Host, Material, Memory, Random, Result, Tasks, Vec3, Vertex, View};
use crate::effects::{
    arc,
    sphere::{extent, slices},
};
use std::f32::consts::TAU;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Sphere {
    pub closing: bool,
    center: [f32; 4],
    radius: f32,
    glow: f32,
    slices: [[f32; 4]; 3],
    phase: u8,
    age: u8,
    arcs: [Arc; 4],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Arc {
    points: [Vec3; 10],
    widths: [f32; 10],
    delay: u8,
    life: u8,
    active: bool,
}

const GLOW: [f32; 4] = [224.5 / 256., 64.5 / 256., 255.5 / 256., 95.5 / 256.];

fn jitter(rng: &mut Random) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|_| (rng.unit() - 0.5) * 3.))
}

impl Arc {
    fn tick(&mut self, rng: &mut Random, center: &mut [f32; 4], radius: f32) {
        if self.active {
            for p in &mut self.points[1..] {
                *p += jitter(rng);
            }
            if self.life > 0 {
                self.life -= 1;
            } else {
                self.delay = rng.below(20) as u8;
                self.active = false;
            }
        } else if self.delay > 0 {
            self.delay -= 1;
        } else {
            let [x, y, z, angle] = std::array::from_fn(|_| (rng.unit() - 0.5) * TAU);
            let local = [
                (radius - 10.) * angle.sin(),
                0.,
                (radius - 10.) * angle.cos(),
                0.,
            ];
            self.points[0] = Vec3::from_slice(&arc::orient(
                center,
                local,
                crate::effects::directed([x, y, z, 0.], 1.),
            ));
            let offset = (Vec3::from_slice(center) - self.points[0]) * 0.08;
            for i in 1..10 {
                self.points[i] = self.points[i - 1] + offset + jitter(rng);
            }
            self.widths[0] = 0.2;
            self.widths[9] = 0.2;
            for width in &mut self.widths[1..9] {
                *width = rng.unit() * 0.7 + 0.5;
            }
            self.life = rng.below(4) as u8;
            self.active = true;
        }
    }

    fn draw(&self, view: &mut View) {
        let uv =
            std::array::from_fn(|i| [[64.5, 95.5][i % 2] / 256., [144.5, 159.5][i / 2] / 256.]);
        for j in 0..9 {
            // The arc tests the unflipped endpoint, then flips Y for its ribbon.
            let (depth, outside) = view.test_point(self.points[j].extend(1.).to_array());
            if outside {
                continue;
            }
            let positions = std::array::from_fn(|i| {
                let k = j + i / 2;
                let p = self.points[k];
                Vec3::new(p.x, -p.y + [-self.widths[k], self.widths[k]][i % 2], p.z)
            });
            let colors = std::array::from_fn(|i| {
                let alpha = if self.delay == 0 {
                    (10 - j - i / 2) as u32 * 10
                } else {
                    u32::from(self.delay) * 5
                };
                alpha << 24 | 0x788a80
            });
            view.world_quad(depth, Material::Add(6), positions, uv, colors);
        }
    }
}

impl Sphere {
    pub fn new(point: Vec3) -> Self {
        Self {
            center: point.extend(1.).to_array(),
            ..Default::default()
        }
    }

    fn tick(&mut self, rng: &mut Random) {
        match self.phase {
            0 => {
                self.glow = 80.;
                self.phase = 1;
            }
            1 => {
                if self.age < 40 {
                    self.radius += 1.2;
                    self.glow -= 2.;
                    self.age += 1;
                }
                if self.closing {
                    self.phase = 2;
                }
            }
            _ => {
                self.radius -= 1.2;
                self.glow += 4.;
                self.age = self.age.saturating_sub(2);
            }
        }
        for arc in &mut self.arcs {
            arc.tick(rng, &mut self.center, self.radius);
        }
    }

    fn draw(&mut self, view: &mut View, eye: [f32; 4]) {
        let age = u32::from(self.age);
        let tint = ((age >> 1) << 24) | 0x082680;
        let material = Material::Add(6);
        for (p, r) in self.slices.iter().zip(extent(self.radius)) {
            view.billboard(Vec3::from_slice(p), Vertex::square(r, GLOW), tint, material);
        }
        let p = Vec3::from_slice(&self.center);
        view.billboard(p, Vertex::square(self.radius, GLOW), tint, material);
        view.billboard(
            p,
            Vertex::square(self.radius * 0.3, GLOW),
            (age << 25) | 0x788a80,
            material,
        );
        let uv = [128.5, 32.5, 159.5, 63.5].map(|v| v / 256.);
        view.billboard(
            p,
            Vertex::square(self.glow, uv),
            (age << 26) | 0x082680,
            material,
        );
        // Each view sees the previous view's slices, even on paused redraws.
        self.slices = slices(self.center, eye, self.radius);
        for arc in &self.arcs {
            arc.draw(view);
        }
        for arc in &self.arcs {
            for &p in &arc.points {
                view.billboard(p, Vertex::square(10., GLOW), 0x04788a80, material);
            }
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    frame: u32,
    flags: u32,
) -> Result<u32> {
    let Some(sphere) = host.charms.spheres.get_mut(&task) else {
        return Ok(0);
    };
    if flags & 1 != 0 {
        if flags & 2 != 0 || sphere.closing && sphere.age == 0 {
            host.charms.spheres.remove(&task);
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        sphere.tick(&mut host.rng);
    }
    if sphere.phase != 0 {
        let frame: Frame = ram.read(frame)?;
        for half in 0..=frame.split as usize {
            let mut view = frame.view(ram, half)?;
            sphere.draw(&mut view, frame.eye(ram, half)?);
            frame.append(ram, &view)?;
        }
    }
    Ok(0)
}
