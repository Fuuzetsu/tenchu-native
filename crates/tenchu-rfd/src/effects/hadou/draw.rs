use super::*;

impl Shell {
    pub(super) fn draw(&mut self, view: &mut View, outer: bool, center: Vector, eye: Vector) {
        self.center = crate::effects::sphere::slices(center, eye, self.radius);
        let color = (u32::from(self.alpha) << 24) | if outer { 0x6e80b2 } else { 0 };
        let material = if outer {
            Material::Add(6)
        } else {
            Material::Alpha(6)
        };
        for (point, r) in
            std::iter::once((center, self.radius)).chain(self.center.into_iter().zip(self.size))
        {
            let vertices = std::array::from_fn(|i| Vertex {
                x: [-r, r][i % 2],
                y: [-r, r][i / 2],
                u: [0.5, 31.5][i % 2] / 256.,
                v: [128.5, 159.5][i / 2] / 256.,
            });
            view.billboard(Vec3::from_slice(&point), vertices, color, material);
        }
    }
}

impl Arcs {
    pub(super) fn draw(&self, view: &mut View) {
        for i in 0..4 {
            if self.phase[i] != 0 {
                arc::segments(view, &self.point[i], &self.width[i], 0x6280b2);
            }
        }
        for i in 0..4 {
            if self.phase[i] != 0 && self.life[i] != 0 {
                arc::sparks(view, &self.point[i], 10., 0x04788a80);
            }
        }
    }
}
