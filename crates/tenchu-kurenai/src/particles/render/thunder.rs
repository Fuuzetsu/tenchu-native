//! tnDispPoly3DThunder uses a private seed derived from the strike X.
use super::{Blend, Draw, Primitive, Texture, fixed, quad, spline::width, vertices};
use crate::{particles::Particle, random::khaos};
use glam::{Vec3, Vec4};

impl Draw<'_> {
    pub(super) fn thunder(
        &mut self,
        texture: Texture,
        blend: Blend,
        p: &Particle,
        extent: [f32; 2],
    ) {
        let alpha = f32::from(p.color[3]);
        if alpha == 0. {
            return;
        }
        let mut state = p.position.x as i32 as u32;
        let mut points = [p.position; 16];
        for i in 1..16 {
            points[i] = points[i - 1];
            points[i].x += (khaos(&mut state) - 0.5) * 5000. * 0.03;
            points[i].y += (khaos(&mut state) + 0.2) * 5000. * 0.04;
            points[i].z += (khaos(&mut state) - 0.5) * 5000. * 0.03;
        }
        let strip = width(points.into_iter(), self.normal(), p.size.x);
        for (i, pair) in strip.windows(2).enumerate() {
            let Some(corners) = self.corners([pair[0][0], pair[0][1], pair[1][0], pair[1][1]])
            else {
                continue;
            };
            let mut bolt = vertices(corners, p.uv.map(f32::from), extent, p.color);
            for (n, v) in bolt.iter_mut().enumerate() {
                v.color[3] = (alpha - alpha / 16. * (i + n / 2) as f32) as u8;
            }
            (self.emit)(texture, blend, Primitive::Quad(bolt));
        }
        let glow = [Vec3::X, Vec3::Z, Vec3::NEG_Z, Vec3::NEG_X].map(|d| p.position + d * 700.);
        if let Some(q) = self.corners(glow) {
            let corners = q.map(|v| Vec4::new(v.x, v.y, 48., 1.));
            (self.emit)(
                texture,
                blend,
                quad(corners, [224.5, 64.5], [31., 31.], [64, 64, 48, 48]),
            );
        }
        let horizon = p.position.with_y(self.view.eye.y);
        if let Some((projection, _)) = self.view.project_visible(horizon) {
            let y = fixed(projection.y).min(2160.);
            if y > 1936. {
                let corners = std::array::from_fn(|i| {
                    Vec4::new(
                        if i & 1 == 0 { 1792. } else { 2304. },
                        if i < 2 { 1936. } else { y },
                        32.,
                        1.,
                    )
                });
                let mut flash = vertices(corners, [76.5; 2], [7.; 2], [32, 32, 32, 64]);
                flash[2].color[3] = 0;
                flash[3].color[3] = 0;
                (self.emit)(texture, blend, Primitive::Quad(flash));
            }
        }
    }
}
