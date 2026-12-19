use super::{Droplet, SOURCE};
use crate::{
    effects::{Material, View},
    math::wrap,
    random::Random,
};
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(serde::Serialize, serde::Deserialize)]
pub(in crate::cascade) struct Stream {
    pub buffers: [u32; 2],
    path: Vec<(Vec3, f32)>,
    scroll: [f32; 2],
    period: f32,
    wave: [f32; 2],
    started: bool,
    spray: Vec<Droplet>,
}

impl Stream {
    pub(in crate::cascade) fn new(rng: &mut Random) -> Self {
        let mut distance = 0.;
        let mut speed = 0.;
        let mut rows = 0;
        while rows < 200 {
            for _ in 0..3 {
                speed += 0.2_f32;
                distance += speed;
            }
            if distance > 14127.3 {
                break;
            }
            rows += 1;
        }
        rows += 11;
        let mut p = SOURCE;
        p.z -= 500.;
        let mut width = 150.;
        let mut path = vec![(p, width)];
        speed = 0.;
        for row in 1..rows {
            if row < 10 {
                p.z += 50.;
            } else {
                for _ in 0..3 {
                    speed += 0.2;
                    p.y += speed;
                    p.z += 6.6;
                }
                width += 2.;
            }
            path.push((p, width));
        }
        let period = rng.unit() * 5. + 15.;
        Self {
            path,
            period,
            scroll: [0.; 2],
            wave: [0., period * 0.5],
            started: false,
            spray: (0..200)
                .map(|i| Droplet {
                    timer: i % 100,
                    ..Default::default()
                })
                .collect(),
            buffers: [0; 2],
        }
    }

    pub(in crate::cascade) fn rows(&self) -> u32 {
        self.path.len() as u32
    }

    pub(in crate::cascade) fn tick(&mut self, rng: &mut Random) {
        if self.started {
            for (scroll, change) in self.scroll.iter_mut().zip([8., 4.]) {
                *scroll -= change;
                if *scroll <= 0. {
                    *scroll += 256.;
                }
            }
            for t in &mut self.wave {
                *t += 1.;
                if *t >= self.period {
                    *t -= self.period;
                }
            }
        } else {
            self.started = true;
        }
        for s in &mut self.spray {
            if !s.active {
                let row = rng.below(self.path.len() as i32 - 20) as usize + 19;
                s.p = self.path[row].0;
                s.p.x += (rng.unit() - 0.5) * 500.;
                s.v = (self.path[row + 1].0 - self.path[row].0) * 0.01;
                s.size = rng.unit() * 10. + 10. + row as f32 * 0.5;
                s.active = true;
            } else {
                s.p += s.v;
                s.size += 2.;
                s.alpha = ((if s.timer < 50 { s.timer } else { 100 - s.timer }) / 2) as u8;
                if s.timer != 0 {
                    s.timer -= 1;
                } else {
                    s.timer = 100;
                    s.active = false;
                }
            }
        }
    }

    pub(in crate::cascade) fn draw(&self, view: &mut View, cut: i32) {
        for layer in [1, 0] {
            let mut wave = self.wave.map(|v| wrap(v / self.period * TAU).sin() * 5.);
            if layer == 1 {
                wave = wave.map(|v| v + 5.);
            }
            for (i, rows) in self.path.windows(2).enumerate() {
                for j in 0..4 {
                    let flip = i % 2 == j % 2;
                    let mut uv = [[0.; 2]; 4];
                    let points = std::array::from_fn(|k| {
                        let row = k / 2;
                        let column = j + ((k % 2) ^ usize::from(flip));
                        let (mut p, width) = rows[row];
                        p.x += match column {
                            0 => -width,
                            1 => -width * 0.5,
                            2 => 0.,
                            3 => width * 0.5,
                            _ => width,
                        };
                        p.y = -(p.y + wave[(k % 2) ^ row]);
                        if layer == 1 {
                            p.x -= 30.;
                        }
                        uv[k] = [
                            column as f32 * 0.078125,
                            self.scroll[layer] / 256. + (i % 20 + row) as f32 * 0.05,
                        ];
                        p
                    });
                    if let Some(depth) = view.quad_depth(points) {
                        view.world_quad(depth, Material::Add(235), points, uv, [0x40666678; 4]);
                    }
                }
            }
        }
        for (i, s) in self.spray[..100].iter().enumerate() {
            if !s.visible()
                || cut == 2 && (!i.is_multiple_of(2) || s.p.y > 1000.)
                || cut >= 9 && s.p.y < 13700.
            {
                continue;
            }
            let v = (i % 3 * 64) as f32 + 0.5;
            let vertices = s.square([80.5, v, 143.5, v + 63.]);
            view.billboard(
                s.p,
                vertices,
                (u32::from(s.alpha / 4) << 24) | 0x666678,
                Material::Alpha(235),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_layers_repeat_at_the_far_texture_edge() {
        let mut rng = Random(0x0412_3698);
        let mut stream = Stream::new(&mut rng);
        let (p, width) = stream.path.last().unwrap();
        assert_eq!(
            (p.y.to_bits(), p.z.to_bits(), *width),
            (14282.223_f32.to_bits(), (-5899.878_f32).to_bits(), 402.)
        );
        for _ in 0..65 {
            stream.tick(&mut rng);
        }
        assert_eq!(stream.scroll, [256., 256.]);
        stream.tick(&mut rng);
        assert_eq!(stream.scroll, [248., 252.]);
    }
}
