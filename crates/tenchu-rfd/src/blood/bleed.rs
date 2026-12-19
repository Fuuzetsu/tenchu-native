//! A joint emits three ribbons and ten drops. A slow cut continues
//! following the model on the three ticks between particle updates.
use super::{Material, Random, Vec3, View, normalize};
use crate::{
    effects::Point,
    math::{Matrix, transform},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Strip {
    offset: Vec3,
    velocity: Vec3,
    start: Vec3,
    end: Vec3,
    timer: u8,
    launched: bool,
    visible: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Drop {
    position: Vec3,
    velocity: Vec3,
    timer: u8,
    tile: u8,
    size: f32,
    launched: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Bleed {
    pub model: u32,
    pub joint: u32,
    offset: Vec3,
    local: [f32; 4],
    pub(super) flags: u16,
    cut: i16,
    life: u8,
    direction: Vec3,
    interval: u8,
    strips: [Strip; 3],
    drops: [Drop; 10],
}

fn scatter(rng: &mut Random) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|_| (-0.5 + rng.unit()) * 10.))
}

impl Bleed {
    const DURATION: u8 = 50;
    pub fn done(&self, cut: i16) -> bool {
        self.life == 0 || self.flags & 4 != 0 && cut != self.cut
    }

    pub fn tick(&mut self, joint: Matrix, rng: &mut Random) -> Option<Vec3> {
        let position = Vec3::from_slice(&transform(&joint, self.offset.extend(1.).to_array()));
        self.direction = Vec3::from_slice(&transform(&joint, self.local));
        if self.flags & 7 != 0 {
            self.interval = if self.interval == 0 {
                3
            } else {
                self.interval - 1
            };
        }
        if self.interval != 0 {
            return None;
        }
        self.life -= 1;
        for strip in &mut self.strips {
            if !strip.launched {
                strip.offset = scatter(rng);
                strip.start = position + strip.offset;
                strip.end = strip.start;
                strip.velocity = self.direction * ((rng.unit() + 2.) * 3.) + strip.offset * 0.05;
                if self.flags & 5 != 0 {
                    strip.velocity *= 0.4;
                }
                strip.timer = 15;
                strip.visible = false;
                strip.launched = true;
            } else {
                strip.velocity.y += 0.1;
                strip.end += strip.velocity;
                strip.start = position + strip.offset;
                strip.visible = true;
                if strip.timer != 0 {
                    strip.timer -= 1;
                } else if self.life > 40 {
                    strip.launched = false;
                }
            }
        }
        for drop in &mut self.drops {
            if !drop.launched {
                let delta = scatter(rng);
                drop.position = position + delta;
                drop.velocity = (self.direction + delta * 0.1) * ((rng.unit() + 2.) * 3.);
                if self.flags & 5 != 0 {
                    drop.velocity *= 0.4;
                }
                drop.tile = 0;
                drop.size = rng.unit() * 5. + 5.;
                drop.timer = rng.below(40) as u8;
                drop.launched = true;
            } else {
                drop.velocity.y += 0.15;
                drop.velocity *= 0.95;
                drop.position += drop.velocity;
                if drop.timer.is_multiple_of(10) && drop.tile < 3 {
                    drop.tile += 1;
                }
                drop.size += 0.1;
                if drop.timer != 0 {
                    drop.timer -= 1;
                } else if self.life > 40 {
                    drop.launched = false;
                }
            }
        }
        (self.life == Self::DURATION - 1).then_some(position)
    }

    pub fn new(
        model: u32,
        joint: u32,
        offset: Vec3,
        direction: [f32; 4],
        flags: u16,
        cut: i16,
    ) -> Self {
        Self {
            model,
            joint,
            offset,
            flags,
            cut,
            life: Self::DURATION,
            local: normalize(Vec3::from_slice(&direction))
                .extend(direction[3])
                .to_array(),
            ..Self::default()
        }
    }

    pub fn draw(&self, view: &mut View, eye_to_target: Vec3) {
        let axis = normalize(self.direction.cross(eye_to_target));
        for strip in &self.strips {
            if !strip.visible || !strip.launched || strip.timer == 0 {
                continue;
            }
            let mut length = f32::from(strip.timer) + 5.;
            if self.flags & 5 != 0 {
                length *= 0.2;
            }
            let side = axis * length;
            let corners = [
                strip.start - side,
                strip.start + side,
                strip.end - side,
                strip.end + side,
            ]
            .map(|p| Vec3::new(p.x, 0. - p.y, p.z));
            super::draw(view, corners, uv(0, true), 0xa0600000, true);
        }
        for (i, drop) in self.drops.iter().enumerate() {
            if !drop.launched || drop.timer == 0 {
                continue;
            }
            let mut matrix = view.facing(drop.position);
            matrix[3][3] = 1.;
            let r = drop.size;
            let corners = [[-r, -r, 0.], [r, -r, 0.], [-r, r, 0.], [r, r, 0.]];
            let projected = corners.map(|[x, y, z]| transform(&matrix, [x, y, z, 1.]));
            let Some(depth) = view.quad_depth4(projected) else {
                continue;
            };
            let uv = uv(drop.tile, i < 2);
            let points = std::array::from_fn(|j| Point {
                position: corners[j],
                uv: uv[j],
                color: 0xa0600000,
            });
            view.enqueue(depth, Material::Add(2), matrix, points);
        }
    }
}

fn uv(tile: u8, lower: bool) -> [[f32; 2]; 4] {
    let u = (f32::from(tile) * 32. + 0.5) / 256.;
    let v = if lower { 32.5 / 256. } else { 0.5 / 256. };
    std::array::from_fn(|j| {
        [
            if j & 1 == 0 { u } else { u + 31. / 256. },
            if j < 2 { v } else { v + 31. / 256. },
        ]
    })
}

#[test]
fn slow_joint_bleeding_tracks_the_pose_between_emissions() {
    let mut rng = Random(71);
    let mut emitter = Bleed::new(1, 11, Vec3::ZERO, [0., 1., 0., 0.], 5, 3);
    for _ in 0..3 {
        emitter.tick(crate::math::IDENTITY, &mut rng);
    }
    assert_eq!(rng.0, 71);
    emitter.tick(crate::math::IDENTITY, &mut rng);
    let seed = rng.0;
    assert_ne!(seed, 71);
    assert!(emitter.done(4));
    let mut joint = crate::math::IDENTITY;
    joint.swap(0, 1);
    let drop = emitter.drops[0].position;
    for _ in 0..3 {
        emitter.tick(joint, &mut rng);
    }
    assert_eq!(emitter.direction, Vec3::X);
    assert_eq!(emitter.drops[0].position, drop);
    emitter.tick(joint, &mut rng);
    assert_ne!(emitter.drops[0].position, drop);
    assert_eq!(rng.0, seed);
    for _ in 8..200 {
        assert!(!emitter.done(3));
        emitter.tick(joint, &mut rng);
    }
    assert!(emitter.done(3));
}
