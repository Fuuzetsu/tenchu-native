use super::{Color, Point, Settings, Sky, normal, vertex};
use std::f32::consts::PI;

const CORNERS: [[i32; 2]; 4] = [[0, 0], [1, 0], [0, 1], [1, 1]];

fn point(i: i32, j: i32) -> Point {
    let angle = |v: i32| (PI / 180.) * (180. - 22.5 * v as f32);
    let (sx, cx) = angle(i).sin_cos();
    let (sz, cz) = angle(j).sin_cos();
    [400. * cx, 400. * 0.22 * sx * -sz, 400. * cz]
}

impl Settings {
    fn shade(&self, x: i32, z: i32) -> Color {
        std::array::from_fn(|i| {
            let center = self.center[i];
            let edge = self.edge[i];
            let step = (edge - center) / 4;
            let shade = |at| match at {
                0..=3 => edge - step * at,
                8 => edge,
                _ => center + step * (at - 4),
            };
            if step > 0 {
                shade(z).max(shade(x))
            } else {
                shade(z).min(shade(x))
            }
        })
    }
}

fn color(corners: &[Color; 4], x: i32, z: i32, divide: i32) -> Color {
    let step = |a: i32, b: i32, i| {
        if i < divide {
            a + (b - a) / divide * i
        } else {
            b
        }
    };
    std::array::from_fn(|i| {
        let top = step(corners[0][i], corners[1][i], x);
        let bottom = step(corners[2][i], corners[3][i], x);
        step(top, bottom, z)
    })
}

fn pitch([x, y, z]: Point) -> f32 {
    let (s, c) = (-x.atan2(z)).sin_cos();
    y.atan2(-s * x + c * z)
}

impl Sky {
    pub(super) fn canopy(&mut self, settings: &Settings) {
        let [width, height] = settings.repeat.map(|n| n * 256 / 8);
        for j in 0..8 {
            for i in 0..8 {
                let divide = match (i, j) {
                    (2..=5, 2..=5) => 4,
                    (1..=6, 1..=6) => 2,
                    _ => 1,
                };
                let [a, b, c, d] = CORNERS.map(|[x, z]| point(i + x, j + z));
                let colors = CORNERS.map(|[x, z]| settings.shade(i + x, j + z));
                let tex_u = i * width % 256;
                let tex_v = j * height % 256;
                let fraction = 1. / divide as f32;
                let dx = fraction * (b[0] - a[0]);
                let dz = fraction * (c[2] - a[2]);
                let top = fraction * (b[1] - a[1]);
                let bottom = fraction * (d[1] - c[1]);
                let edge = c[1] - a[1];
                let mut near = a[2];
                for row in 0..divide {
                    let far = if row + 1 == divide { c[2] } else { near + dz };
                    let mut left = a[0];
                    for column in 0..divide {
                        let right = if column + 1 == divide {
                            b[0]
                        } else {
                            left + dx
                        };
                        let quad = CORNERS.map(|[x, z]| {
                            let u = column + x;
                            let v = row + z;
                            let col = u as f32;
                            let dy = fraction * (edge + bottom * col - top * col);
                            let y = a[1] + top * col + dy * row as f32;
                            let pos = [
                                if x == 0 { left } else { right },
                                if z == 0 { y } else { y + dy },
                                if z == 0 { near } else { far },
                            ];
                            vertex(
                                pos,
                                tex_u + u * (width / divide),
                                tex_v + v * (height / divide),
                                color(&colors, u, v, divide),
                            )
                        });
                        let [p, q, r, s] = quad.map(|v| v.position);
                        let first = normal(p, q, r);
                        let second = normal(q, s, r);
                        let facing = if pitch(first) < pitch(second) {
                            first
                        } else {
                            second
                        };
                        self.add(&quad, facing, Some([left, near, right, far]));
                        left = right;
                    }
                    near = far;
                }
            }
        }
    }
}
