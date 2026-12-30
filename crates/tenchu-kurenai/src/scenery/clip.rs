//! BackgroundFramePacket and the Slice path of the stage VU program.
use crate::{
    motion::{inverse, product, transform},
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

type Frustum = [[f32; 4]; 4];

#[derive(Default)]
pub struct BackgroundClip {
    normal: Frustum,
    wide: Frustum,
    screen: Mat4,
    clip_to_view: Option<Mat4>,
    polygon: Vec<Point>,
    output: Vec<Point>,
    fan: Vec<FanVertex>,
}

/// Sliced background faces leave VU1 as projected fans.
pub struct FanVertex {
    /// Absolute GS coordinates on the 12.4 grid, Z and reciprocal W.
    pub xyzq: [f32; 4],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Clone, Copy)]
struct Point {
    clip: Vec4,
    uv: Vec2,
    color: Vec4,
}

impl Point {
    fn edge(self, next: Self, t: f32) -> Self {
        Self {
            clip: self.clip + (next.clip - self.clip) * t,
            uv: self.uv + (next.uv - self.uv) * t,
            color: self.color + (next.color - self.color) * t,
        }
    }

    fn vertex(&self, clip_to_view: Mat4) -> FanVertex {
        FanVertex {
            xyzq: packed(transform(clip_to_view, self.clip)),
            uv: self.uv.into(),
            color: (self.color.trunc() / 128.).into(),
        }
    }
}

fn packed(screen: Vec4) -> [f32; 4] {
    let q = 1. / screen.w;
    let xyz = (screen.truncate() * q * 16.).trunc() / 16.;
    xyz.extend(q).into()
}

#[inline]
fn project(m: &Frustum, [x, y, z]: [f32; 3]) -> [f32; 4] {
    let at = |i: usize| m[0][i] * x + m[1][i] * y + m[2][i] * z + m[3][i];
    [at(0), at(1), at(2), at(3)]
}

#[inline]
fn flags(m: &Frustum, point: [f32; 3]) -> u32 {
    let [x, y, z, w] = project(m, point);
    let w = w.abs();
    (x > w) as u32
        | ((y > w) as u32) << 1
        | ((z > w) as u32) << 2
        | ((x < -w) as u32) << 3
        | ((y < -w) as u32) << 4
        | ((z < -w) as u32) << 5
}

impl BackgroundClip {
    /// Screen shake can move projected fans even if neither frustum changes.
    pub fn update(&mut self, view: &Projection, horizontal: f32) -> bool {
        self.update_at(view, horizontal, Vec3::ZERO)
    }

    /// The player selector translates its first backdrop to NowCamera->eye.
    /// Apply the translation after the camera product in each VU matrix.
    pub fn update_at(&mut self, view: &Projection, horizontal: f32, origin: Vec3) -> bool {
        let model = |mut m: Mat4| {
            if origin != Vec3::ZERO {
                m.w_axis = transform(m, origin.extend(1.));
            }
            m
        };
        let lens = |near: f32, far: f32, width: f32, height: f32| {
            let xmax = near * (width * 0.5) / view.focal_length;
            let ymax = near * (height * 0.5) / view.focal_length;
            let clip = Mat4::from_cols(
                Vec4::X * (2. * near / (xmax - -xmax) * horizontal),
                Vec4::Y * (2. * near / (ymax - -ymax)),
                Vec4::new(0., 0., (far + near) / (far - near), 1.),
                Vec4::Z * (far * near * -2. / (far - near)),
            );
            model(product(clip, view.view)).to_cols_array_2d()
        };
        let normal = lens(16., 13107200., 512., 452.);
        let wide = lens(0.5, 6553600., 4000., 4000.);
        let screen = model(view.matrix);
        if self.normal == normal && self.wide == wide && self.screen == screen {
            return false;
        }
        self.normal = normal;
        self.wide = wide;
        self.screen = screen;
        self.clip_to_view = None;
        true
    }

    /// Project one ordinary vertex with a translated model matrix.
    pub fn project(&self, position: [f32; 3]) -> [f32; 4] {
        packed(transform(self.screen, Vec3::from(position).extend(1.)))
    }

    pub fn classify(&self, bounds: [[f32; 3]; 2]) -> StripDraw {
        // The VU reduces eight masks using AND and OR. Once either
        // reduction is decisive its remaining corners cannot change it.
        const ORDER: [usize; 8] = [0, 7, 1, 6, 2, 5, 3, 4];
        let corner = |i: usize| [bounds[i & 1][0], bounds[i >> 1 & 1][1], bounds[i >> 2][2]];
        let mut common = 63;
        for i in ORDER {
            common &= flags(&self.normal, corner(i));
            if common == 0 {
                break;
            }
        }
        if common != 0 {
            return StripDraw::Reject;
        }
        for i in ORDER {
            if flags(&self.wide, corner(i)) != 0 {
                return StripDraw::Test;
            }
        }
        StripDraw::Full
    }

    pub fn triangle(&self, a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> StripDraw {
        if flags(&self.wide, a) == 0 && flags(&self.wide, b) == 0 && flags(&self.wide, c) == 0 {
            return StripDraw::Full;
        }
        if flags(&self.normal, a) & flags(&self.normal, b) & flags(&self.normal, c) != 0 {
            return StripDraw::Reject;
        }
        StripDraw::Test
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

    /// Build the replacement fan for a triangle classified as Test.
    pub fn slice(&mut self, triangle: [Vertex; 3]) -> &[FanVertex] {
        let [a, b, c] = triangle.map(|v| Vec3::from(v.position) * (1. / 3.));
        let center = a + b + c;
        self.polygon.clear();
        for v in triangle {
            let world = center + (Vec3::from(v.position) - center) * 1.001;
            self.polygon.push(Point {
                clip: project(&self.normal, world.into()).into(),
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
        if self.polygon.len() < 3 {
            return &[];
        }
        // Only a surviving fan uses the inverse in BackgroundFramePacket.
        // The order of this product affects the final FTOI4 rounding.
        let clip_to_view = *self.clip_to_view.get_or_insert_with(|| {
            product(self.screen, inverse(Mat4::from_cols_array_2d(&self.normal)))
        });
        self.fan.clear();
        self.fan
            .extend(self.polygon.iter().map(|p| p.vertex(clip_to_view)));
        &self.fan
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
        let mut clip = BackgroundClip::default();
        assert!(clip.update(&view, horizontal));
        assert!(!clip.update(&view, horizontal));
        clip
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
        let original = clip(1.);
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
        assert_eq!(
            original.triangle([-1., 0., 3.], [0., 0., 4.], [1., 0., 3.]),
            StripDraw::Full
        );
        assert_eq!(
            original.triangle([-1., 0., 3.], [0., 0., -1.], [1., 0., 3.]),
            StripDraw::Reject
        );
    }

    #[test]
    fn fan_uses_the_shifted_projection_when_frusta_are_unchanged() {
        let mut clip = clip(1.);
        let tri = [point(0., -8.), point(5., 32.), point(-5., 32.)];
        let x = |clip: &mut BackgroundClip| {
            clip.slice(tri).iter().map(|p| p.xyzq[0]).fold(0., f32::max)
        };
        let first = x(&mut clip);
        let shifted = Projection::camera(
            View {
                target: Vec3::Z,
                ..Default::default()
            },
            512.,
            Vec2::new(2065., 2048.),
            0.,
        );
        assert!(clip.update(&shifted, 1.));
        assert_eq!(x(&mut clip), first + 17.);
        assert!(!clip.update(&shifted, 1.));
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
        assert_eq!(
            view.triangle(a.position, b.position, c.position),
            StripDraw::Test
        );
        let fan = view.slice([a, b, c]);
        assert_eq!(fan.len(), 4);
        let mut hits = 0;
        for v in fan {
            let [x, _, _, q] = v.xyzq;
            if q < 0.04 {
                assert!((1. / q - 32.01333).abs() < 0.0001);
                assert_eq!(x, if v.uv[0] > 0.5 { 2128. } else { 1967.9375 });
                assert_eq!(v.color, [1.; 4]);
            } else {
                assert!((1. / q - 16.).abs() < 0.0001);
                assert!((v.uv[0] + v.uv[1] - 0.6000666).abs() < 0.00001);
                assert_eq!(v.color, [76. / 128., 76. / 128., 76. / 128., 1.]);
                hits += 1;
            }
        }
        assert_eq!(hits, 2);
    }
}
