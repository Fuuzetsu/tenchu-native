//! Paper seals settle after contacting the floor. Their final movement
//! still applies after snapping to the contact height.
pub(crate) mod flight;
mod sphere;
use super::{Frame, Material, Vertex, View, align};
use crate::{
    collision::Stage,
    host::{Host, Memory, op},
    math::wrap,
    random::Random,
    tasks::{Spec, Tasks},
    terrain::Terrain,
};
use glam::Vec3;
use std::{collections::HashMap, f32::consts::TAU};
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Charms {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    falling: HashMap<u32, Box<Falling>>,
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    flying: HashMap<u32, Box<flight::Seal>>,
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    spheres: HashMap<u32, Box<sphere::Sphere>>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Falling {
    point: Vec3,
    velocity: Vec3,
    direction: Vec3,
    turn: Vec3,
    mode: i16,
    life: u8,
    phase: u8,
    corners: [Vec3; 4],
    smoke: [Mote; 32],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Mote {
    point: Vec3,
    velocity: Vec3,
    angle: f32,
    spin: f32,
    size: f32,
    tile: u8,
    life: u8,
    duration: u8,
    alpha: u8,
    active: bool,
}

impl Mote {
    fn start(&mut self, rng: &mut Random, base: f32, spread: f32) {
        self.angle = (rng.unit() - 0.5) * TAU;
        self.spin = (rng.unit() - 0.5) * 0.1;
        self.tile = rng.below(4) as u8;
        self.size = rng.unit() * spread + base;
        self.life = rng.below(30) as u8;
        self.duration = self.life;
        self.alpha = 0;
        self.active = true;
    }

    fn move_smoke(&mut self, cycle: bool, restart: bool) {
        self.point += self.velocity;
        self.angle = wrap(self.angle + self.spin);
        if cycle {
            if self.life.is_multiple_of(4) {
                self.tile = (self.tile + 1) & 3;
            }
            self.size += 0.2;
        }
        if self.life != 0 {
            self.life -= 1;
        } else if restart {
            self.active = false;
        }
        self.alpha = if self.life >= self.duration * 2 / 3 {
            (self.duration - self.life) << 3
        } else {
            self.life << 2
        };
    }

    fn settle(&mut self, rng: &mut Random, center: Vec3, life: u8) {
        if !self.active {
            let delta = Vec3::new(
                (rng.unit() - 0.5) * 20.,
                (rng.unit() - 0.7) * 8.,
                (rng.unit() - 0.5) * 20.,
            );
            self.point = center + delta;
            self.velocity = delta * 0.05;
            self.start(rng, 15., 10.);
        } else {
            self.move_smoke(true, life > 20);
        }
    }

    fn draw(&self, view: &mut View, tint: u32) {
        if !self.active || self.life == 0 {
            return;
        }
        let x = self.angle.cos() * self.size;
        let y = self.angle.sin() * self.size;
        let u = (f32::from(self.tile) * 32. + 0.5) / 256.;
        let vertices = std::array::from_fn(|i| Vertex {
            x: [-x, y, -y, x][i],
            y: [-y, -x, x, y][i],
            u: [u, u + 31. / 256.][i % 2],
            v: [0.5 / 256., 31.5 / 256.][i / 2],
        });
        view.billboard(
            self.point,
            vertices,
            (u32::from(self.alpha) << 24) | tint,
            if tint == 0 {
                Material::Alpha(6)
            } else {
                Material::Add(6)
            },
        );
    }
}

fn paper(view: &mut View, corners: [Vec3; 4], alpha: u8) {
    view.centered_quad(
        corners.map(|p| Vec3::new(p.x, -p.y, p.z)),
        [
            [0.126, 0.376],
            [0.249, 0.376],
            [0.126, 0.749],
            [0.249, 0.749],
        ],
        (u32::from(alpha) << 24) | 0x808080,
        Material::Alpha(2),
    );
}

impl Falling {
    fn tick(&mut self, rng: &mut Random, stage: &mut Stage, terrain: &Terrain) -> Option<u32> {
        let mut contact = None;
        match self.phase {
            0 => {
                self.velocity = Vec3::new(
                    (rng.unit() - 0.5) * 3.,
                    (rng.unit() + 0.5) * 2.,
                    (rng.unit() - 0.5) * 3.,
                );
                self.direction =
                    Vec3::from_array(std::array::from_fn(|_| (rng.unit() - 0.5) * TAU));
                self.turn = Vec3::from_array(std::array::from_fn(|_| (rng.unit() - 0.5) * 0.05));
                self.phase = 1;
            }
            1 => {
                if self.velocity.y > 0.2 {
                    self.velocity.y -= 0.03;
                }
                self.velocity.x += (rng.unit() - 0.5) * 0.4;
                self.velocity.y += (rng.unit() + 1.) * 0.03;
                self.velocity.z += (rng.unit() - 0.5) * 0.4;
                for i in 0..3 {
                    self.turn[i] = wrap((rng.unit() - 0.5) * 0.05 + self.turn[i]);
                    self.direction[i] = wrap(self.direction[i] + self.turn[i]);
                }
                let (height, index) = stage.effect_floor(terrain, self.point);
                contact = index;
                if self.point.y >= height - 3. {
                    self.point.y = height - 3.;
                    self.phase = 2;
                }
                self.point += self.velocity;
            }
            _ => self.life -= 1,
        }
        self.corners = std::array::from_fn(|i| {
            let offset = Vec3::new([-3., 3.][i % 2], 0., [-9., 9.][i / 2]);
            align(self.point + offset, self.point, self.direction)
        });
        if self.life < 30 {
            for mote in &mut self.smoke {
                mote.settle(rng, self.point, self.life);
            }
        }
        contact
    }

    fn draw(&self, view: &mut View) {
        paper(view, self.corners, self.life << 2);
        if self.life < 30 {
            let tint = match self.mode {
                0 => 0x101040,
                1 => 0x401010,
                2 => 0x104010,
                _ => 0x965aeb,
            };
            for (i, mote) in self.smoke.iter().enumerate() {
                mote.draw(view, if i < 16 { 0 } else { tint });
            }
        }
    }
}

pub(super) fn fall<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    callbacks: u32,
    point: Vec3,
    mode: i16,
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 23000,
            group: 17,
            size: 1868,
            label: *b"Huda",
        },
    )?;
    host.charms.falling.insert(
        task,
        Box::new(Falling {
            point,
            mode,
            life: 30,
            ..Default::default()
        }),
    );
    Ok(task)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [task, frame, flags, index]: [u32; 4],
) -> Result<u32> {
    if op == op::FallingOfuda {
        let point = Vec3::from_array(ram.read(frame)?);
        return fall(host, ram, task, point, flags as i16);
    }
    let Some(f) = host.charms.falling.get_mut(&task) else {
        return Ok(0);
    };
    if flags & 1 != 0 {
        if flags & 2 != 0 || f.life == 0 {
            host.charms.falling.remove(&task);
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        if let Some(hit) = f.tick(&mut host.rng, &mut host.collision, &host.terrain) {
            ram.write(index, bytemuck::bytes_of(&hit))?;
        }
    }
    if f.phase == 0 {
        return Ok(0);
    }
    let frame: Frame = ram.read(frame)?;
    frame.draw_views(ram, |view| f.draw(view))?;
    Ok(1)
}
