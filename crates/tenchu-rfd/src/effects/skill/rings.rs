use super::*;
use std::f32::consts::PI;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Disc {
    radius: f32,
    growth: u8,
}

impl Disc {
    pub(super) fn step(&mut self) {
        if self.radius == 0. {
            self.radius = 50.;
            self.growth = 14;
        } else if self.growth != 0 {
            self.growth -= 1;
            self.radius += 8.;
        }
    }

    pub(super) fn draw(&self, view: &mut View, origin: Vec3) {
        if self.radius == 0. {
            return;
        }
        let world = world(origin);
        let (depth, outside) = view.test_point(world[3]);
        if outside {
            return;
        }
        let vertices = Vertex::square(self.radius, [0.625, 0.75, 0.75, 0.875]);
        let points = vertices.map(|v| Point {
            position: [v.x, 1., v.y],
            color: 0xa0706860,
            uv: [v.u, v.v],
        });
        view.enqueue(depth, Material::Add(2), world, points);
    }
}

const SEGMENTS: usize = 32;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Ring {
    wave: [f32; SEGMENTS],
    radius: f32,
    red: u8,
    green: u8,
    alpha: u8,
    angle: f32,
    spin: f32,
    growth: u8,
}

impl Ring {
    pub(super) fn new(spin: f32) -> Self {
        Self {
            spin,
            ..Self::default()
        }
    }

    pub(super) fn step(&mut self, frame: i16, rng: &mut Random) {
        let first = self.radius == 0.;
        let (amplitude, offset) = if first { (50., 120.) } else { (30., 100.) };
        for (slice, wave) in self.wave.iter_mut().enumerate() {
            let phase = f32::from(slice as i16 - frame / 2) / PI;
            *wave = wrap(phase).sin() * amplitude - offset;
        }
        if first {
            self.radius = 30.;
            self.alpha = 100;
            self.growth = 14;
        } else {
            if self.growth != 0 {
                self.growth -= 1;
                self.radius += 5.;
            }
            if frame < 70 && self.alpha >= 5 {
                self.alpha -= 5;
            }
        }
        self.red = rng.below(30) as u8 + 100;
        self.green = rng.below(30) as u8 + 100;
        if !first {
            self.angle = wrap(self.angle + self.spin);
        }
    }

    pub(super) fn draw(&self, view: &mut View, origin: Vec3) {
        if self.radius == 0. {
            return;
        }
        let world = world(origin);
        let depth = transform(&view.camera, world[3])[2];
        let start = view.header(depth, tag::STRIP_ADD, Some(2), world);
        let color = (u32::from(self.red) << 16) | (u32::from(self.green) << 8) | 0x70;
        // Re-evaluate the angle at a full turn, reusing only the first height.
        for slice in 0..=SEGMENTS {
            let angle = wrap(slice as f32 * TAU / SEGMENTS as f32 + self.angle);
            let x = angle.sin() * self.radius;
            let z = angle.cos() * self.radius;
            let wave = self.wave[slice % SEGMENTS];
            let scale = wave / -350. + 1.;
            let u = ((slice % 2 * 31 + 192) as f32 + 0.5) / 256.;
            let pair = [
                Point {
                    position: [x, 0., z],
                    color: color | (u32::from(self.alpha) << 24),
                    uv: [u, 127.5 / 256.],
                },
                Point {
                    position: [x * scale, -wave, z * scale],
                    color,
                    uv: [u, 64.5 / 256.],
                },
            ];
            view.words.extend_from_slice(bytemuck::cast_slice(&pair));
        }
        view.words.push((2 * (SEGMENTS + 1)) as u32);
        view.words[start] = (view.words.len() - start) as u32;
    }
}
