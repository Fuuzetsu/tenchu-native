use crate::{
    effects::{Material, Vertex, View},
    random::Random,
};
use glam::Vec3;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Mist {
    p: Vec3,
    life: u8,
    tile: u8,
}
#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Foam {
    p: Vec3,
    life: u8,
    size: f32,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Smoke {
    delay: u8,
    mist: [Mist; 32],
    #[serde(with = "serde_big_array::BigArray")]
    foam: [Foam; 48],
}

impl Default for Smoke {
    fn default() -> Self {
        Self {
            delay: 0,
            mist: [Mist::default(); 32],
            foam: [Foam::default(); 48],
        }
    }
}

const SPRAY: [f32; 4] = [0.5 / 256., 128.5 / 256., 63.5 / 256., 191.5 / 256.];

impl Smoke {
    pub fn tick(&mut self, rng: &mut Random) {
        self.delay += 1;
        if self.delay > 6 {
            self.delay = 0;
            if let Some(d) = self.mist.iter_mut().find(|d| d.life == 0) {
                d.life = 240;
                d.tile = rng.below(4) as u8;
                d.p = Vec3::new(
                    rng.below(700) as f32 + 8300.,
                    180.,
                    rng.below(100) as f32 - 7300.,
                );
            }
        }
        for d in self.mist.iter_mut().filter(|d| d.life != 0) {
            d.life -= 1;
            d.p.y -= 0.3;
        }
        if let Some(d) = self.foam.iter_mut().find(|d| d.life == 0) {
            d.life = 30;
            d.size = rng.below(50) as f32 + 50.;
            d.p = Vec3::new(
                rng.below(500) as f32 + 8300.,
                -70.,
                rng.below(300) as f32 - 7600.,
            );
        }
        for d in self.foam.iter_mut().filter(|d| d.life != 0) {
            d.life -= 1;
            d.size += 250. / 30.;
            d.p.y += 8.;
            d.p.z += 8.;
        }
    }

    pub fn draw(&self, view: &mut View) {
        for d in self.mist.iter().filter(|d| d.life != 0) {
            let size = f32::from(240 - d.life) * (250. / 240.) + 150.;
            let u = (f32::from(d.tile) * 32. + 0.5) / 256.;
            let vertices = Vertex::square(size, [u, 192.5 / 256., u + 31. / 256., 223.5 / 256.]);
            let alpha = (f32::from(d.life) * 0.2) as u32;
            view.billboard(d.p, vertices, (alpha << 24) | 0xffc88c, Material::Alpha(6));
        }
        for d in self.foam.iter().filter(|d| d.life != 0) {
            let alpha = u32::from((30 - d.life).min(10)) * 3;
            view.billboard(
                d.p,
                Vertex::square(d.size, SPRAY),
                (alpha << 24) | 0x808080,
                Material::Add(4),
            );
        }
    }
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Drop {
    life: u8,
    p: Vec3,
    v: Vec3,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Splash {
    origin: Vec3,
    delay: u8,
    drops: [Drop; 8],
    rings: [Drop; 4],
}

impl Splash {
    pub fn new(x: f32, z: f32) -> Self {
        Self {
            origin: Vec3::new(x, -70., z),
            delay: 0,
            drops: Default::default(),
            rings: Default::default(),
        }
    }

    pub fn tick(&mut self, rng: &mut Random) {
        self.delay += 1;
        let emit = self.delay > 4;
        if emit {
            self.delay = 0;
        }
        for (rings, pool) in [(false, &mut self.drops[..]), (true, &mut self.rings[..])] {
            if emit && let Some(d) = pool.iter_mut().find(|d| d.life == 0) {
                d.life = 20;
                d.p = self.origin;
                d.p.x += rng.below(40) as f32 - 20.;
                d.p.z += rng.below(40) as f32 - 20.;
                if !rings {
                    d.v.y = (-rng.below(5)) as f32 * 0.1;
                }
                d.v.z = rng.below(30) as f32 * 0.1;
            }
            for d in pool.iter_mut().filter(|d| d.life != 0) {
                d.life -= 1;
                d.p += d.v;
            }
        }
    }

    pub fn draw(&self, view: &mut View) {
        for d in self.drops.iter().filter(|d| d.life != 0) {
            let size = f32::from(20 - d.life) * 1.25 + 15.;
            let alpha = (f32::from(d.life * 3) * 1.5) as u32;
            view.billboard(
                d.p,
                Vertex::square(size, SPRAY),
                (alpha << 24) | 0x645a7d,
                Material::Add(4),
            );
        }
        // Each ring tests the paired airborne drop's life.
        for (d, ring) in self.drops.iter().zip(&self.rings) {
            if d.life == 0 {
                continue;
            }
            let size = f32::from(20 - ring.life) * 1.25 + 50.;
            let color = (u32::from(ring.life * 3) << 24) | 0x645a7d;
            view.horizontal(ring.p, Vertex::square(size, SPRAY), color, Material::Add(4));
        }
    }
}
