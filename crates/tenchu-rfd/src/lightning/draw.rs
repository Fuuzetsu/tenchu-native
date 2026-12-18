use super::*;
use crate::effects::screen::{ColorVertex, Tile};

const DEPTH: f32 = 0.999999;

fn tile([x, y]: [f32; 2], color: u32, uv: [f32; 2]) -> Tile {
    Tile {
        position: [x, y, DEPTH, 1.],
        color,
        uv: uv.map(|n| n / 256.),
    }
}

fn flash(view: &mut View) {
    let pitch = view.up();
    if pitch > -0.5 {
        let bottom = ((pitch + 0.5) * 480.).min(480.);
        let quad = [
            tile([0., 0.], 0x80ffffff, [76.5, 76.5]),
            tile([640., 0.], 0x80ffffff, [83.5, 76.5]),
            tile([0., bottom], 0xffffff, [76.5, 83.5]),
            tile([640., bottom], 0xffffff, [83.5, 83.5]),
        ];
        view.screen_texture(0., 4, quad);
    }
}

impl Storm {
    fn glow(&self, view: &mut View, castle: bool) {
        let offsets = [Vec3::X, Vec3::Z, Vec3::NEG_Z, Vec3::NEG_X];
        let mut vertices = [Vec3::ZERO; 4];
        for (i, p) in vertices.iter_mut().enumerate() {
            let v = self.points[i] + offsets[i] * 700.;
            *p = view.project(Vec3::new(v.x, -v.y, v.z));
            if p.x < -200. || p.x > 840. || p.y < -150. || p.y > 630. {
                return;
            }
        }
        let (u, v) = if castle { (48.5, 16.5) } else { (64.5, 64.5) };
        let quad = std::array::from_fn(|i| {
            let p = vertices[i];
            tile(
                [p.x, p.y],
                0x40ffffbb,
                [[u, u + 31.][i % 2], [v, v + 31.][i / 2]],
            )
        });
        // The sort key is the last homogeneous Z before division by W.
        view.screen_texture(vertices[3].z, 4, quad);
    }

    pub fn draw(&self, view: &mut View, castle: bool) {
        if self.intensity >= 4 {
            return;
        }
        if self.intensity < 2 {
            flash(view);
        }
        let vertices = self.points.map(|p| view.project(Vec3::new(p.x, -p.y, p.z)));
        for (i, pair) in vertices.windows(2).enumerate() {
            if pair
                .iter()
                .any(|p| p.x < -160. || p.x > 800. || p.y < -120. || p.y > 600.)
            {
                continue;
            }
            let line = std::array::from_fn(|j| {
                let p = pair[j];
                ColorVertex {
                    position: [p.x, p.y, DEPTH, 1.],
                    color: (((40 - (i + j)) as u32 * 5) << 24) | 0xaaaa60,
                }
            });
            view.lines(&[line]);
        }
        self.glow(view, castle);
    }
}
