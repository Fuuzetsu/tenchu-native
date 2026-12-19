//! The lightning flash ends first. The sparks and rings outlast it and
//! the smoke keeps moving for another ten ticks after the strike.
use super::{Material, Point, Random, Vec3, Vertex, View, card, math, paths, square};
use crate::{effects::scatter, lighting::bank::Bank, math::wrap};
use std::f32::consts::{PI, TAU};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Ember {
    p: Vec3,
    velocity: Vec3,
    size: f32,
    life: Option<u8>,
    alpha: u8,
}

impl Ember {
    fn advance(&mut self, center: Vec3, life: u8, rng: &mut Random) {
        if let Some(time) = self.life {
            self.velocity.y += 0.2;
            self.p += self.velocity;
            self.alpha = time * 2;
            self.life = time.checked_sub(1);
        } else {
            self.velocity = Vec3::new(
                (rng.unit() - 0.5) * 10.,
                (rng.unit() - 2.) * 4.,
                (rng.unit() - 0.5) * 10.,
            );
            self.p = center + self.velocity;
            self.size = rng.unit() * 1.5 + 0.5;
            self.life = Some(rng.below(i32::from(life)) as u8);
            self.alpha = 0;
        }
    }

    fn draw(&self, view: &mut View) {
        let v = Vertex::square(self.size, [160.5, 192.5, 191.5, 223.5].map(|n| n / 256.));
        card(
            view,
            self.p,
            v,
            u32::from(self.alpha) << 24 | 0x505080,
            Material::Add(2),
            false,
        );
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Face {
    corners: [Vec3; 4],
    angles: [f32; 4],
    spin: f32,
    radius: f32,
    rotation: math::Matrix,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            corners: [Vec3::ZERO; 4],
            angles: std::array::from_fn(|i| wrap(i as f32 * PI / 2.)),
            spin: 0.,
            radius: 0.,
            rotation: math::IDENTITY,
        }
    }
}

impl Face {
    fn start(&mut self, origin: Vec3, rng: &mut Random) {
        self.spin = (rng.unit() - 0.5) * 0.1;
        let [x, y, z, _] = scatter(rng, TAU);
        self.rotation = math::multiply(math::rotation_x(x), math::rotation_y(y));
        if z.to_bits() != 0 {
            self.rotation = math::multiply(self.rotation, math::rotation_z(z));
        }
        self.radius = rng.unit() * 10.;
        self.corners.fill(origin);
    }

    fn spin(&mut self, center: Vec3, spin: f32, radius: f32) {
        for (p, angle) in self.corners.iter_mut().zip(&mut self.angles) {
            *angle = wrap(*angle + spin);
            let offset = [angle.sin() * radius, 0., angle.cos() * radius, 0.];
            *p = center + Vec3::from_slice(&math::transform(&self.rotation, offset));
        }
    }

    fn draw(&self, view: &mut View, alpha: u8) {
        let color = u32::from(alpha) << 24 | 0x808080;
        let uv = [
            [0.002, 0.502],
            [0.4355, 0.502],
            [0.4355, 0.9355],
            [0.002, 0.9355],
        ];
        let points = self.corners.map(|p| Vec3::new(p.x, -p.y, p.z));
        view.world_quad(0., Material::Add(8), points, uv, [color; 4]);
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Strike {
    center: Vec3,
    radius: f32,
    arcs: [paths::Path<10>; 10],
    bolts: [paths::Path<12>; 4],
    sparks: [Ember; 6],
    rings: [Face; 2],
    planes: [Face; 4],
    alpha: u8,
}

impl Strike {
    pub fn new(center: Vec3) -> Self {
        Self {
            center,
            ..Self::default()
        }
    }

    pub fn advance(&mut self, life: u8, rng: &mut Random, lights: &mut Bank) {
        lights.flash(self.center.to_array(), [80. / 128., 80. / 128., 1.], 500.);
        if self.radius < 200. {
            self.radius += 20.;
        }
        if life >= 30 {
            for arc in &mut self.arcs {
                arc.arc(self.center, self.radius, rng);
            }
            for bolt in &mut self.bolts {
                bolt.bolt(self.center, rng);
            }
        }
        for spark in &mut self.sparks {
            spark.advance(self.center, life, rng);
        }
        for (ring, speed) in self.rings.iter_mut().zip([0.02, 0.04]) {
            ring.spin(self.center - Vec3::Y * 4., speed, 200.);
        }
        let origin = self.center - Vec3::Y * 50.;
        if life == 49 {
            for plane in &mut self.planes {
                plane.start(origin, rng);
            }
            self.alpha = 200;
        } else {
            for plane in &mut self.planes {
                plane.radius += 12.5;
                plane.spin(origin, plane.spin, plane.radius);
            }
            self.alpha = self.alpha.saturating_sub(8);
        }
    }

    fn glow(&self, view: &mut View, remaining: u8) {
        let mut world = math::IDENTITY;
        world[3] = [self.center.x, -(self.center.y - 2.), self.center.z, 1.];
        let depth = math::transform(&view.camera, world[3])[2];
        let color = u32::from(remaining.min(10) * 4) << 24 | 0x505080;
        let v = Vertex::square(self.radius, [0.875, 0.25, 1., 0.375]);
        let points = v.map(|v| Point {
            position: [v.x, 0., v.y],
            uv: [v.u, v.v],
            color,
        });
        view.enqueue(depth, Material::Add(6), world, points);
    }

    pub fn draw(&self, view: &mut View, life: u8) {
        if (30..50).contains(&life) {
            self.glow(view, life - 30);
            paths::draw(view, &self.arcs, false);
            paths::draw(view, &self.bolts, true);
        }
        // Six sparks and four planes advance. Only five and two are drawn.
        for spark in &self.sparks[..5] {
            spark.draw(view);
        }
        if life != 50 {
            for ring in &self.rings {
                ring.draw(view, life * 2);
            }
        }
        if self.alpha != 0 {
            for plane in &self.planes[..2] {
                plane.draw(view, self.alpha);
            }
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Puff {
    p: Vec3,
    velocity: Vec3,
    size: f32,
    alpha: u8,
    tile: u8,
    remaining: Option<u8>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Smoke {
    center: Vec3,
    puffs: [Puff; 30],
}

impl Smoke {
    pub fn new(center: Vec3) -> Self {
        Self {
            center,
            puffs: Default::default(),
        }
    }

    pub fn advance(&mut self, life: u8, rng: &mut Random) {
        let emission = life.saturating_sub(10);
        for (i, puff) in self.puffs.iter_mut().enumerate() {
            if let Some(time) = puff.remaining {
                puff.velocity *= if emission > 10 { 0.9 } else { 0.98 };
                puff.velocity.y -= 0.15;
                puff.p += puff.velocity;
                puff.size -= 0.5;
                puff.alpha = time;
                puff.remaining = (time != 0 || life <= 40).then_some(time.saturating_sub(1));
            } else {
                puff.p = self.center
                    + Vec3::new(
                        (rng.unit() - 0.5) * 30.,
                        (rng.unit() - 0.5) * 20.,
                        (rng.unit() - 0.5) * 30.,
                    );
                let angle = wrap(i as f32 / 30. * TAU);
                puff.velocity = Vec3::new(angle.sin() * 15., 0., angle.cos() * 15.);
                if emission < 40 {
                    puff.velocity *= 0.4;
                }
                puff.size = rng.unit() * 50. + 100.;
                puff.tile = rng.below(4) as u8;
                puff.alpha = 0;
                puff.remaining = Some(rng.below(40) as u8);
            }
        }
    }

    pub fn draw(&self, view: &mut View, scale: f32) {
        for (i, puff) in self.puffs.iter().enumerate() {
            if puff.remaining.unwrap_or(0) == 0 {
                continue;
            }
            let left = f32::from(puff.tile) * 32. + 0.5;
            let mut v = square(puff.size, [left, 0.5, left + 31., 31.5].map(|n| n / 256.));
            for point in &mut v {
                point.y *= scale;
            }
            let material = if i & 1 != 0 {
                Material::Subtract(6)
            } else {
                Material::Add(6)
            };
            card(
                view,
                puff.p,
                v,
                u32::from(puff.alpha) << 24 | 0x828278,
                material,
                false,
            );
        }
    }
}
