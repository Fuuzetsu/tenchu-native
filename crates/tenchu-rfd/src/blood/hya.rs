//! Cutscene spray and the independent marks that last until the next cut.
use super::{BloodPatch, Material, Random, Vec3, View, normalize};
use crate::effects::Vertex;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Drop {
    position: Vec3,
    velocity: Vec3,
    tile: u8,
    size: f32,
    phase: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Spray {
    pub life: u8,
    drops: [Drop; 30],
}

impl Spray {
    pub fn new(position: Vec3) -> Self {
        Self {
            life: 90,
            drops: [Drop {
                position,
                ..Default::default()
            }; 30],
        }
    }

    pub fn tick(&mut self, rng: &mut Random) {
        for drop in &mut self.drops {
            match drop.phase {
                0 => {
                    let offset = Vec3::from_array(std::array::from_fn(|_| (rng.unit() - 0.5) * 8.));
                    drop.position += offset;
                    drop.velocity = (normalize(Vec3::new(83., 36.5, -19.5)) * 4. + offset) * 0.2;
                    drop.tile = rng.below(4) as u8;
                    drop.size = rng.unit() * 6.;
                    drop.phase = 1;
                }
                1 => {
                    if rng.below(4) == 0 {
                        drop.phase = 2;
                    }
                }
                _ => {
                    drop.velocity.y += 0.1;
                    drop.position += drop.velocity;
                    if self.life.is_multiple_of(2) && drop.tile < 3 {
                        drop.tile += 1;
                    }
                    drop.size += 1.;
                }
            }
        }
        self.life -= 1;
    }

    pub fn draw(&self, view: &mut View) {
        for p in self.drops.iter().filter(|p| p.phase >= 2) {
            let u = (f32::from(p.tile) * 32. + 0.5) / 256.;
            let quad = Vertex::square(p.size, [u, 32.5 / 256., u + 31. / 256., 63.5 / 256.]);
            view.billboard(p.position, quad, 0x80800000, Material::Alpha(2));
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Marks {
    pub cut: i16,
    serial: u32,
    age: u16,
    drops: [Drop; 10],
}

fn offsets(r: f32) -> [Vec3; 4] {
    [
        Vec3::new(-r, 0., 0.),
        Vec3::new(0., 0., -r),
        Vec3::new(0., 0., r),
        Vec3::new(r, 0., 0.),
    ]
}

pub(super) fn uv(tile: u8) -> [[f32; 2]; 4] {
    let u = (f32::from(tile) * 16. + 128.5) / 256.;
    std::array::from_fn(|i| {
        [
            if i & 1 == 0 { u } else { u + 15. / 256. },
            if i < 2 { 48.5 / 256. } else { 63.5 / 256. },
        ]
    })
}

impl Marks {
    pub fn new(position: Vec3, cut: i16, serial: u32) -> Self {
        Self {
            cut,
            serial,
            age: 0,
            drops: [Drop {
                position,
                ..Default::default()
            }; 10],
        }
    }

    pub fn tick(&mut self, rng: &mut Random) {
        if self.age == 0 {
            for p in &mut self.drops {
                p.position.x += (rng.unit() - 0.5) * 70.;
                p.position.z += (rng.unit() - 0.5) * 70.;
                p.tile = rng.below(2) as u8;
                p.size = rng.unit() * 6. + 2.;
            }
        }
        self.age = self.age.saturating_add(1);
    }

    pub fn draw(&self, view: &mut View) {
        for p in &self.drops {
            let uv = uv(p.tile);
            let positions = offsets(p.size);
            let quad = std::array::from_fn(|i| Vertex {
                x: positions[i].x,
                y: positions[i].z,
                u: uv[i][0],
                v: uv[i][1],
            });
            view.horizontal(p.position, quad, 0x80800000, Material::Alpha(2));
        }
    }

    pub fn append(&self, patches: &mut Vec<BloodPatch>) {
        if self.age == 0 {
            return;
        }
        patches.extend(self.drops.iter().enumerate().map(|(i, p)| BloodPatch {
            id: super::patch_id(self.serial, i),
            age: self.age,
            pool: false,
            tile: 28 + p.tile,
            corners: offsets(p.size).map(|v| p.position + v),
        }));
    }
}
