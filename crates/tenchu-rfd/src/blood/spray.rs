mod severed;
use super::*;
use crate::{
    collision::Stage,
    effects::Point,
    math::{Matrix, multiply, rotation_x, rotation_y, transform},
    terrain::Terrain,
};
pub use severed::{CutDroplet, Separation, SeveredSpray};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

pub(super) fn launch(angle: f32, direction: Vec3, scale: f32, attachment: &Matrix) -> Vec3 {
    let matrix = multiply(rotation_y(angle), rotation_x(-FRAC_PI_2));
    let local = transform(&matrix, direction.extend(0.).to_array());
    let launch = (Vec3::from_slice(&local) * scale).extend(local[3]);
    Vec3::from_slice(&transform(attachment, launch.to_array()))
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Drop {
    position: Vec3,
    velocity: Vec3,
    size: f32,
    alpha: u8,
    tile: u8,
    timer: u8,
    launched: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Spray {
    pub model: u32,
    pub joint: u32,
    life: u16,
    flags: u16,
    direction: Vec3,
    drops: Vec<Drop>,
    landed: bool,
    streams: bool,
}

pub(super) struct Contact {
    pub position: [f32; 4],
    pub normal: Vec3,
    pub wall: bool,
    pub ground: f32,
}

pub(super) fn impact(
    collision: &mut Stage,
    terrain: &Terrain,
    position: &mut Vec3,
    velocity: Vec3,
    landed: &mut bool,
) -> (Option<Contact>, Option<u32>) {
    let p = *position;
    if let Some((point, normal)) = collision.spray_wall(p, velocity) {
        let (ground, index) = collision.effect_clearance(terrain, p, 40.);
        return (
            Some(Contact {
                position: point,
                wall: true,
                normal,
                ground,
            }),
            index,
        );
    }
    let mut probe = p;
    probe.y += 50.;
    let (height, normal, index, hit) = collision.effect_ground(terrain, probe);
    if !hit || p.y > height {
        return (None, index);
    }
    position.y = height - 3.;
    *landed = true;
    (
        Some(Contact {
            position: position.extend(1.).to_array(),
            wall: false,
            normal,
            ground: height,
        }),
        index,
    )
}

fn uv(tile: u8, lower: bool) -> [[f32; 2]; 4] {
    let u = (f32::from(tile) * 32. + 0.5) / 256.;
    let v = if lower { 32.5 / 256. } else { 0.5 / 256. };
    std::array::from_fn(|j| {
        [
            if j < 2 { u } else { u + 31. / 256. },
            if j & 1 == 0 { v } else { v + 31. / 256. },
        ]
    })
}

impl Spray {
    pub fn new(model: u32, joint: u32, flags: u16, direction: Vec3, streams: bool) -> Self {
        let mut direction = normalize(direction);
        if flags != 0 {
            direction *= 1.6;
        }
        Self {
            model,
            joint,
            flags,
            direction,
            streams,
            life: Self::duration(flags),
            drops: vec![Drop::default(); if streams { 5 } else { 40 }],
            landed: false,
        }
    }

    // Each cut launches one stream task, with an optional spray alongside.
    pub fn opening(&self) -> bool {
        self.streams && self.life == Self::duration(self.flags)
    }

    fn duration(flags: u16) -> u16 {
        if flags & 3 == 2 { 240 } else { 600 }
    }

    pub fn done(&self) -> bool {
        self.life == 0 || self.flags == 0 && self.life < 534
    }

    fn contact(
        &mut self,
        collision: &mut Stage,
        terrain: &Terrain,
    ) -> (Option<Contact>, Option<u32>) {
        let drop = &mut self.drops[0];
        if self.streams || !drop.launched || drop.timer == 0 || self.flags == 4 || self.landed {
            return (None, None);
        }
        impact(
            collision,
            terrain,
            &mut drop.position,
            drop.velocity,
            &mut self.landed,
        )
    }

    pub fn tick(
        &mut self,
        collision: &mut Stage,
        terrain: &Terrain,
        rng: &mut Random,
        source: Vec3,
        attachment: Matrix,
    ) -> (Option<Contact>, Option<u32>) {
        let contact = self.contact(collision, terrain);
        let restart = if self.flags & 3 != 0 { 40 } else { 580 };
        self.advance(rng, source, attachment, self.life > restart);
        self.life -= 1;
        contact
    }

    fn advance(&mut self, rng: &mut Random, source: Vec3, attachment: Matrix, relaunch: bool) {
        for (i, drop) in self.drops.iter_mut().enumerate() {
            if !drop.launched {
                drop.position = source;
                let angle = (-0.5 + rng.unit())
                    * if self.flags == 0 {
                        FRAC_PI_2
                    } else {
                        FRAC_PI_4
                    };
                let scale = if self.streams { 3. } else { 2. };
                drop.velocity = launch(angle, self.direction, scale, &attachment);
                drop.velocity.y -= rng.unit() * 2.;
                self.direction *= if self.streams { 0.98 } else { 0.998 };
                drop.timer = rng.below(40) as u8;
                drop.size = if self.streams {
                    rng.unit() * 15. + 15.
                } else {
                    rng.unit() * 20. + 10.
                };
                drop.alpha = drop.timer + 80;
                drop.tile = rng.below(3) as u8;
                drop.launched = true;
                if i == 0 {
                    self.landed = false;
                }
                continue;
            }
            drop.velocity.y += 0.1;
            drop.velocity *= 0.98;
            drop.position += drop.velocity * 3.;
            if drop.timer != 0 {
                drop.timer -= 1;
            } else if relaunch {
                drop.launched = false;
            }
            if self.streams {
                drop.size += 0.5;
                if drop.alpha >= 4 {
                    drop.alpha -= 4;
                }
            } else {
                drop.size += 0.2;
                drop.alpha = drop.alpha.saturating_sub(1);
            }
            if drop.timer.is_multiple_of(10) && drop.tile < 2 {
                drop.tile += 1;
            }
        }
    }

    pub fn draw(&self, view: &mut View, source: Vec3) {
        for (i, drop) in self.drops.iter().enumerate() {
            if !drop.launched || drop.timer == 0 {
                continue;
            }
            let size = drop.size;
            let alpha = u32::from(drop.alpha);
            let uv = uv(drop.tile, self.streams || i < 10);
            if self.streams {
                let p = drop.position;
                let mut corners = [
                    Vec3::new(p.x, -p.y, p.z),
                    Vec3::new(p.x, -p.y, p.z),
                    Vec3::new(source.x, -source.y, source.z),
                    Vec3::new(source.x, -source.y, source.z),
                ];
                corners[0].y -= size * 0.5;
                corners[1].y += size * 0.5;
                corners[2].y -= size;
                corners[3].y += size;
                let color = ((alpha * 2) << 24) | if i < 2 { 0x400000 } else { 0x1e3c3c };
                draw(view, corners, uv, color, i < 2);
            } else {
                let mut matrix = view.facing(drop.position);
                matrix[3][3] = 1.;
                let corners = [
                    [-size, 0., 0.],
                    [0., -size, 0.],
                    [0., size, 0.],
                    [size, 0., 0.],
                ];
                let projected = corners.map(|[x, y, z]| transform(&matrix, [x, y, z, 1.]));
                let Some(depth) = view.quad_depth4(projected) else {
                    continue;
                };
                let (color, material) = if i < 20 {
                    (
                        ((alpha * 2) << 24) | if self.flags == 0 { 0x400000 } else { 0x600000 },
                        Material::Alpha(2),
                    )
                } else {
                    ((alpha << 24) | 0x3c7878, Material::Subtract(2))
                };
                let points = std::array::from_fn(|j| Point {
                    position: corners[j],
                    color,
                    uv: uv[j],
                });
                view.enqueue(depth, material, matrix, points);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::IDENTITY;

    #[test]
    fn a_brief_spray_ends_after_67_ticks_and_only_sustained_streams_keep_relaunching() {
        let mut scene = Stage::default();
        let terrain = Terrain::default();
        for (flags, duration) in [(0, 67), (1, 600), (2, 240), (3, 600), (8, 600)] {
            let mut spray = Spray::new(0, 10, flags, Vec3::Z, true);
            let mut rng = Random(42);
            let mut launches = 0;
            for tick in 0..duration {
                assert!(!spray.done());
                let seed = rng.0;
                spray.tick(
                    &mut scene,
                    &terrain,
                    &mut rng,
                    Vec3::Y * tick as f32,
                    IDENTITY,
                );
                if tick >= 40 && rng.0 != seed {
                    launches += 1;
                }
            }
            assert!(spray.done());
            assert_eq!(launches > 0, matches!(flags, 1..=3));
        }
    }

    #[test]
    fn only_the_leading_drop_can_land_once_per_launch() {
        let mut scene = Stage::default();
        let terrain = Terrain::default();
        let mut spray = Spray::new(0, 10, 1, Vec3::Z, false);
        let mut rng = Random(42);
        let origin = Vec3::new(8., 0., 3.);
        spray.tick(&mut scene, &terrain, &mut rng, origin, IDENTITY);
        let (contact, _) = spray.tick(&mut scene, &terrain, &mut rng, origin, IDENTITY);
        assert_eq!(contact.unwrap().position, [8., -2., 3., 1.]);
        assert!(
            spray
                .tick(&mut scene, &terrain, &mut rng, origin, IDENTITY)
                .0
                .is_none()
        );
        assert!((0..100).any(|_| {
            spray
                .tick(&mut scene, &terrain, &mut rng, origin, IDENTITY)
                .0
                .is_some()
        }));
    }
}
