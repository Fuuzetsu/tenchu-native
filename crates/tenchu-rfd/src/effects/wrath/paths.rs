//! The short arcs keep drawing their last shape between bursts. The tall
//! bolts keep jittering after their light has gone out.
use super::{Random, Vec3, View};
use crate::{
    effects::{Point, scatter, tag},
    math::IDENTITY,
    terrain::normalize,
};
use bytemuck::cast_slice;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Path<const N: usize> {
    #[serde(with = "serde_big_array::BigArray")]
    points: [Vec3; N],
    #[serde(with = "serde_big_array::BigArray")]
    widths: [f32; N],
    life: Option<u8>,
    delay: u8,
}

impl<const N: usize> Default for Path<N> {
    fn default() -> Self {
        Self {
            points: [Vec3::ZERO; N],
            widths: [0.; N],
            life: None,
            delay: 0,
        }
    }
}

impl Path<10> {
    pub fn arc(&mut self, origin: Vec3, radius: f32, rng: &mut Random) {
        if let Some(life) = self.life {
            for p in &mut self.points {
                *p += Vec3::from_slice(&scatter(rng, 6.));
            }
            for w in &mut self.widths[1..9] {
                *w = (rng.unit() + 1.) * 3.;
            }
            self.life = life.checked_sub(1);
            if self.life.is_none() {
                self.delay = rng.below(20) as u8;
            }
        } else if self.delay != 0 {
            self.delay -= 1;
        } else {
            let delta = Vec3::new(
                (rng.unit() - 0.5) * 5.,
                (rng.unit() - 1.) * 2.,
                (rng.unit() - 0.5) * 5.,
            );
            let step = normalize(delta) * (radius * 0.5 * 0.02 * ((rng.unit() + 1.) * 6.));
            self.points[0] = origin + delta;
            for j in 1..10 {
                self.points[j] = self.points[j - 1] + step + Vec3::from_slice(&scatter(rng, 6.));
            }
            for w in &mut self.widths {
                *w = (rng.unit() + 1.) * 3.;
            }
            self.life = Some((rng.below(6) + 2) as u8);
        }
    }
}

impl Path<12> {
    pub fn bolt(&mut self, origin: Vec3, rng: &mut Random) {
        if let Some(life) = &mut self.life {
            for p in &mut self.points {
                *p += Vec3::from_slice(&scatter(rng, 10.));
            }
            for w in &mut self.widths[..11] {
                *w += (rng.unit() - 0.5) * 2.;
            }
            *life = life.saturating_sub(1);
        } else {
            self.points[0] = crate::weather::scatter(origin, 20., rng);
            for i in 1..12 {
                let delta = Vec3::new(
                    (rng.unit() - 0.5) * 20.,
                    (rng.unit() - 1.5) * 30.,
                    (rng.unit() - 0.5) * 20.,
                );
                self.points[i] = self.points[i - 1] + delta;
            }
            for w in &mut self.widths[..11] {
                *w = (rng.unit() + 1.) * 4.;
            }
            self.widths[11] = 1.;
            self.life = Some((rng.below(6) + 10) as u8);
        }
    }
}

impl<const N: usize> Path<N> {
    fn strip(&self, view: &mut View, vertical: bool) {
        let start = view.header(0., tag::QUADS_ADD, Some(6), IDENTITY);
        for edge in 0..N - 1 {
            let quad = [0, 1, 3, 2].map(|i| {
                let end = i / 2;
                let n = edge + end;
                let p = self.points[n];
                let mut v = [p.x, -p.y, p.z];
                let axis = usize::from(!vertical);
                v[axis] += if i & 1 == 0 {
                    -self.widths[n]
                } else {
                    self.widths[n]
                };
                let alpha = if vertical {
                    (N - n) * 20
                } else if self.delay == 0 {
                    (N - n) * 10
                } else {
                    (usize::from(self.delay) - end) * 5
                };
                Point {
                    position: v,
                    color: (alpha as u32) << 24 | 0x505080,
                    uv: [[64.5, 95.5][i % 2] / 256., [144.5, 159.5][end] / 256.],
                }
            });
            view.words.extend_from_slice(cast_slice(&quad));
        }
        view.words.push((N - 1) as u32);
        view.words[start] = (view.words.len() - start) as u32;
    }

    fn halo(&self, view: &mut View, size: f32) {
        let points = self.points.map(|p| Vec3::new(p.x, -p.y, p.z));
        let center = points.iter().copied().sum::<Vec3>() * (1. / N as f32);
        let mut world = view.world;
        world[3] = center.extend(1.).to_array();
        let start = view.header(0., tag::QUADS_ADD, Some(6), world);
        for p in points {
            let offset = -center + p;
            let quad = [0, 1, 3, 2].map(|i| Point {
                position: [
                    offset.x + [-size, size][i % 2],
                    offset.y + [-size, size][i / 2],
                    offset.z,
                ],
                color: 0x06505080,
                uv: [[224.5, 255.5][i % 2] / 256., [64.5, 95.5][i / 2] / 256.],
            });
            view.words.extend_from_slice(cast_slice(&quad));
        }
        view.words.push(N as u32);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(super) fn draw<const N: usize>(view: &mut View, paths: &[Path<N>], vertical: bool) {
    let visible = || {
        paths
            .iter()
            .filter(|path| !vertical || path.life.unwrap_or(0) != 0)
    };
    for path in visible() {
        path.strip(view, vertical);
    }
    for path in visible() {
        path.halo(view, if vertical { 40. } else { 20. });
    }
}

#[test]
fn spent_bolts_still_use_the_random_stream_without_drawing() {
    let mut path = Path::<12> {
        life: Some(0),
        ..Path::default()
    };
    let mut rng = Random(50);
    path.bolt(Vec3::ZERO, &mut rng);
    let mut expected = Random(50);
    for _ in 0..47 {
        expected.next();
    }
    assert_eq!(rng.0, expected.0);
    let mut view = View::new(IDENTITY, IDENTITY);
    draw(&mut view, &[path], true);
    assert!(view.offsets.is_empty());
}
