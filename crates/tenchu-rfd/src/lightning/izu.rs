use super::*;
use crate::{
    effects::{Material, Vertex, screen::ColorVertex},
    math::{IDENTITY, transform},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Strike {
    points: [Vec3; 30],
    spread: f32,
    jitter: [i32; 2],
    pub life: u8,
}

impl Strike {
    pub fn new(origin: Vec3, rng: &mut Random) -> Self {
        let mut points = [Vec3::ZERO; 30];
        points[0] = origin;
        points[29] = origin - Vec3::Y * 900.;
        Self {
            points,
            spread: 30.,
            jitter: [1, rng.below(10) + 1],
            life: 26,
        }
    }

    pub fn tick(&mut self, rng: &mut Random) {
        let mut x = if rng.unit() < 0.5 { -1. } else { 1. };
        let mut z = if rng.unit() < 0.5 { -1. } else { 1. };
        for i in 1..29 {
            if i == 15 {
                x = -x;
                z = -z;
            }
            let mut p = self.points[i - 1];
            p.x += rng.unit() * self.spread * x;
            p.z += rng.unit() * self.spread * z;
            p.y -= rng.unit() * 20. + 10.;
            self.points[i] = p;
        }
        if self.spread > 4. {
            self.spread *= 0.6;
        }
        self.life -= 1;
    }

    pub fn draw(&mut self, view: &mut View, rng: &mut Random) {
        if (10..14).contains(&self.life) {
            view.screen_quad(0xffffff, 0x80ffffff, true);
        }
        if self.life == 0 {
            return;
        }
        let ends = self.points.map(|p| {
            let point = transform(&IDENTITY, [p.x, -p.y, p.z, 1.]);
            let v = view.project(Vec3::from_slice(&point));
            ColorVertex {
                position: [v.x, v.y, 0., 1.],
                color: 0xaaaaaa60,
            }
        });
        let glow = Vertex::square(80., [224.5 / 256., 64.5 / 256., 255.5 / 256., 95.5 / 256.]);
        for i in 0..29 {
            let mut strokes = [[ends[i], ends[i + 1]]; 20];
            // The original draw changes the end jitter even on alternate callbacks.
            for line in &mut strokes {
                for axis in 0..2 {
                    for (p, jitter) in line.iter_mut().zip(self.jitter) {
                        p.position[axis] += rng.below(jitter) as f32;
                    }
                }
            }
            self.jitter = [self.jitter[1], rng.below(10) + 1];
            view.lines(&strokes);
            view.billboard(self.points[i], glow, 0x0c6e80b2, Material::Add(6));
        }
    }
}
