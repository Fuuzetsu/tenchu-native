//! Gero uses two independently scheduled tasks. Throwing the leading
//! drop also moves the damaging body, regardless of camera visibility.
use super::{Material, Random, Tiles, Vec3, View, World, spray};
use crate::{
    effects::{Point, Vertex},
    math::Matrix,
};
use std::f32::consts::FRAC_PI_4;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Emission {
    Spray(Spray),
    Ground(Box<Marks>),
    Mist(Box<Mist>),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Drop {
    position: Vec3,
    velocity: Vec3,
    tile: u8,
    size: f32,
    alpha: u8,
    timer: u8,
    active: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Tail {
    path: [Vec3; 20],
    length: usize,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Spray {
    pub model: u32,
    pub life: u8,
    direction: Vec3,
    landed: bool,
    drops: Vec<Drop>,
    tails: Option<Box<[Tail; 5]>>,
}

impl Spray {
    pub fn new(model: u32, trails: bool) -> Self {
        Self {
            model,
            life: 66,
            direction: Vec3::Z * if trails { 1.6 } else { 1. },
            landed: false,
            drops: (0..if trails { 5 } else { 20 })
                .map(|_| Drop::default())
                .collect(),
            tails: trails.then(Box::default),
        }
    }

    pub fn contact(&self) -> Option<[f32; 4]> {
        // The original position is entirely zero until the first launch.
        self.tails.is_none().then(|| {
            self.drops[0]
                .position
                .extend(if self.life == 66 { 0. } else { 1. })
                .to_array()
        })
    }

    pub fn tick(
        &mut self,
        source: Vec3,
        attachment: Matrix,
        world: &mut World<'_>,
    ) -> (Vec<Emission>, Option<u32>) {
        let mut emissions = Vec::new();
        let mut hit = None;
        let rng = &mut *world.rng;
        let trails = self.tails.is_some();
        for (i, p) in self.drops.iter_mut().enumerate() {
            if !p.active {
                p.position = source;
                if let Some(tails) = &mut self.tails {
                    tails[i].path.fill(source);
                }
                let angle = (rng.unit() - 0.5) * FRAC_PI_4;
                p.velocity = spray::launch(angle, self.direction, 2., &attachment);
                p.velocity.y -= if trails { rng.unit() * 2. } else { rng.unit() };
                p.position += p.velocity * 8.;
                self.direction *= if trails { 0.98 } else { 0.995 };
                p.timer = rng.below(40) as u8;
                if let Some(tails) = &mut self.tails {
                    p.tile = rng.below(2) as u8;
                    tails[i].length = rng.below(10) as usize + 10;
                    p.size = rng.unit() * 10. + 5.;
                } else {
                    p.tile = u8::from(i >= 5);
                    p.size = rng.unit() * 4.;
                    if i == 0 {
                        self.landed = false;
                    }
                }
                p.alpha = p.timer + 120;
                p.active = true;
            } else {
                if !trails && i == 0 && p.timer != 0 && !self.landed {
                    let (contact, index) = spray::impact(
                        world.collision,
                        world.terrain,
                        &mut p.position,
                        p.velocity,
                        &mut self.landed,
                    );
                    hit = index;
                    if let Some(floor) = contact.filter(|hit| !hit.wall) {
                        // Draw random values before the later drops can relaunch.
                        emissions = landing(floor, rng);
                    }
                }
                p.velocity.y += 0.1;
                p.velocity *= 0.98;
                if let Some(tails) = &mut self.tails {
                    let path = &mut tails[i].path;
                    path[0] = p.position;
                    path.copy_within(0..19, 1);
                }
                p.position += p.velocity * 3.;
                if p.timer != 0 {
                    p.timer -= 1;
                } else if self.life > 46 {
                    p.active = false;
                }
                if !trails {
                    p.size += if i < 5 { 0.5 } else { 1.5 };
                }
                let fade = if trails { 8 } else { 2 };
                if p.alpha >= fade {
                    p.alpha -= fade;
                }
            }
        }
        self.life -= 1;
        (emissions, hit)
    }

    pub fn draw(&self, view: &mut View, tiles: &Tiles) {
        for (i, p) in self.drops.iter().enumerate() {
            if !p.active || p.timer >= 66 {
                continue;
            }
            let color = (u32::from(p.alpha) << 24) | 0x808080;
            if let Some(tails) = &self.tails {
                let tail = &tails[i];
                // The trail tests the inverse camera's origin and keeps
                // that matrix for the world-space vertices.
                let mut world = view.inverse_camera();
                world[3][3] = 1.;
                let (depth, outside) = view.test_point(world[3]);
                if outside {
                    continue;
                }
                let [a, b] =
                    [p.position, tail.path[tail.length]].map(|v| Vec3::new(v.x, -v.y, v.z));
                let dy = Vec3::Y * p.size;
                let positions = [a + dy, b + dy * 2., a - dy, b - dy * 2.];
                let u = f32::from(tiles.trail[usize::from(p.tile)]) / 4096.;
                let points = std::array::from_fn(|j| Point {
                    position: positions[j].to_array(),
                    color,
                    uv: [
                        if j & 1 == 0 { u } else { u + 31. / 256. },
                        if j < 2 { 47.5 / 256. } else { 0.5 / 256. },
                    ],
                });
                view.enqueue(depth, Material::Add(4), world, points);
            } else {
                let r = if i < 5 { p.size * 5. / 6. } else { p.size };
                let u = f32::from(tiles.drop[usize::from(p.tile)]) / 4096.;
                let face = Vertex::diamond(r, [u, 0.5 / 256., u + 47. / 256., 47.5 / 256.]);
                view.billboard(p.position, face, color, Material::Add(4));
            }
        }
    }
}

fn landing(contact: spray::Contact, rng: &mut Random) -> Vec<Emission> {
    let center = Vec3::from_slice(&contact.position);
    let spots = Marks::new(center, contact.normal, rng);
    let mut effects = vec![Emission::Ground(Box::new(spots))];
    // Even the terminating test rerolls the bound.
    let mut i = 0;
    while i < rng.below(4) + 2 {
        let mut point = center;
        point.x += (rng.unit() - 0.5) * 80.;
        point.z += (rng.unit() - 0.5) * 80.;
        effects.push(Emission::Mist(Box::new(Mist::new(point, rng))));
        i += 1;
    }
    effects
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Marks {
    pub life: u8,
    normal: Vec3,
    center: Vec3,
    corners: [[Vec3; 4]; 6],
    tile: [u8; 6],
    delay: [u8; 6],
    alpha: u8,
    ready: bool,
}

impl Marks {
    pub fn new(center: Vec3, normal: Vec3, rng: &mut Random) -> Self {
        Self {
            life: 90,
            center,
            normal,
            corners: [[center; 4]; 6],
            tile: [0; 6],
            delay: std::array::from_fn(|_| rng.below(30) as u8 + 60),
            alpha: 0,
            ready: false,
        }
    }

    pub fn tick(&mut self, rng: &mut Random) {
        if !self.ready {
            // All six are drawn. The source only expands and ages five.
            for i in 0..5 {
                let mut origin = self.center;
                origin.x += (rng.unit() - 0.5) * 80.;
                origin.z += (rng.unit() - 0.5) * 80.;
                let radius = rng.unit() * 36. + 4.;
                self.corners[i] = super::aligned_spot(origin, self.center, self.normal, radius);
                self.tile[i] = rng.below(12) as u8;
            }
            self.alpha = 128;
            self.ready = true;
        } else {
            for timer in &mut self.delay[..5] {
                *timer = timer.saturating_sub(1);
            }
            if self.life <= 12 {
                self.alpha = self.life * 10;
            }
            self.life -= 1;
        }
    }

    pub fn draw(&self, view: &mut View, tiles: &Tiles) {
        if !self.ready {
            return;
        }
        for (i, corners) in self.corners.iter().enumerate() {
            if self.delay[i] > 60 {
                continue;
            }
            let points = corners.map(|v| Vec3::new(v.x, -v.y, v.z));
            let uv = tiles.poison_uv(usize::from(self.tile[i]));
            let color = (u32::from(self.alpha) << 24) | 0x407030;
            view.centered_quad(points, uv, color, Material::Alpha(2));
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Mist {
    pub life: u8,
    center: Vec3,
    particles: [Drop; 10],
}

impl Mist {
    pub fn new(center: Vec3, rng: &mut Random) -> Self {
        Self {
            life: 80,
            center,
            particles: std::array::from_fn(|_| Drop {
                timer: rng.below(40) as u8,
                ..Default::default()
            }),
        }
    }

    pub fn tick(&mut self, wind: Option<Vec3>, rng: &mut Random) {
        for p in &mut self.particles {
            if !p.active {
                // The entire particle is rerolled on every delayed tick.
                p.velocity = Vec3::new(rng.unit() - 0.5, rng.unit() - 0.3, rng.unit() - 0.5);
                p.position = self.center + p.velocity;
                p.size = rng.unit() * 5.;
                p.alpha = 40;
                p.tile = rng.below(4) as u8;
                if p.timer != 0 {
                    p.timer -= 1;
                } else {
                    p.active = true;
                }
            } else {
                if p.velocity.y < -1. {
                    p.velocity.y += 0.1;
                }
                p.position += p.velocity;
                if let Some(velocity) = wind {
                    p.position += velocity;
                }
                p.size += 0.5;
                p.alpha = p.alpha.saturating_sub(1);
            }
        }
        self.life -= 1;
    }

    pub fn draw(&self, view: &mut View) {
        for p in self.particles.iter().filter(|p| p.active) {
            let u = (f32::from(p.tile) * 32. + 0.5) / 256.;
            let points = Vertex::square(p.size, [u, 192.5 / 256., u + 31. / 256., 223.5 / 256.]);
            view.billboard(
                p.position,
                points,
                (u32::from(p.alpha) << 24) | 0x703838,
                Material::Add(6),
            );
        }
    }
}

#[test]
fn a_sixth_mark_can_draw_immediately_but_never_spreads_or_ages() {
    let mut rng = Random(64);
    let center = Vec3::new(3., 4., 5.);
    let mut effects = landing(
        spray::Contact {
            position: center.extend(1.).to_array(),
            normal: Vec3::Y,
            wall: false,
            ground: 7.,
        },
        &mut rng,
    );
    let [
        Emission::Ground(marks),
        Emission::Mist(_),
        Emission::Mist(_),
    ] = &mut effects[..]
    else {
        panic!("expected two puffs")
    };
    assert_eq!(rng.0, 0x1e0a_f2a3);
    marks.tick(&mut rng);
    assert_ne!(marks.corners[0], [center; 4]);
    assert_eq!(marks.delay, [60, 66, 76, 62, 72, 60]);
    for _ in 0..90 {
        marks.tick(&mut rng);
    }
    assert_eq!(marks.corners[5], [center; 4]);
    assert_eq!(marks.delay, [0, 0, 0, 0, 0, 60]);
    assert_eq!(marks.alpha, 10);
}
