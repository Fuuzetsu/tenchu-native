//! The stage owns one ring of splash marks and independent expanding pools.
pub(crate) mod blade;
mod bleed;
pub(crate) use bleed::Bleed;
mod boss;
mod bridge;
mod hya;
mod imprints;
pub(crate) use bridge::{Cut, World};
pub use imprints::{BloodPatch, Wound};
pub(crate) mod impacts;
mod poison;
mod pools;
use poison::Emission;
mod spray;
use crate::{
    effects::{Material, View, align},
    random::Random,
    terrain::normalize,
};
use glam::Vec3;
pub use spray::{CutDroplet, Separation, SeveredSpray};
use tenchu_assets::darkness::blood::Tiles;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Blood {
    marks: Option<Box<Marks>>,
    pub wounds: Vec<Wound>,
    cut_flags: Option<u16>,
    serial: u32,
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    effects: std::collections::HashMap<u32, Effect>,
}

fn patch_id(serial: u32, corner: usize) -> u32 {
    serial.wrapping_mul(16) + corner as u32
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Venom(Emission),
    Pool(Box<pools::Pool>),
    Spray(spray::Spray),
    Bleed(Box<bleed::Bleed>),
    Burst(Box<boss::Burst>),
    SceneSpray(Box<hya::Spray>),
    SceneMarks(Box<hya::Marks>),
    Spots(Box<boss::Marks>),
    Steam(Box<boss::Steam>),
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Marks {
    id: u32,
    latest: usize,
    marks: [Mark; 32],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Mark {
    serial: u32,
    position: Vec3,
    normal: Vec3,
    ground: f32,
    wall: bool,
    stains: [Stain; 6],
    // The fourth component of the previous corner participates in the axis calculation.
    w: f32,
    point_w: f32,
    alpha: u8,
    life: u16,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Stain {
    corners: [Vec3; 4],
    delay: u8,
    tile: usize,
    drift: f32,
}

fn aligned_spot(origin: Vec3, center: Vec3, normal: Vec3, r: f32) -> [Vec3; 4] {
    let mut corners = [origin; 4];
    corners[0].x -= r;
    corners[1].z -= r;
    corners[2].z += r;
    corners[3].x += r;
    corners.map(|p| align(p, center, normal))
}

fn raised(stage: i32) -> bool {
    matches!(stage, 0 | 5 | 28)
}

// bloodWallAxis advances by one float for each point rather than one Vec4.
fn wall_axis([x, y, z, w, next]: [f32; 5]) -> Vec3 {
    let origin = Vec3::new(x, y, z);
    normalize((Vec3::new(y, z, w) - origin).cross(Vec3::new(z, w, next) - origin))
}

impl Marks {
    fn add(&mut self, serial: &mut u32, contact: spray::Contact) {
        self.latest = (self.latest + 1) & 31;
        let mark = &mut self.marks[self.latest];
        *serial = serial.wrapping_add(1);
        mark.serial = *serial;
        mark.position = Vec3::from_slice(&contact.position);
        mark.point_w = contact.position[3];
        mark.normal = contact.normal;
        mark.wall = contact.wall;
        mark.ground = contact.ground;
        mark.life = 2500;
    }
}

impl Mark {
    fn start(&mut self, stage: i32, rng: &mut Random) {
        let previous = self.stains[0].corners[0];
        let axis = if self.wall {
            wall_axis([
                previous.x,
                previous.y,
                previous.z,
                self.w,
                self.normal.x + previous.x,
            ])
        } else {
            Vec3::ZERO
        };
        self.w = if self.wall { self.point_w } else { 1. };
        for stain in &mut self.stains {
            let horizontal = (-0.5 + rng.unit()) * 80.;
            let vertical = (-0.5 + rng.unit()) * 80.;
            let radius = if self.normal.x != 0. || self.normal.z != 0. {
                rng.unit() * 12. + 3.
            } else {
                rng.unit() * 36. + 4.
            };
            if self.wall {
                stain.corners = [
                    horizontal,
                    horizontal - radius,
                    horizontal + radius,
                    horizontal,
                ]
                .map(|d| self.position + axis * d);
                stain.corners[0].y += vertical - radius;
                stain.corners[1].y += vertical;
                stain.corners[2].y += vertical;
                stain.corners[3].y += vertical + radius;
                stain.drift = radius * 0.01;
            } else {
                // This shift is cumulative across all six stains.
                if raised(stage) {
                    self.position.y -= 2.;
                }
                stain.corners = aligned_spot(
                    self.position + Vec3::new(horizontal, 0., vertical),
                    self.position,
                    self.normal,
                    radius,
                );
            }
            stain.tile = rng.below(12) as usize;
            stain.delay = rng.below(20) as u8;
        }
        self.alpha = 90;
    }

    fn tick(&mut self, stage: i32, rng: &mut Random) {
        if self.life == 2500 {
            self.start(stage, rng);
        } else {
            for stain in &mut self.stains {
                if stain.delay != 0 {
                    stain.delay -= 1;
                } else if self.wall {
                    for (i, p) in stain.corners.iter_mut().enumerate().skip(1) {
                        if p.y >= self.ground - 3. {
                            p.y = self.ground - 3.;
                            if i == 3 {
                                *p += normalize(self.normal) * 0.03;
                            }
                        } else {
                            p.y += stain.drift;
                        }
                    }
                }
            }
            if self.life < 90 {
                self.alpha = self.life as u8;
            }
        }
        self.life -= 1;
    }

    fn draw(&self, view: &mut View, tiles: &Tiles) {
        if self.life == 2500 {
            return;
        }
        for (i, stain) in self.stains.iter().enumerate() {
            let rgb = if i < 3 { 0x400000 } else { 0x1a6868 };
            let color = (u32::from(self.alpha) << 24) | rgb;
            let corners = stain.corners.map(|p| Vec3::new(p.x, -p.y, p.z));
            draw(view, corners, tiles.uv(stain.tile), color, i < 3);
        }
    }
}

fn draw(view: &mut View, corners: [Vec3; 4], uv: [[f32; 2]; 4], color: u32, regular: bool) {
    if let Some(depth) = view.quad_depth(corners) {
        let material = if regular {
            Material::Alpha(2)
        } else {
            Material::Subtract(2)
        };
        view.world_quad(depth, material, corners, uv, [color; 4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reused_slot_tilts_the_next_wall_mark() {
        let mut mark = Mark {
            normal: Vec3::Y,
            life: 2500,
            ..Default::default()
        };
        let mut random = Random(17);
        mark.tick(5, &mut random);
        assert_eq!(mark.position.y, -12.);
        assert_eq!(
            mark.stains.each_ref().map(|stain| stain.corners[0].y),
            [-2., -4., -6., -8., -10., -12.]
        );
        mark.life = 2500;
        mark.wall = true;
        mark.normal = Vec3::Z;
        mark.tick(5, &mut random);
        assert_ne!(mark.stains[0].corners[0].x, mark.position.x);
        let seed = random.0;
        for _ in 0..2499 {
            mark.tick(5, &mut random);
        }
        assert_eq!((mark.life, mark.alpha), (0, 1));
        assert_eq!(random.0, seed);
    }

    #[test]
    fn a_pool_on_the_raised_cutscene_floor_never_reprobes_the_ground() {
        let mut pool = pools::Pool::new(Vec3::Y * 42.);
        let mut random = Random(7);
        let mut probed = false;
        let mut ground = |_: Vec3| {
            probed = true;
            (0., Vec3::Y)
        };
        pool.tick(0, true, &mut random, &mut ground);
        let seed = random.0;
        for _ in 0..2599 {
            pool.tick(0, true, &mut random, &mut ground);
        }
        assert!(!probed);
        assert_eq!(pool.life, 0);
        assert_eq!(random.0, seed);
    }
}
