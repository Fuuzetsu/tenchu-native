//! VCTGS_S_LOOP and SCISSOR in the legacy VU program. The replacement
//! fan uses the texture from the source batch and its own GIF tag.
use super::{Material, ModelView, Vertex, transform};
use glam::{Mat4, Vec2, Vec3, Vec4};
use tenchu_assets::kurenai::skin::Batch;

#[derive(Clone, Copy)]
struct Point {
    screen: Vec4,
    world: Vec3,
    stq: Vec3,
    color: Vec4,
}

impl Point {
    fn edge(self, next: Self, t: f32) -> Self {
        Self {
            screen: self.screen + (next.screen - self.screen) * t,
            world: self.world + (next.world - self.world) * t,
            stq: self.stq + (next.stq - self.stq) * t,
            color: self.color + (next.color - self.color) * t,
        }
    }

    fn divide(&mut self) {
        let q = 1. / self.screen.w;
        self.screen *= q;
        self.stq *= q;
        // Preserve world positions for non-rendering packet consumers.
        self.world *= q;
    }

    fn vertex(&self) -> Vertex {
        let w = 1. / self.stq.z;
        Vertex {
            position: self.world * w,
            w: 1.,
            uv: (self.stq.truncate() * w).to_array(),
            color: (self.color.trunc() / 128.).to_array(),
            normal: Vec3::ZERO,
            screen: Some(self.screen.truncate().extend(self.stq.z).to_array()),
        }
    }
}

struct Polygon {
    points: Vec<Point>,
    output: Vec<Point>,
}

impl Polygon {
    fn cut(&mut self, axis: usize, center: f32, limit: f32, positive: bool) {
        let inverse = 1. / center;
        let outside = |p: &Point| {
            let value = p.screen[axis] * inverse - center * inverse;
            if positive { value > 1. } else { value < -1. }
        };
        self.output.clear();
        for i in 0..self.points.len() {
            let current = self.points[i];
            let next = self.points[(i + 1) % self.points.len()];
            let rejected = outside(&current);
            if !rejected {
                self.output.push(current);
            }
            if rejected != outside(&next) {
                let t = (limit - current.screen[axis]) / (next.screen[axis] - current.screen[axis]);
                self.output.push(current.edge(next, t));
            }
        }
        std::mem::swap(&mut self.points, &mut self.output);
    }

    fn clip(&mut self, depth: f32) {
        // Z uses homogeneous positions and the tighter slot-50 depth
        // range. After the divide, X and Y intersections lie one pixel
        // inside the limits of the CLIP comparison.
        self.cut(2, depth * 0.5, 0., false);
        self.cut(2, depth * 0.5, depth, true);
        for point in &mut self.points {
            point.divide();
        }
        self.cut(0, 2048., 4095., true);
        self.cut(0, 2048., 1., false);
        self.cut(1, 2048., 1., false);
        self.cut(1, 2048., 4095., true);
    }
}

impl ModelView {
    /// The VU kicks fans while constructing the regular packet. Return
    /// the suppressed ADC bits for the following triangle list or strip.
    pub(in crate::skin) fn fans(
        &self,
        batch: &Batch,
        world: &mut [Vertex],
        matrix: Mat4,
        mut material: Material,
        emit: &mut impl FnMut(Material, [Vertex; 3]),
    ) -> [bool; 72] {
        let mut suppressed = [false; 72];
        let mut clips = [Vec4::ZERO; 63];
        let mut masks = [0u8; 63];
        let mut outside = false;
        for (i, p) in batch.points.iter().enumerate() {
            let clip = transform(matrix, Vec3::from(p.position).extend(1.));
            clips[i] = clip;
            let xyzq = Self::divide(clip);
            world[i].screen = Some(xyzq.to_array());
            let screen = xyzq.truncate();
            let test = screen * self.inverse - self.scale * self.inverse;
            masks[i] =
                (test.cmpgt(Vec3::ONE).bitmask() | test.cmplt(-Vec3::ONE).bitmask() << 3) as u8;
            outside |= masks[i] != 0;
        }
        if !outside {
            return suppressed;
        }
        let colors = batch.colors.as_ref().unwrap();
        let point = |i: usize| Point {
            screen: clips[i],
            world: world[i].position,
            stq: Vec2::from(batch.corners[i].uv).extend(1.),
            color: Vec3::from(colors[i]).extend(128.),
        };
        let step = if batch.primitive & 7 == 3 { 3 } else { 1 };
        material.primitive = 0x25d;
        material.blend = true;
        material.cull = false;
        for i in (2..batch.points.len()).step_by(step) {
            let [a, b, c] = [masks[i - 2], masks[i - 1], masks[i]];
            if (a | b | c) == 0 {
                continue;
            }
            suppressed[i] = true;
            if a & b & c != 0 {
                continue;
            }
            let mut polygon = Polygon {
                points: vec![point(i - 2), point(i - 1), point(i)],
                output: Vec::with_capacity(9),
            };
            polygon.clip(self.far_depth);
            for j in 2..polygon.points.len() {
                emit(material, [0, j - 1, j].map(|v| polygon.points[v].vertex()));
            }
        }
        suppressed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::View, projection::Projection};
    use tenchu_assets::kurenai::skin::{Corner, Geometry, Skin};

    fn object(points: &[[f32; 3]]) -> Skin {
        use tenchu_assets::kurenai::skin::Point;
        let batch = Batch {
            points: points
                .iter()
                .map(|&position| Point {
                    position,
                    normal: [0.; 3],
                    bones: [0; 2],
                    weights: [4096, 0],
                })
                .collect(),
            corners: (0..points.len())
                .map(|i| Corner {
                    index: i as u8,
                    uv: [if i % 3 == 1 { 1. } else { 0. }, 0.],
                    skip: false,
                })
                .collect(),
            colors: Some(
                (0..points.len())
                    .map(|i| if i % 3 == 1 { [130.9; 3] } else { [5.4; 3] })
                    .collect(),
            ),
            texture: 2,
            primitive: 0x21b,
            scissor: true,
        };
        Skin {
            resource: 0x800,
            textures: vec![],
            texture_slots: 3,
            geometry: Geometry::Object {
                flags: 1,
                index: 0,
                bounds: [[0.; 3]; 2],
                mesh: vec![batch],
            },
        }
    }

    fn view() -> ModelView {
        ModelView::new(
            &Projection::player(
                View {
                    target: Vec3::Z,
                    ..Default::default()
                },
                450.,
            ),
            230_000_000.,
        )
    }

    #[test]
    fn fan_precedes_intact_triangle_and_preserves_interpolated_q() {
        let skin = object(&[
            [0., 0., 100.],
            [2., 0., 100.],
            [0., 2., 100.],
            [0., 0., 100.],
            [500., 0., 100.],
            [0., 50., 200.],
            [500., 0., 100.],
            [550., 0., 100.],
            [500., 50., 100.],
        ]);
        let mut packets = vec![];
        view().draw_object(&skin, Mat4::IDENTITY, |m, t| packets.push((m, t)));
        assert_eq!(packets.len(), 3);
        let ((fan, tri), ordinary) = (&packets[0], &packets[2].0);
        assert!(fan.blend && !fan.cull);
        assert_eq!(fan.primitive, 0x25d);
        assert_eq!(fan.texture, Some(2));
        assert!(ordinary.cull && !ordinary.blend);
        let edge = tri[2];
        let x = 2048. + 450. * edge.position.x / edge.position.z;
        assert!((x - 4095.).abs() < 0.001);
        // At the cut, Q falls from 1/100 to 1/200. The color changes
        // linearly by 203/2250 from 130.9 to 5.4 before conversion.
        assert!((edge.uv[0] - 4094. / 4297.).abs() < 0.0001);
        assert_eq!(edge.color[0], 119. / 128.);
        let xyzq = view().packet(*fan, tri).unwrap()[2];
        assert_eq!(xyzq.x, 4095.);
        assert!((xyzq.w - (0.01 + (0.005 - 0.01) * (203. / 2250.))).abs() < 1e-8);
    }

    #[test]
    fn near_plane_cuts_homogeneous_positions_before_dividing_st() {
        let skin = object(&[[0., 0., 2.], [5., 0., 100.], [0., 5., 100.]]);
        let mut triangles = vec![];
        view().draw_object(&skin, Mat4::IDENTITY, |_, t| triangles.push(t));
        assert_eq!(triangles.len(), 2);
        let edge = triangles[0][0];
        assert!((6. ..9.).contains(&edge.position.z));
        assert!((edge.uv[0] - (edge.position.z - 2.) / 98.).abs() < 0.0001);
        assert!(triangles.iter().flatten().all(|v| v.position.z > 6.));
    }
}
