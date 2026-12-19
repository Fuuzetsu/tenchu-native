//! The camera follows different volumes in Echigoya and Buddha Temple.
//! A hidden cherry petal is still submitted, and may respawn that tick.
use super::{Material, Random, Vec3, View, scatter};
use crate::{
    effects::Point,
    math::{IDENTITY, rotation, wrap},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Leaf {
    position: Vec3,
    rotation: Vec3,
    alpha: u8,
    tile: Option<u8>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Leaves {
    particles: [Leaf; 20],
}

fn in_garden(p: Vec3) -> bool {
    p.x > 0. && p.x < 1750. && p.z > -10500. && p.z < -7000. && p.y > -1000.
        || p.x > 4500.
            && p.x < 7000.
            && p.z > -3500.
            && p.z < -1100.
            && p.y > -2000.
            && p.y < -1000.
}

fn in_maples(p: Vec3, regions: &[[f32; 6]]) -> bool {
    regions.iter().any(|&[x0, x1, y0, y1, z0, z1]| {
        p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 && p.z >= z0 && p.z <= z1
    })
}

impl Leaf {
    fn drift(&mut self, wind: Option<Vec3>, rng: &mut Random, cherry: bool) {
        let offset = Vec3::new(rng.unit() - 0.5, rng.unit(), rng.unit() - 0.5);
        if !cherry {
            self.position += offset;
        }
        if let Some(wind) = wind {
            self.position += wind;
        }
        if cherry {
            self.position += offset;
        }
        for angle in self.rotation.as_mut() {
            *angle = wrap(*angle + (rng.unit() - 0.5) * 0.5);
        }
    }

    fn draw(&self, i: usize, view: &mut View) {
        let p = self.position;
        let center = [p.x, -p.y, p.z, 1.];
        let (depth, outside) = view.test_point(center);
        if outside {
            return;
        }
        let mut world = IDENTITY;
        world[3] = center;
        let (size, color, u, v, span) = if let Some(tile) = self.tile {
            let rotation = rotation(self.rotation);
            world[0] = rotation[0];
            world[1] = rotation[1];
            world[2] = rotation[2];
            let rgb = match tile {
                0 => 0x808080,
                1 => 0xff9128,
                _ if i.is_multiple_of(2) => 0xc3945a,
                _ => 0xc37864,
            };
            (
                16.,
                u32::from(self.alpha) << 24 | rgb,
                f32::from(tile) * 32. + 128.5,
                0.5,
                31.,
            )
        } else {
            (3., u32::from(self.alpha) << 25 | 0x744444, 32.5, 176.5, 15.)
        };
        let corners = [
            [size, 0., 0.],
            [0., 0., size],
            [0., 0., -size],
            [-size, 0., 0.],
        ];
        let points = std::array::from_fn(|j| {
            // Cherry multiplies rotation by a corner translation and
            // transforms the origin. Only maple rotates the final quad.
            let position = corners[j];
            Point {
                position,
                color,
                uv: [
                    (u + if j >= 2 { span } else { 0. }) / 256.,
                    (v + if j & 1 != 0 { span } else { 0. }) / 256.,
                ],
            }
        });
        view.enqueue(depth, Material::Alpha(4), world, points);
    }
}

impl Leaves {
    pub(super) fn cherry(center: Vec3, rng: &mut Random) -> Self {
        let mut leaves = Self::default();
        for leaf in &mut leaves.particles {
            leaf.position = scatter(center, 1000., rng);
            leaf.position.y -= rng.unit() * 500.;
        }
        leaves
    }

    pub(super) fn petals(
        &mut self,
        center: Vec3,
        wind: Option<Vec3>,
        rng: &mut Random,
        ripples: &mut Vec<[f32; 4]>,
    ) {
        for leaf in &mut self.particles {
            let p = leaf.position;
            let dx = center.x - p.x;
            let dz = center.z - p.z;
            let radius = (dx * dx + dz * dz).sqrt();
            if (5541. ..6510.).contains(&p.x) && (-2782. ..-1824.).contains(&p.z) && p.y >= -1020. {
                leaf.position.y = -1020.;
                if leaf.alpha == 119 {
                    ripples.push(leaf.position.extend(1.).to_array());
                }
                leaf.alpha = leaf.alpha.saturating_sub(1);
            } else {
                leaf.drift(wind, rng, true);
                // The radial expression never reaches the minimum of 64.
                leaf.alpha = 119;
            }
            if !in_garden(leaf.position) {
                leaf.alpha = 0;
            }
            if radius > 700. || leaf.position.x - center.x > 500. || leaf.alpha == 0 {
                leaf.position = scatter(center, 800., rng);
                leaf.position.y -= rng.unit() * 300. + 200.;
            }
        }
    }

    pub(super) fn maples(&mut self, center: Vec3, wind: Option<Vec3>, rng: &mut Random) {
        for leaf in &mut self.particles {
            if leaf.tile.is_none() {
                leaf.position = scatter(center, 800., rng);
                leaf.position.y -= rng.unit() * 300.;
                leaf.tile = Some(rng.below(4) as u8);
                leaf.alpha = 0;
            }
            let radius = center.distance(leaf.position);
            leaf.drift(wind, rng, false);
            if radius < 700. {
                if leaf.alpha < 240 {
                    leaf.alpha += 20;
                }
            } else if leaf.alpha >= 10 {
                leaf.alpha -= 10;
            } else {
                leaf.tile = None;
            }
        }
    }

    pub(super) fn draw(&self, view: &mut View, regions: Option<&[[f32; 6]]>) {
        for (i, leaf) in self.particles.iter().enumerate() {
            if regions.is_none_or(|r| leaf.tile.is_some() && in_maples(leaf.position, r)) {
                leaf.draw(i, view);
            }
        }
    }
}

#[test]
fn settling_petal_makes_a_single_ripple_before_fading() {
    let mut rng = Random(5);
    let mut leaves = Leaves::default();
    let mut ripples = Vec::new();
    let center = Vec3::new(5800., -1019., -2134.);
    leaves.particles[0].position = center;
    leaves.particles[0].alpha = 119;
    leaves.petals(center, None, &mut rng, &mut ripples);
    leaves.petals(center, Some(Vec3::ONE), &mut rng, &mut ripples);
    assert_eq!(ripples, [[5800., -1020., -2134., 1.]]);
    assert_eq!(leaves.particles[0].alpha, 117);
}
