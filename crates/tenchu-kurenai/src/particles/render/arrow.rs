use super::{Blend, Draw, Primitive, Texture, quad};
use crate::{
    math::sin_cos,
    particles::{ArrowExplosion, Flare, Layer},
};
use glam::Vec4;

fn half(fixed: i32) -> f32 {
    (fixed >> 1) as f32 / 16.
}

impl Draw<'_> {
    pub(super) fn arrow(&mut self, task: &ArrowExplosion) {
        let page = Texture::Page(5);
        for (i, p) in task.particles.iter().enumerate() {
            if task.layer == Layer::Spark {
                if p.alpha != 0
                    && let Some(primitive) = self.spark(p)
                {
                    (self.emit)(page, Blend::Add, primitive);
                }
                continue;
            }
            if p.lifetime == 0 {
                continue;
            }
            let Some(projected) = self.project(p.position) else {
                continue;
            };
            let scale = p.size * projected.w * self.view.focal_length;
            let center = projected.with_w(1.);
            let (points, v, color) = if task.layer == Layer::Smoke {
                let extent = (scale * 16.) as i32;
                if extent > 8192 {
                    continue;
                }
                let x = Vec4::X * (extent as f32 / 16.);
                let y = Vec4::Y * half(extent);
                (
                    [center + x, center + y, center - y, center - x],
                    32.5,
                    [10, 10, 10, p.alpha],
                )
            } else {
                let (s, c) = sin_cos(p.angle);
                let cos = (scale * c * 16.) as i32;
                let sin = (scale * s * 16.) as i32;
                let a = Vec4::new(cos as f32 / 16., half(sin), 0., 0.);
                let b = Vec4::new(sin as f32 / 16., -half(cos), 0., 0.);
                let (v, color) = if task.layer == Layer::Fire {
                    (96.5, [96, 80, 80, p.alpha])
                } else {
                    (64.5, [104, 104, 104, p.alpha])
                };
                ([center - a, center + b, center - b, center + a], v, color)
            };
            let blend = if task.layer == Layer::Fire && i >= 10 {
                Blend::Add
            } else {
                Blend::Alpha
            };
            let uv = [f32::from(p.picture) * 32. + 0.5, v];
            (self.emit)(page, blend, quad(points, uv, [31.; 2], color));
        }
    }

    fn spark(&self, p: &Flare) -> Option<Primitive> {
        let d = (p.position - p.previous) * 8.;
        let a = self.project(p.position + d)?;
        let b = self.project(p.previous - d)?;
        let width = |q| Vec4::Y * half((8. * q * self.view.focal_length * 16.) as i32);
        let start = a.with_w(1.);
        let end = b.with_z(a.z).with_w(1.);
        let points = [start, end - width(a.w), start - width(b.w), end];
        let mut vertices = super::vertices(points, [0.5, 96.5], [31.; 2], [128, 112, 112, p.alpha]);
        for i in [1, 3] {
            vertices[i].color = [128, 96, 96, p.alpha >> 1];
        }
        Some(Primitive::Quad(vertices))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::View, projection::Projection};
    use glam::Vec3;

    #[test]
    fn fire_strip_changes_blend_after_ten_even_if_the_first_nine_are_hidden() {
        let view = Projection::player(
            View {
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let mut task = ArrowExplosion {
            layer: Layer::Fire,
            origin: Vec3::Z * 450.,
            remaining: 20,
            particles: vec![Flare::default(); 20],
        };
        for p in &mut task.particles[9..=10] {
            p.position = task.origin;
            p.size = 9.;
            p.alpha = 42;
            p.lifetime = 1;
            p.picture = 3;
        }
        let mut requests = Vec::new();
        Draw {
            view,
            emit: &mut |tex, blend, item| requests.push((tex, blend, item)),
        }
        .arrow(&task);
        assert_eq!(requests.len(), 2);
        let (Texture::Page(5), Blend::Alpha, Primitive::Quad(q)) = requests[0] else {
            panic!()
        };
        assert_eq!(requests[1].1, Blend::Add);
        assert_eq!(q[0].uv, [96.5, 96.5]);
        assert_eq!(q[3].uv, [127.5, 127.5]);
        assert_eq!(q[0].color, [96, 80, 80, 42]);
        assert_eq!((q[0].position.x, q[1].position.y), (2039., 2043.5));
    }
}
