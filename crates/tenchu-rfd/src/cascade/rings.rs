use super::View;
use crate::{effects::Material, random::Random};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Kind {
    Pool,
    Fall,
    Pillar,
    PoolRipple,
    FallRipple,
}

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Ring {
    active: bool,
    p: Vec3,
    size: f32,
    alpha: u8,
    timer: u8,
    tile: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Rings {
    pub kind: Kind,
    rings: [Ring; 3],
    frame: u8,
    pub life: u8,
}

impl Rings {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            rings: Default::default(),
            frame: 0,
            life: 100,
        }
    }

    pub fn tick(&mut self, origin: Vec3, rng: &mut Random) {
        let (brightness, fade, radius, growth) = match self.kind {
            Kind::Pool => (2, 2, 500., 12.),
            Kind::Fall => (3, 2, 1000., 24.),
            Kind::Pillar => (4, 4, 600., 16.),
            Kind::PoolRipple => (0, 0, 300., 0.),
            Kind::FallRipple => (0, 0, 600., 0.),
        };
        for ring in &mut self.rings {
            if !ring.active {
                ring.p = origin;
                ring.p.x += (rng.unit() - 0.5) * 100.;
                ring.p.z += (rng.unit() - 0.5) * 100.;
                if growth == 0. {
                    ring.tile = rng.below(4) as u8;
                    ring.alpha = 30;
                    ring.size = radius;
                } else {
                    ring.timer = rng.below(20) as u8 + 20;
                    ring.alpha = ring.timer * brightness;
                    ring.size = radius - f32::from(ring.timer) * growth;
                }
                ring.active = true;
            } else if growth == 0. {
                // The three tiles advance one shared counter.
                self.frame = (self.frame + 1) % 100;
                if self.frame.is_multiple_of(5) {
                    ring.tile = (ring.tile + 1) & 3;
                }
            } else {
                if ring.timer != 0 {
                    ring.timer -= 1;
                } else if self.life >= 40 {
                    ring.active = false;
                }
                if ring.alpha >= fade {
                    ring.alpha -= fade;
                }
                ring.size += growth;
            }
        }
        if self.kind == Kind::Pillar {
            self.life -= 1;
        }
    }

    pub fn draw(&self, view: &mut View, cut: i32) {
        if self.kind == Kind::FallRipple && cut <= 4 {
            return;
        }
        for ring in &self.rings {
            if !ring.active {
                continue;
            }
            let mut p = ring.p;
            p.y = -p.y;
            if self.kind != Kind::Pillar {
                p.y += 5.;
            }
            let s = ring.size;
            if matches!(self.kind, Kind::PoolRipple | Kind::FallRipple) {
                let x = Vec3::X * s;
                let z = Vec3::Z * s;
                let points = [p - x, p - z, p + z, p + x];
                let Some(depth) = view.quad_depth(points) else {
                    continue;
                };
                let u = (f32::from(ring.tile) + 64.5) / 256.;
                let uv = std::array::from_fn(|i| {
                    [
                        u + (i % 2) as f32 * 47. / 256.,
                        (208.5 + (i / 2) as f32 * 47.) / 256.,
                    ]
                });
                view.world_quad(depth, Material::Alpha(4), points, uv, [0x1e666678; 4]);
                continue;
            }
            if self.kind == Kind::Pillar && ring.timer == 0 {
                continue;
            }
            for [x, z] in [[-s, -s], [s, -s], [-s, s], [s, s]] {
                let points = [p + Vec3::new(x, 0., z), p + Vec3::X * x, p + Vec3::Z * z, p];
                let (depth, alpha) = if self.kind == Kind::Pillar {
                    let center = (points[0] + points[1] + points[2] + points[3]) / 4.;
                    let (depth, clipped) = view.test_point(center.extend(1.).to_array());
                    if clipped {
                        continue;
                    }
                    (depth, ring.alpha.saturating_mul(2))
                } else {
                    let Some(depth) = view.quad_depth(points) else {
                        continue;
                    };
                    (depth, ring.alpha)
                };
                let uv = std::array::from_fn(|i| {
                    [
                        (64.5 + (i % 2) as f32 * 63.) / 256.,
                        (32.5 + (i / 2) as f32 * 63.) / 256.,
                    ]
                });
                view.world_quad(
                    depth,
                    Material::Add(4),
                    points,
                    uv,
                    [(u32::from(alpha) << 24) | 0x666678; 4],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_tiles_share_the_clock_but_advance_independently() {
        let mut rng = Random(19);
        let mut ripples = Rings::new(Kind::PoolRipple);
        ripples.tick(Vec3::ZERO, &mut rng);
        let [a, b, c] = ripples.rings.map(|r| r.tile);
        let seed = rng.0;
        for _ in 0..2 {
            ripples.tick(Vec3::ZERO, &mut rng);
        }
        assert_eq!(ripples.rings.map(|r| r.tile), [a, (b + 1) % 4, c]);
        assert_eq!(rng.0, seed);
    }

    #[test]
    fn dying_pillar_stops_reseeding_expired_rings() {
        let mut rng = Random(77);
        let mut pillar = Rings::new(Kind::Pillar);
        for _ in 0..62 {
            pillar.tick(Vec3::ZERO, &mut rng);
        }
        let seed = rng.0;
        while pillar.life > 0 {
            pillar.tick(Vec3::ZERO, &mut rng);
        }
        assert_eq!(rng.0, seed);
        assert!(pillar.rings.iter().all(|r| r.active && r.timer == 0));
    }
}
