//! VU1 packet decisions use the GS coordinate range before viewport clipping.
mod scissor;
use super::{Material, Vertex};
use crate::{motion::transform, projection::Projection};
use glam::{Mat4, Vec3, Vec4, Vec4Swizzles};
use tenchu_assets::kurenai::scenery::ModelLighting;

impl Vertex {
    /// The VU clamps and packs RGBA before the GS interpolates the bytes.
    pub fn lit_color(&self, lighting: &ModelLighting) -> [f32; 4] {
        let mut rgb = Vec3::ZERO;
        for (direction, color) in lighting.directions.iter().zip(&lighting.colors) {
            rgb += Vec3::from(*color) * self.normal.dot(Vec3::from(*direction)).max(0.);
        }
        rgb += Vec3::from(lighting.ambient);
        let tint = Vec4::from(self.color) * 128.;
        (rgb * tint.truncate())
            .min(Vec3::splat(255.))
            .extend(tint.w)
            .to_array()
            .map(|lane| f32::from(lane as i32 as u8) / 128.)
    }
}

/// The skin program uses fixed bounds. Legacy programs take the scale
/// and reciprocal from the current camera's vu1ScissorCode packet.
pub struct ModelView {
    pub(super) matrix: Mat4,
    pub(super) eye: Vec3,
    pub(super) focal_length: f32,
    /// Scale a GS Z value from this camera to the common host depth range.
    pub depth_scale: f32,
    far_depth: f32,
    scale: Vec3,
    inverse: Vec3,
}

impl ModelView {
    pub fn new(view: &Projection, depth: f32) -> Self {
        let z_max = (depth * 0.5 - 2500.) * 0.5;
        let scale = Vec3::new(2048., 2048., z_max * 0.25);
        Self {
            matrix: view.model_matrix(depth),
            eye: view.eye,
            focal_length: view.focal_length,
            depth_scale: 230_000_000. / depth,
            far_depth: depth * 0.5 - 125.,
            scale,
            inverse: scale.recip(),
        }
    }

    /// Submit rigid geometry including replacement fans in the current view.
    pub fn draw_object(
        &self,
        skin: &tenchu_assets::kurenai::skin::Skin,
        matrix: Mat4,
        emit: impl FnMut(Material, [Vertex; 3]),
    ) {
        let projection = crate::motion::product(self.matrix, matrix);
        super::draw_object(skin, matrix, Some((self, &[projection])), emit);
    }

    /// XYZ before FTOI4, Q after DIV. Preserve Q from the weighted
    /// transform even when the source weights do not sum to 4096.
    pub(super) fn divide(clip: Vec4) -> Vec4 {
        let q = 1. / clip.w;
        (clip.truncate() * q).extend(q)
    }

    /// FCAND combines the last three clip masks. A single failed vertex
    /// suppresses the triangle, independently of the model's box test.
    /// The legacy program also tests the cross product *before* FTOI4.
    pub fn packet(&self, material: Material, tri: &[Vertex; 3]) -> Option<[Vec4; 3]> {
        let mut xyzq = tri.each_ref().map(|v| {
            v.screen.map(Vec4::from).unwrap_or_else(|| {
                // World-space KCLo and host refinement meshes have no
                // local model matrix left to compose with the camera.
                Self::divide(transform(self.matrix, v.position.extend(1.)) * v.w)
            })
        });
        if material.cull && cross(xyzq) < 0. {
            return None;
        }
        for p in &mut xyzq {
            let screen = p.truncate();
            let fixed = (screen * 16.).trunc() / 16.;
            if !material.scissor {
                let test = if material.cull {
                    screen * self.inverse - self.scale * self.inverse
                } else {
                    // Skin, shape and cloth all test the FTOI4 result after ITOF4.
                    fixed * Vec3::new(0.0005, 0.0005, 5.988_024e-8) - Vec3::ONE
                };
                if !test.abs().cmple(Vec3::ONE).all() {
                    return None;
                }
            }
            *p = fixed.extend(p.w);
        }
        Some(xyzq)
    }
}

/// VU OPMULA / OPMSUB use consecutive edges, with strip parity already
/// applied by the caller.
fn cross([a, b, c]: [Vec4; 3]) -> f32 {
    (b - a).xy().perp_dot((c - b).xy())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::View;

    #[test]
    fn lighting_saturates_each_vertex_after_tint_and_before_texturing() {
        let lighting = ModelLighting {
            directions: [[0., 0., 1.], [0., 0., -1.], [0.; 3]],
            colors: [[2., 2., 0.], [9.; 3], [0.; 3]],
            ambient: [0.5, 0.5, 0.007],
            strength: 1.,
        };
        let v = Vertex {
            normal: Vec3::Z,
            color: [1., 0.5, 1., 0.509],
            ..Default::default()
        };
        assert_eq!(v.lit_color(&lighting), [255. / 128., 1.25, 0., 65. / 128.]);
    }

    #[test]
    fn legacy_culling_tests_the_cross_before_subpixel_truncation() {
        let model = ModelView::new(&Projection::default(), 230_000_000.);
        let rigid = Material::new(0, 0, 0x25c, true, false);
        let mut tri = [[0., 0.061], [1., 0.063], [2., 0.067]].map(|[x, y]| Vertex {
            screen: Some([2048. + x, 2048. + y, 1024.12, 1. / 997.]),
            ..Default::default()
        });
        let packet = model.packet(rigid, &tri).unwrap();
        assert_eq!(packet.map(|p| p.y), [2048., 2048.0625, 2048.0625]);
        assert_eq!(packet[0].z, 1024.0625);
        assert_eq!(packet[0].w, 1. / 997.);
        tri.swap(0, 1);
        assert!(model.packet(rigid, &tri).is_none());
    }

    #[test]
    fn skin_and_rigid_reject_crossings_at_different_depths() {
        let view = Projection::player(
            View {
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let model = ModelView::new(&view, 230_000_000.);
        let skin = Material::new(0, 0, 0x25c, false, true);
        let rigid = Material::new(0, 0, 0x25c, true, true);
        let visible = |material, triangle: &[Vertex; 3]| model.packet(material, triangle).is_some();
        let triangle = |x, z| {
            [
                Vec3::new(x, 0., z),
                Vec3::new(1., 0., 100.),
                Vec3::new(0., 1., 100.),
            ]
            .map(|position| Vertex {
                position,
                w: 1.,
                ..Default::default()
            })
        };
        assert!(visible(skin, &triangle(0., 3.8)));
        assert!(!visible(rigid, &triangle(0., 3.8)));
        assert!(!visible(skin, &triangle(0., 3.)));
        let deeper = ModelView::new(&view, 400_000_000.);
        assert!(deeper.packet(skin, &triangle(0., 5.)).is_none());
        assert!(deeper.packet(rigid, &triangle(0., 5.)).is_some());

        let at = |x: f32| {
            let [a, b, c] = triangle((x - 2048.) * 100. / 450., 100.);
            [a, c, b]
        };
        assert!(visible(skin, &at(4000.04)));
        assert!(!visible(skin, &at(4000.08)));
        assert!(visible(rigid, &at(4000.08)));
        assert!(!visible(rigid, &at(4096.04)));
    }
}
