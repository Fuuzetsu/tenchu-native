//! BackgroundFramePacket and the Slice path of the stage VU program.
use crate::{
    motion::{product, transform},
    projection::Projection,
};
use glam::{Mat4, Vec2, Vec3, Vec4};
use tenchu_assets::kurenai::scenery::Vertex;

/// A strip is rejected in the normal frustum. Only crossing the wide
/// frustum activates per-triangle slicing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripDraw {
    Reject,
    Full,
    Test,
}

pub struct BackgroundClip {
    normal: Mat4,
    wide: Mat4,
    polygon: Vec<Point>,
    output: Vec<Point>,
    fan: Vec<Vertex>,
}

#[derive(Clone, Copy)]
struct Point {
    clip: Vec4,
    world: Vec3,
    uv: Vec2,
    color: Vec4,
}

impl Point {
    fn edge(self, next: Self, t: f32) -> Self {
        Self {
            clip: self.clip + (next.clip - self.clip) * t,
            world: self.world + (next.world - self.world) * t,
            uv: self.uv + (next.uv - self.uv) * t,
            color: self.color + (next.color - self.color) * t,
        }
    }

    fn vertex(&self) -> Vertex {
        Vertex {
            position: self.world.into(),
            uv: self.uv.into(),
            color: (self.color.trunc() / 128.).into(),
        }
    }
}

fn flags(p: Vec4) -> u32 {
    let w = Vec3::splat(p.w.abs());
    p.truncate().cmpgt(w).bitmask() | p.truncate().cmplt(-w).bitmask() << 3
}

fn project(matrix: Mat4, v: [f32; 3]) -> Vec4 {
    transform(matrix, Vec3::from(v).extend(1.))
}

impl BackgroundClip {
    pub fn new(view: &Projection, horizontal: f32) -> Self {
        let lens = |near: f32, far: f32, width: f32, height: f32| {
            let xmax = near * (width * 0.5) / view.focal_length;
            let ymax = near * (height * 0.5) / view.focal_length;
            let clip = Mat4::from_cols(
                Vec4::X * (2. * near / (xmax - -xmax) * horizontal),
                Vec4::Y * (2. * near / (ymax - -ymax)),
                Vec4::new(0., 0., (far + near) / (far - near), 1.),
                Vec4::Z * (far * near * -2. / (far - near)),
            );
            product(clip, view.view)
        };
        Self {
            normal: lens(16., 13107200., 512., 452.),
            wide: lens(0.5, 6553600., 4000., 4000.),
            polygon: Vec::new(),
            output: Vec::new(),
            fan: Vec::new(),
        }
    }

    pub fn classify(&self, bounds: [[f32; 3]; 2]) -> StripDraw {
        let mut common = 63;
        let mut outer = 0;
        for i in 0..8 {
            let p = [bounds[i & 1][0], bounds[(i >> 1) & 1][1], bounds[i >> 2][2]];
            common &= flags(project(self.normal, p));
            outer |= flags(project(self.wide, p));
        }
        if common != 0 {
            StripDraw::Reject
        } else if outer == 0 {
            StripDraw::Full
        } else {
            StripDraw::Test
        }
    }

    fn cut(&mut self, axis: usize, sign: f32) {
        self.output.clear();
        for i in 0..self.polygon.len() {
            let a = self.polygon[i];
            let b = self.polygon[(i + 1) % self.polygon.len()];
            let da = a.clip[axis] - sign * a.clip.w;
            let db = b.clip[axis] - sign * b.clip.w;
            let inside = |d: f32| d * sign <= 0.;
            if inside(da) != inside(db) {
                self.output.push(a.edge(b, (da / (db - da)).abs()));
            }
            if inside(db) {
                self.output.push(b);
            }
        }
        std::mem::swap(&mut self.polygon, &mut self.output);
    }

    /// None keeps the ordinary triangle. Some replaces it with a fan,
    /// including the empty fan for complete rejection.
    pub fn slice(&mut self, triangle: [Vertex; 3]) -> Option<&[Vertex]> {
        if triangle
            .iter()
            .all(|v| flags(project(self.wide, v.position)) == 0)
        {
            return None;
        }
        let [a, b, c] = triangle.map(|v| flags(project(self.normal, v.position)));
        if a & b & c != 0 {
            return Some(&[]);
        }
        let [a, b, c] = triangle.map(|v| Vec3::from(v.position) * (1. / 3.));
        let center = a + b + c;
        self.polygon.clear();
        for v in triangle {
            let world = center + (Vec3::from(v.position) - center) * 1.001;
            self.polygon.push(Point {
                clip: transform(self.normal, world.extend(1.)),
                world,
                uv: v.uv.into(),
                color: Vec4::from(v.color) * 128.,
            });
        }
        // Keep the second endpoint of every inside edge. The six plane
        // rotations determine the fan anchor and its diagonal.
        for axis in [2, 1, 0] {
            self.cut(axis, -1.);
            self.cut(axis, 1.);
        }
        // Carry world positions along the homogeneous cuts, so the
        // ordinary stage projection also supplies each new vertex's Q.
        self.fan.clear();
        self.fan.extend(self.polygon.iter().map(Point::vertex));
        Some(&self.fan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::View;

    fn clip(horizontal: f32) -> BackgroundClip {
        let view = Projection::player(
            View {
                target: Vec3::Z,
                ..Default::default()
            },
            512.,
        );
        BackgroundClip::new(&view, horizontal)
    }

    fn point(x: f32, z: f32) -> Vertex {
        Vertex {
            position: [x, 0., z],
            color: [1.; 4],
            uv: [0.; 2],
        }
    }

    #[test]
    fn strip_rejection_and_fan_selection_use_different_lenses() {
        let mut original = clip(1.);
        assert_eq!(
            original.classify([[-1., -1., 2.], [1., 1., 15.]]),
            StripDraw::Reject
        );
        let edges = [[17., -1., 31.], [18., 1., 32.]];
        assert_eq!(original.classify(edges), StripDraw::Reject);
        assert_eq!(clip(0.75).classify(edges), StripDraw::Full);
        assert_eq!(
            original.classify([[-5., -5., 3.], [5., 5., 24.]]),
            StripDraw::Full
        );
        assert_eq!(
            original.classify([[-5., -5., -1.], [5., 5., 24.]]),
            StripDraw::Test
        );
        assert!(
            original
                .slice([point(-1., 3.), point(0., 4.), point(1., 3.)])
                .is_none()
        );
        assert!(
            original
                .slice([point(-1., 3.), point(0., -1.), point(1., 3.)])
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn crossing_fan_interpolates_expanded_positions_and_truncates_rgba() {
        let mut view = clip(1.);
        let a = Vertex {
            position: [0., -2., -8.],
            color: [0., 0., 0., 1.],
            ..point(0., -8.)
        };
        let b = Vertex {
            uv: [1., 0.],
            ..point(5., 32.)
        };
        let c = Vertex {
            uv: [0., 1.],
            ..point(-5., 32.)
        };
        let fan = view.slice([a, b, c]).unwrap();
        assert_eq!(fan.len(), 4);
        let mut hits = 0;
        for v in fan {
            if v.position[2] > 30. {
                assert!((v.position[0].abs() - 5.005).abs() < 0.0001);
                assert_eq!(v.color, [1.; 4]);
            } else {
                assert!((v.position[2] - 16.).abs() < 0.0001);
                assert!((v.uv[0] + v.uv[1] - 0.6000666).abs() < 0.00001);
                assert_eq!(v.color, [76. / 128., 76. / 128., 76. / 128., 1.]);
                hits += 1;
            }
        }
        assert_eq!(hits, 2);
    }
}
