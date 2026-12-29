use super::{Blend, Draw, Primitive, Texture, quad, vertices};
use crate::{
    math::sin_cos,
    motion::transform,
    particles::fireworks::{Firework, Kind, Spark},
};
use glam::{Vec3, Vec4};

fn rgba(c: Vec4) -> [u8; 4] {
    c.to_array().map(|n| n as i32 as u8)
}

impl Draw<'_> {
    pub(super) fn firework(&mut self, f: &Firework, paused: bool) {
        if paused && matches!(&f.kind,Kind::Burst{sparks,..} if sparks.iter().all(|p|p.age>=1.)) {
            return;
        }
        let visible = self.project(f.origin);
        if let Some(center) = visible {
            self.flare(
                center,
                f.angle,
                f.size,
                f.alpha,
                matches!(f.kind, Kind::Burst { .. }),
                false,
            );
        }
        match &f.kind {
            Kind::Launch { trail, smoke, .. } => {
                if visible.is_some() {
                    let head = Vec4::new(128., 128., 128., f.alpha);
                    self.streak([f.origin, *trail], [20., 1.], [head, head.with_w(0.)]);
                }
                for s in smoke.iter().filter(|s| s.active) {
                    if let Some(center) = self.project(s.position) {
                        self.flare(center, s.angle, s.size, s.alpha, false, true);
                    }
                }
            }
            Kind::Burst { sparks, colors } => {
                for p in sparks {
                    let age = if paused { p.age } else { p.last_age };
                    if age >= 1. || p.frame == 0 {
                        continue;
                    }
                    let frame = p.frame - i16::from(!paused);
                    let start = p.position(frame);
                    let end = p.position((frame - 10).max(0));
                    let head = Spark::color(*colors, age, false);
                    let tail = Spark::color(*colors, age - 10. * p.step, true).with_w(0.);
                    self.streak([start, end], [10., 8.], [head, tail]);
                }
            }
        }
    }

    fn flare(&mut self, p: Vec4, angle: f32, size: f32, alpha: f32, burst: bool, smoke: bool) {
        let factor = if burst || smoke { 2. } else { 3. };
        let r = factor * (p.w * (size * self.view.focal_length));
        let (s, c) = sin_cos(angle);
        let component = |n: f32| {
            let dx = (n * 16.) as i32;
            let dy = if burst {
                dx >> 1
            } else {
                (n * self.view.scale_y * 16.) as i32
            };
            [dx as f32 / 16., dy as f32 / 16.]
        };
        let [sx, sy] = component(r * s);
        let [cx, cy] = component(r * c);
        let a = Vec4::new(sx, cy, 0., 0.);
        let b = Vec4::new(-cx, sy, 0., 0.);
        let center = p.with_w(1.).with_z(p.z + (0.5 * size * 16.) as i32 as f32);
        let points = [center + a, center + b, center - b, center - a];
        if smoke {
            let color = [112, 112, 112, (alpha as u8) >> 1];
            (self.emit)(
                Texture::Page(5),
                Blend::Alpha,
                quad(points, [0., 224.], [31.5; 2], color),
            );
        } else {
            let color = [128, 128, 128, alpha as u8];
            (self.emit)(
                Texture::Page(4),
                Blend::Add,
                quad(points, [128., 128.5], [63.5, 63.], color),
            );
        }
    }

    fn streak(&mut self, ends: [Vec3; 2], width: [f32; 2], colors: [Vec4; 2]) {
        let [Some(a), Some(b)] = ends.map(|p| self.project(p)) else {
            return;
        };
        let [d, e] = std::array::from_fn(|i| {
            let w = transform(self.view.matrix, ends[i].extend(1.)).w;
            let size = (0.5 * (width[i] * self.view.focal_length / w) * 16.) as i32;
            [
                Vec4::X * (size as f32 / 16.),
                Vec4::Y * ((size >> 1) as f32 / 16.),
            ]
        });
        let [head, tail] = colors.map(rgba);
        let page = Texture::Page(5);
        for i in 0..2 {
            let points = [a - d[i], a + d[i], b - e[i], b + e[i]];
            let mut q = vertices(points, [0., 144.], [32., 16.], head);
            q[2].color = tail;
            q[3].color = tail;
            (self.emit)(page, Blend::Add, Primitive::Quad(q));
        }
        let a = a.with_w(1.);
        let cap = quad(
            [a - d[0], a - d[1], a + d[1], a + d[0]],
            [0., 128.],
            [32.; 2],
            head,
        );
        (self.emit)(page, Blend::Add, cap);
    }
}
