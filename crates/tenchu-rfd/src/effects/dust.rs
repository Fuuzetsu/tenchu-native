//! Ground and sword dust spend their first tick scattering. Colored bursts
//! draw immediately, even before the first nonzero alpha is calculated.
pub(super) mod blade;
mod bridge;
use super::{Material, Vertex, View};
use crate::{math::wrap, random::Random, weather::scatter};
pub(crate) use bridge::{colored, request, step};
use glam::Vec3;
use std::collections::HashMap;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Dust {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    clouds: HashMap<u32, Cloud>,
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    blades: HashMap<u32, blade::Blade>,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Cloud {
    Ground(Drift<10>),
    Weapon {
        drift: Drift<6>,
        owner: u32,
        slot: usize,
        velocity: Vec3,
    },
    Colored(Box<Burst>),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Puff {
    p: Vec3,
    velocity: Vec3,
    radius: f32,
    tile: u8,
    alpha: u8,
}

fn tile(tile: u8, top: f32) -> [f32; 4] {
    let left = f32::from(tile) * 32. + 0.5;
    [left, top, left + 31., top + 31.].map(|x| x / 256.)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Drift<const N: usize> {
    origin: Vec3,
    #[serde(with = "serde_big_array::BigArray")]
    particles: [Puff; N],
    life: u8,
    scattered: bool,
}

impl<const N: usize> Drift<N> {
    fn new(origin: Vec3, life: u8) -> Self {
        Self {
            origin,
            life,
            particles: std::array::from_fn(|_| Puff::default()),
            scattered: false,
        }
    }

    fn advance(&mut self, rng: &mut Random, weapon: Option<(&blade::Blade, Vec3)>) {
        if !self.scattered {
            for puff in &mut self.particles {
                puff.p = scatter(self.origin, 5., rng);
                puff.velocity = puff.p - self.origin;
                puff.tile = rng.below(4) as u8;
                if let Some((blade, velocity)) = weapon {
                    puff.velocity += velocity;
                    puff.radius = (rng.unit() * 10. + 30.) * blade.scale * blade.reach;
                    puff.alpha = (rng.below(20) + 30) as u8;
                } else {
                    puff.radius = 38.;
                    puff.alpha = (rng.below(10) + 20) as u8;
                }
            }
            self.scattered = true;
        } else {
            let growth = weapon.map_or(1., |(blade, _)| 1.5 * blade.scale * blade.reach);
            for puff in &mut self.particles {
                puff.velocity.y -= 0.01;
                puff.p += puff.velocity;
                if self.life.is_multiple_of(10) {
                    puff.tile = (puff.tile + 1) & 3;
                }
                puff.radius += growth;
                puff.alpha = puff.alpha.saturating_sub(1);
            }
        }
        self.life -= 1;
    }

    fn draw(&self, view: &mut View, weapon: bool) {
        for puff in &self.particles {
            let color = if weapon {
                if puff.alpha == 0 {
                    continue;
                }
                (u32::from(puff.alpha) << 24) | 0x101010
            } else {
                (u32::from(puff.alpha.saturating_mul(2)) << 24) | 0x1c1a14
            };
            let v = Vertex::square(puff.radius, tile(puff.tile, 192.5));
            view.billboard(puff.p, v, color, Material::Alpha(6));
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Swirl {
    puff: Puff,
    angle: f32,
    spin: f32,
    remaining: Option<u8>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Burst {
    origin: Vec3,
    color: u32,
    particles: [Swirl; 30],
    life: u8,
}

impl Burst {
    fn new(origin: Vec3, color: u32) -> Self {
        Self {
            origin,
            color,
            particles: Default::default(),
            life: 120,
        }
    }

    fn advance(&mut self, rng: &mut Random) {
        for swirl in &mut self.particles {
            let puff = &mut swirl.puff;
            if let Some(timer) = swirl.remaining {
                puff.velocity.y -= 0.1;
                puff.velocity *= 0.9;
                puff.p += puff.velocity;
                swirl.angle = wrap(swirl.angle + swirl.spin);
                let remaining = timer.saturating_sub(1);
                swirl.remaining = (timer != 0 || self.life <= 90).then_some(remaining);
                puff.radius += 0.5;
                puff.alpha = remaining / 4;
            } else {
                puff.p = self.origin;
                puff.velocity = scatter(Vec3::ZERO, 100., rng) * 0.3;
                puff.velocity.y -= rng.unit() * 2. + 2.;
                swirl.angle = (rng.unit() - 0.5) * std::f32::consts::TAU;
                swirl.spin = (rng.unit() - 0.5) * 0.04;
                swirl.remaining = Some(rng.below(i32::from(self.life)) as u8);
                puff.tile = rng.below(4) as u8;
                puff.radius = rng.unit() * 90. + 90.;
            }
        }
        self.life -= 1;
    }

    fn draw(&self, view: &mut View) {
        for swirl in &self.particles {
            if swirl.remaining.unwrap_or(0) == 0 {
                continue;
            }
            let puff = &swirl.puff;
            let x = swirl.angle.cos() * puff.radius;
            let y = swirl.angle.sin() * puff.radius;
            let mut v = Vertex::square(0., tile(puff.tile, 32.5));
            for (vertex, (x, y)) in v.iter_mut().zip([(-x, -y), (y, -x), (-y, x), (x, y)]) {
                vertex.x = x;
                vertex.y = y;
            }
            let color = u32::from(puff.alpha) << 24 | self.color;
            view.billboard(puff.p, v, color, Material::Alpha(6));
        }
    }
}

#[test]
fn colored_dust_has_a_blank_tick_before_reseeding_early_particles() {
    let mut dust = Burst::new(Vec3::ZERO, 0x303030);
    let mut rng = Random(0);
    dust.advance(&mut rng);
    for p in &mut dust.particles {
        p.remaining = Some(1);
    }
    let seed = rng.0;
    dust.advance(&mut rng);
    assert_eq!(dust.particles[0].remaining, Some(0));
    dust.advance(&mut rng);
    assert_eq!(dust.particles[0].remaining, None);
    assert_eq!(rng.0, seed);
    dust.advance(&mut rng);
    assert_ne!(rng.0, seed);
    dust.life = 90;
    for p in &mut dust.particles {
        p.remaining = Some(0);
    }
    let seed = rng.0;
    for _ in 0..90 {
        dust.advance(&mut rng);
    }
    assert_eq!(rng.0, seed);
}
