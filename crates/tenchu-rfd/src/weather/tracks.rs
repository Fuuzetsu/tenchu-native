use super::*;
use crate::math::{Matrix, rotation_x, rotation_y, rotation_z, transform};

#[derive(Default, Clone, Copy)]
struct Print {
    corners: [Vec3; 4],
    normal: Vec3,
    age: u16,
    alpha: u8,
    grounded: bool,
}

pub(super) struct Tracks {
    pub actor: u32,
    scale: f32,
    slots: [Print; 128],
}

#[derive(Clone, Copy, Default)]
pub(super) struct Pose {
    pub p: Vec3,
    pub angles: Vec3,
}

fn rotate(p: Vec3, m: Matrix) -> Vec3 {
    Vec3::from_slice(&transform(&m, p.extend(1.).to_array()))
}

fn align(p: Vec3, center: Vec3, n: Vec3) -> Vec3 {
    let mut delta = p - center;
    let [x, y, z] = (n * 10000.).as_ivec3().to_array();
    if x == 0 || y != 0 || z != 0 {
        delta = rotate(delta, rotation_x(n.z.atan2(n.y)));
    }
    if z == 0 || x != 0 || y != 0 {
        delta = rotate(delta, rotation_z(-n.x.atan2(n.y)));
    }
    delta + center
}

impl Tracks {
    pub fn new(actor: u32, scale: f32) -> Self {
        Self {
            actor,
            scale,
            slots: std::array::from_fn(|i| Print {
                age: i as u16 * 6,
                ..Default::default()
            }),
        }
    }

    pub fn tick(
        &mut self,
        pose: Pose,
        last: &mut Pose,
        tables: &Snow,
        terrain: &Terrain,
        foot: impl Fn(u32) -> Result<Vec3>,
    ) -> Result<()> {
        let a = pose.angles;
        for (i, s) in self.slots.iter_mut().enumerate() {
            if s.age == 0 {
                let p = foot(if i % 2 == 0 { 25 } else { 30 })?;
                // The slope read after placement is used on the next pass through this slot.
                s.corners = tables.corners.map(|corner| {
                    let mut d = Vec3::from_array(corner) * self.scale;
                    d = rotate(d, rotation_x(a.x));
                    d = rotate(d, rotation_y(a.y));
                    if a.z.to_bits() != 0 {
                        d = rotate(d, rotation_z(a.z));
                    }
                    align(d + p, p, s.normal)
                });
                s.alpha = 128;
                s.normal = terrain.normal_at(p);
                s.grounded = terrain.height(p, false).0 <= p.y + 5.
                    && !(last.p.x == pose.p.x
                        && last.p.z == pose.p.z
                        && last.angles.x == a.x
                        && last.angles.z == a.z);
            }
            if s.age.is_multiple_of(4) {
                s.alpha = s.alpha.saturating_sub(1);
            }
            s.age = (s.age + 1) % 768;
        }
        *last = pose;
        Ok(())
    }

    pub fn draw(&self, view: &mut View) {
        let uv = [[128.5, 0.5], [128.5, 63.5], [159.5, 0.5], [159.5, 63.5]]
            .map(|[u, v]| [u / 256., v / 256.]);
        for shadow in [false, true] {
            for s in &self.slots {
                if !s.grounded {
                    continue;
                }
                let corners = s
                    .corners
                    .map(|p| Vec3::new(p.x, if shadow { -p.y + 5. } else { -p.y }, p.z));
                let [a, b, c, d] = corners;
                let center = (a + b + c + d) * 0.25;
                let (depth, clipped) = view.test_point(center.extend(1.).to_array());
                if clipped {
                    continue;
                }
                let (mat, color) = if shadow {
                    (Material::Alpha(4), u32::from(s.alpha / 2) << 24)
                } else {
                    (Material::Add(4), (u32::from(s.alpha) << 24) | 0x282020)
                };
                view.world_quad(depth, mat, corners, uv, [color; 4]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprint_uses_previous_slope_and_ignores_yaw_only_motion() {
        let mut tracks = Tracks::new(0, 1.);
        tracks.slots[0].normal = Vec3::Z;
        let terrain = Terrain::default();
        let mut last = Pose::default();
        let mut pose = Pose {
            p: Vec3::X,
            angles: Vec3::ZERO,
        };
        let tables = Snow {
            corners: [[0., 0., 3.]; 4],
            ..Snow::default()
        };
        let foot = |i| Ok(Vec3::X * i as f32);
        tracks
            .tick(pose, &mut last, &tables, &terrain, foot)
            .unwrap();
        let print = tracks.slots[0];
        assert!(print.grounded);
        assert!(print.corners[0].distance(Vec3::new(25., -3., 0.)) < 0.0001);
        assert_eq!(print.alpha, 127);
        pose.angles.y = 1.;
        for _ in 0..6 {
            tracks
                .tick(pose, &mut last, &tables, &terrain, foot)
                .unwrap();
        }
        assert_eq!(tracks.slots[127].age, 1);
        assert!(!tracks.slots[127].grounded);
    }
}
