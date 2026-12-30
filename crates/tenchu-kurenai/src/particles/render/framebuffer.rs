//! tnDispPolyFT4_FBuffer samples two diagonally inset screen corners.
//! EfDrawDistortionMesh warps the projected grid but retains its original
//! texture coordinates and reciprocal depths.
use super::{Blend, Draw, Primitive, Projection, Texture, Vec3, Vec4, Vertex};
use crate::{
    math::{normalized, sin_cos},
    particles::Particle,
};

struct Sprite {
    xy: [i32; 2],
    half: [i32; 2],
    z: f32,
}

impl Sprite {
    fn project(view: Projection, p: &Particle) -> Option<Self> {
        let center = view.project(p.position)?;
        let w = p.size.x * center.w * view.focal_length;
        let h = p.size.y * center.w * view.focal_length * view.scale_y;
        let half = [w, h].map(|x| (x * 16.) as i32);
        if half[0] > 8192 || half[1] > 8192 {
            return None;
        }
        Some(Self {
            xy: [center.x, center.y].map(|x| (x * 16.) as i32),
            half,
            z: center.z.trunc(),
        })
    }

    fn quad(self, divisor: u8, alpha: u8) -> Primitive {
        let [x, y] = self.xy;
        let [w, h] = self.half;
        let left = (x - w).max(0x7000);
        let right = (x + w).min(0x9000);
        let top = (y - h).max(0x7900);
        let bottom = (y + h).min(0x8700);
        let mut xy = [[left, top], [right, top], [left, bottom], [right, bottom]];
        if divisor != 0 {
            let divisor = i32::from(divisor);
            if left != 0x7000 && right != 0x9000 {
                xy[0][0] += w / divisor;
                xy[3][0] -= w / divisor;
            }
            if top != 0x7900 && bottom != 0x8700 {
                xy[1][1] += h / divisor;
                xy[2][1] -= h / divisor;
            }
        }
        Primitive::Quad(std::array::from_fn(|i| {
            let [x, y] = xy[i];
            Vertex {
                position: Vec4::new(x as f32 / 16., y as f32 / 16., self.z, 1.),
                uv: [
                    (x - 0x7000 + if i & 1 == 0 { 8 } else { -8 }) as f32 / 16.,
                    (y - 0x7900 + if i < 2 { 8 } else { -8 }) as f32 / 16.,
                ],
                color: [128, 128, 128, alpha],
            }
        }))
    }
}

pub(in crate::particles) fn warp(
    samples: &mut [Particle],
    view: Projection,
    other: Option<Projection>,
    random: &mut crate::random::Random,
    timer: &mut dyn FnMut() -> u16,
) {
    for p in samples {
        p.warp_divisor = if p.life > 0
            && p.delay == 0
            && std::iter::once(view)
                .chain(other)
                .any(|v| v.particle_range(p.position) && Sprite::project(v, p).is_some())
        {
            (random.integer(3, timer()) + 2) as u8
        } else {
            0
        };
    }
}

impl Draw<'_> {
    pub(super) fn framebuffer(&mut self, p: &Particle, blend: Blend) {
        if let Some(sprite) = Sprite::project(self.view, p) {
            (self.emit)(
                Texture::Framebuffer,
                blend,
                sprite.quad(p.warp_divisor, p.color[3]),
            );
        }
    }

    pub(super) fn distort(&mut self, p: &Particle, angle: f32, blend: Blend) {
        if self.project(p.position).is_none() {
            return;
        }
        let normal = normalized(if p.velocity == Vec3::ZERO {
            self.view.eye - self.view.target
        } else {
            p.velocity
        });
        let up = if normal.x == 0. && normal.z == 0. {
            Vec3::Z
        } else {
            Vec3::Y
        };
        let axis = normalized(up.cross(normal));
        let up = normalized(normal.cross(axis));
        let (s, c) = sin_cos(angle);
        let radius = p.size.x;
        let horizontal = axis * (c * radius) + up * (s * radius);
        let vertical = axis * (-s * radius) + up * (c * radius);
        let mut start = p.position - horizontal - vertical;
        let step = horizontal * (2. / 5.);
        let next_row = vertical * (2. / 5.);
        let mut grid = [None; 36];
        for row in 0..6 {
            for column in 0..6 {
                let position = start + step * column as f32;
                grid[row * 6 + column] = self.grid_point(p, position, row, column);
            }
            start += next_row;
        }
        let mut capture = true;
        for row in 0..5 {
            for column in 0..5 {
                let i = row * 6 + column;
                if let [Some(a), Some(b), Some(c), Some(d)] =
                    [grid[i], grid[i + 1], grid[i + 6], grid[i + 7]]
                {
                    (self.emit)(
                        Texture::Distortion { capture },
                        blend,
                        Primitive::Quad([a, b, c, d]),
                    );
                    capture = false;
                }
            }
        }
    }

    fn grid_point(
        &self,
        p: &Particle,
        position: Vec3,
        row: usize,
        column: usize,
    ) -> Option<Vertex> {
        let (mut point, mut visible) = self.projected(position)?;
        point.x = point.x.clamp(1792., 2304.);
        point.y = point.y.clamp(1936., 2160.);
        let uv = [
            (point.x - 1792.) * 16. / 8208. * 256.,
            (point.y - 1936.) * 16. / 4112. * 256.,
        ];
        let mut color = p.color;
        color[3] = 0;
        if (1..5).contains(&row) && (1..5).contains(&column) {
            let delta = position - p.position;
            let distance = delta.length();
            let radius = p.size.x;
            if distance < radius * 0.99 {
                color[3] = p.color[3];
                if distance > radius * 0.01 {
                    let displaced =
                        p.position + normalized(delta) * (radius - p.size.z * (radius - distance));
                    let (xy, in_view) = self.projected(displaced)?;
                    point = xy.with_w(point.w);
                    visible = in_view;
                }
            }
        }
        visible.then_some(Vertex {
            position: point,
            uv,
            color,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::View, random::Random};

    #[test]
    fn visible_framebuffer_corners_and_timer_draws() {
        let view = Projection::player(
            View {
                eye: Vec3::ZERO,
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let mut p = Particle::default();
        p.position = Vec3::Z * 450.;
        p.size = Vec3::new(128., 48., 1.);
        p.life = 40;
        let mut off = p.clone();
        off.position.z = -10.;
        let mut delayed = p.clone();
        delayed.delay = 1;
        let mut wide = p.clone();
        wide.size.x = 513.;
        let mut samples = [off, delayed, p, wide];
        let mut rng = Random::default();
        let mut draws = 0;
        warp(&mut samples, view, None, &mut rng, &mut || {
            draws += 1;
            0
        });
        assert_eq!(draws, 1);
        assert_eq!(samples.each_ref().map(|p| p.warp_divisor), [0, 0, 2, 0]);
        let p = &mut samples[2];
        let Primitive::Quad(q) = Sprite::project(view, p).unwrap().quad(p.warp_divisor, 94) else {
            panic!()
        };
        assert_eq!(
            q.map(|v| v.uv),
            [[192.5, 82.5], [383.5, 97.5], [128.5, 126.5], [319.5, 141.5]]
        );
        p.position.x = -150.;
        let Primitive::Quad(q) = Sprite::project(view, p).unwrap().quad(2, 94) else {
            panic!()
        };
        assert_eq!(q[0].uv[0], 0.5);
        assert_eq!(q[3].uv[0], q[1].uv[0]);
    }
}
