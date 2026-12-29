//! VU1 packet decisions use the GS coordinate range before viewport clipping.
mod scissor;
use super::{Material, Vertex};
use crate::{motion::transform, projection::Projection};
use glam::{Mat4, Vec3, Vec4};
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
    matrix: Mat4,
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
        super::draw_object(skin, matrix, Some((self, projection)), emit);
    }

    /// FCAND combines the last three clip masks. A single failed vertex
    /// suppresses the triangle, independently of the model's box test.
    pub fn accepts(&self, material: Material, tri: &[Vertex; 3]) -> bool {
        material.scissor
            || tri.iter().all(|v| {
                let clip = transform(self.matrix, v.position.extend(1.));
                let screen = clip.truncate() * (1. / clip.w);
                let test = if material.cull {
                    screen * self.inverse - self.scale * self.inverse
                } else {
                    // Skin, shape and cloth all test the FTOI4 result after ITOF4.
                    let fixed = (screen * 16.).trunc() / 16.;
                    fixed * Vec3::new(0.0005, 0.0005, 5.988_024e-8) - Vec3::ONE
                };
                test.abs().cmple(Vec3::ONE).all()
            })
    }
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
        assert!(model.accepts(skin, &triangle(0., 3.8)));
        assert!(!model.accepts(rigid, &triangle(0., 3.8)));
        assert!(!model.accepts(skin, &triangle(0., 3.)));
        let deeper = ModelView::new(&view, 400_000_000.);
        assert!(!deeper.accepts(skin, &triangle(0., 5.)));
        assert!(deeper.accepts(rigid, &triangle(0., 5.)));

        let at = |x: f32| triangle((x - 2048.) * 100. / 450., 100.);
        assert!(model.accepts(skin, &at(4000.04)));
        assert!(!model.accepts(skin, &at(4000.08)));
        assert!(model.accepts(rigid, &at(4000.08)));
        assert!(!model.accepts(rigid, &at(4096.04)));
    }
}
