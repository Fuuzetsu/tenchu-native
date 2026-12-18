//! The boss emits a fan from joint 10. Only the first drop checks walls
//! and floors. Marks and steam run as separate tasks after a contact.
use super::{BloodPatch, Material, Random, Tiles, Vec3, View, align, spray};
use crate::{collision::Stage, effects::Vertex, terrain::Terrain};

pub(super) struct Burst {
    pub model: u32,
    pub life: u8,
    landed: bool,
    drops: [Particle; 30],
    streams: [Stream; 5],
}

#[derive(Default)]
struct Stream {
    particle: Particle,
    positions: [Vec3; 20],
    length: usize,
}

#[derive(Default)]
struct Particle {
    position: Vec3,
    velocity: Vec3,
    phase: u8,
    timer: u8,
    alpha: u8,
    tile: u8,
    size: f32,
}

impl Particle {
    fn waiting(&mut self, rng: &mut Random, limit: i32) -> bool {
        match self.phase {
            0 => {
                self.timer = rng.below(limit) as u8;
                self.phase = 1;
            }
            1 => {
                if self.timer != 0 {
                    self.timer -= 1;
                } else {
                    self.phase = 2;
                }
            }
            _ => return false,
        }
        true
    }

    fn launch(&mut self, origin: Vec3, direction: Vec3, rng: &mut Random) {
        self.position = origin;
        let delta = Vec3::from_array(std::array::from_fn(|_| (rng.unit() - 0.5) * 3.));
        self.velocity = direction + delta;
        self.phase = 3;
    }

    fn draw(&self, view: &mut View, r: f32, lower: bool, color: u32) {
        if self.phase != 3 {
            return;
        }
        let u = (f32::from(self.tile) * 32. + 0.5) / 256.;
        let v = if lower { 32.5 / 256. } else { 0.5 / 256. };
        let vertices = [(-r, 0.), (0., -r), (0., r), (r, 0.)];
        let points = std::array::from_fn(|i| Vertex {
            x: vertices[i].0,
            y: vertices[i].1,
            u: if i < 2 { u } else { u + 31. / 256. },
            v: if i & 1 == 0 { v } else { v + 31. / 256. },
        });
        view.billboard(self.position, points, color, Material::Alpha(2));
    }
}

impl Burst {
    pub fn new(model: u32) -> Self {
        Self {
            model,
            life: 130,
            landed: false,
            drops: Default::default(),
            streams: Default::default(),
        }
    }

    pub fn tick(
        &mut self,
        origin: Vec3,
        base: Vec3,
        stage: &mut Stage,
        terrain: &Terrain,
        rng: &mut Random,
    ) -> (Option<spray::Contact>, Option<u32>) {
        let direction = (origin - base) * 0.1;
        self.life -= 1;
        let mut contact = (None, None);
        for (i, p) in self.drops.iter_mut().enumerate() {
            if p.waiting(rng, 20) {
                continue;
            }
            if p.phase == 2 {
                p.launch(origin, direction, rng);
                p.timer = 110;
                p.tile = rng.below(4) as u8;
                p.size = rng.unit() * 20. + 10.;
                p.alpha = 110;
            } else {
                if i == 0 && p.timer > 0 && !self.landed {
                    contact = spray::impact(
                        stage,
                        terrain,
                        &mut p.position,
                        p.velocity,
                        &mut self.landed,
                    );
                }
                p.velocity.y += 0.5;
                p.position += p.velocity;
                p.timer = p.timer.saturating_sub(1);
                if p.timer.is_multiple_of(10) {
                    p.tile = (p.tile + 1) & 3;
                }
                p.size += 0.8;
                p.alpha = p.alpha.saturating_sub(1);
            }
        }
        for stream in &mut self.streams {
            let p = &mut stream.particle;
            if p.waiting(rng, 10) {
                continue;
            }
            if p.phase == 2 {
                stream.positions.fill(origin);
                p.launch(origin, direction, rng);
                stream.length = (rng.below(10) + 10) as usize;
                p.timer = 120;
                p.tile = rng.below(2) as u8;
                p.size = rng.unit() * 20. + 10.;
                p.alpha = 120;
            } else {
                p.velocity.y += 0.5;
                stream.positions.copy_within(0..19, 1);
                stream.positions[0] += p.velocity;
                p.timer = p.timer.saturating_sub(1);
                p.size += 0.5;
                if p.alpha >= 3 {
                    p.alpha -= 3;
                }
            }
        }
        contact
    }

    pub fn draw(&self, view: &mut View) {
        for (i, p) in self.drops.iter().enumerate() {
            let radius = if i < 7 { p.size * 5. / 6. } else { p.size };
            p.draw(view, radius, i < 7, color(p.alpha));
        }
        for stream in &self.streams {
            let p = &stream.particle;
            if p.phase != 3 {
                continue;
            }
            let [a, b] = [stream.positions[0], stream.positions[stream.length]]
                .map(|v| Vec3::new(v.x, -v.y, v.z));
            let dy = Vec3::Y * p.size;
            let corners = [a + dy, b + dy * 2., a - dy, b - dy * 2.];
            let u = (f32::from(p.tile) * 32. + 96.5) / 256.;
            let uv = std::array::from_fn(|i| {
                [
                    if i & 1 == 0 { u } else { u + 31. / 256. },
                    if i < 2 { 192.5 / 256. } else { 223.5 / 256. },
                ]
            });
            draw(view, corners, uv, p.alpha);
        }
    }
}

fn color(alpha: u8) -> u32 {
    (u32::from(alpha) << 24) | 0x400000
}

// These submissions use a center test, unlike the four corner tests on cuts.
fn draw(view: &mut View, corners: [Vec3; 4], uv: [[f32; 2]; 4], alpha: u8) {
    let center = corners.iter().copied().sum::<Vec3>() * 0.25;
    let (depth, outside) = view.test_point(center.extend(1.).to_array());
    if !outside {
        view.world_quad(depth, Material::Alpha(2), corners, uv, [color(alpha); 4]);
    }
}

#[derive(Default)]
struct Spot {
    state: Particle,
    corners: [Vec3; 4],
}

pub(super) struct Marks {
    pub life: u8,
    serial: u32,
    center: Vec3,
    normal: Vec3,
    spots: [Spot; 6],
}

impl Marks {
    pub fn new(serial: u32, center: Vec3, normal: Vec3) -> Self {
        Self {
            serial,
            center,
            normal,
            life: 100,
            spots: Default::default(),
        }
    }

    pub fn tick(&mut self, rng: &mut Random) {
        for spot in &mut self.spots {
            let p = &mut spot.state;
            if p.waiting(rng, 10) {
                continue;
            }
            if p.phase == 2 {
                let origin = self.center
                    + Vec3::new((rng.unit() - 0.5) * 200., 0., (rng.unit() - 0.5) * 200.);
                let r = rng.unit() * 30. + 30.;
                let mut corners = [origin; 4];
                corners[0].x -= r;
                corners[1].z -= r;
                corners[2].z += r;
                corners[3].x += r;
                spot.corners = corners.map(|p| align(p, self.center, self.normal));
                p.tile = rng.below(12) as u8;
                p.timer = 90;
                p.phase = 3;
            } else {
                p.timer = p.timer.saturating_sub(1);
            }
            p.alpha = p.timer;
        }
        self.life -= 1;
    }

    pub fn append(&self, patches: &mut Vec<BloodPatch>) {
        for (i, spot) in self.spots.iter().enumerate() {
            let p = &spot.state;
            if p.phase == 3 && p.timer != 0 {
                patches.push(BloodPatch {
                    id: self.serial.wrapping_mul(8) + i as u32,
                    age: 91 - u16::from(p.timer),
                    pool: false,
                    tile: 16 + p.tile,
                    corners: spot.corners.map(|v| v - Vec3::Y * 3.),
                });
            }
        }
    }

    pub fn draw(&self, view: &mut View, tiles: &Tiles) {
        // The render check precedes formation by one tick.
        for spot in &self.spots {
            let p = &spot.state;
            if p.phase < 2 {
                continue;
            }
            let corners = spot.corners.map(|v| Vec3::new(v.x, -v.y + 3., v.z));
            draw(view, corners, uv(tiles, p.tile), p.alpha);
        }
    }
}

pub(super) fn uv(tiles: &Tiles, tile: u8) -> [[f32; 2]; 4] {
    std::array::from_fn(|i| {
        std::array::from_fn(|axis| f32::from(tiles.axes[axis][i][usize::from(tile)]) / 4096.)
    })
}

pub(super) struct Steam {
    pub life: u8,
    center: Vec3,
    particles: [Particle; 10],
}

impl Steam {
    pub fn new(center: Vec3) -> Self {
        Self {
            life: 90,
            center,
            particles: Default::default(),
        }
    }

    pub fn tick(&mut self, rng: &mut Random, wind: Option<Vec3>) {
        for p in &mut self.particles {
            if p.waiting(rng, 10) {
                continue;
            }
            if p.phase == 2 {
                p.position = self.center;
                p.position.x += (rng.unit() - 0.5) * 200.;
                p.position.z += (rng.unit() - 0.5) * 200.;
                p.velocity.y = (rng.unit() - 1.) * 0.2 - 0.1;
                p.tile = rng.below(4) as u8;
                p.size = rng.unit() * 30. + 30.;
                p.timer = 80;
                p.phase = 3;
            } else {
                p.velocity.y -= 0.02;
                p.position += p.velocity;
                if let Some(wind) = wind {
                    p.position += wind;
                }
                p.size += 1.;
                p.timer = p.timer.saturating_sub(1);
            }
            p.alpha = p.timer;
        }
        self.life -= 1;
    }

    pub fn draw(&self, view: &mut View) {
        for p in &self.particles {
            p.draw(
                view,
                p.size,
                true,
                (u32::from(p.alpha / 2) << 24) | 0x101010,
            );
        }
    }
}
