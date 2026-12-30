use crate::{render_mesh::Vertex, visuals::smooth};
use glam::Mat4;
use tenchu_assets::kurenai::skin::Skin;
use tenchu_kurenai::skin;

/// Build the optional curved hook once in local space. Let the original
/// item request supply placement, visibility and lighting in each view.
#[derive(Default)]
pub(super) struct Head(Vec<(skin::Material, [skin::Vertex; 3])>);

impl Head {
    pub fn new(source: &Skin) -> Self {
        let mut vertices = Vec::new();
        let mut materials = Vec::new();
        skin::draw_weapon(source, Mat4::IDENTITY, |mat, tri| {
            let id = materials.len() as u32;
            materials.push(mat);
            vertices.extend(tri.map(|v| Vertex {
                position: v.position.to_array(),
                normal: v.normal.to_array(),
                uv: v.uv,
                color: [v.color[0], v.color[1], v.color[2]],
                opacity: v.color[3],
                material: id,
                page: 0,
                palette: 0,
                flags: 0,
            }));
        });
        if materials.iter().any(|m| m.scissor) {
            return Self::default();
        }
        smooth::curve(&mut vertices, true, 4, 0.7, 0.18);
        Self(
            vertices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|tri| {
                    (
                        materials[tri[0].material as usize],
                        tri.map(|v| {
                            let [r, g, b] = v.color;
                            skin::Vertex {
                                position: v.position.into(),
                                normal: v.normal.into(),
                                uv: v.uv,
                                color: [r, g, b, v.opacity],
                                w: 1.,
                                screen: None,
                            }
                        }),
                    )
                })
                .collect(),
        )
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn draw(&self, matrix: Mat4, mut emit: impl FnMut(skin::Material, [skin::Vertex; 3])) {
        for &(mat, tri) in &self.0 {
            emit(
                mat,
                tri.map(|v| skin::Vertex {
                    position: matrix.transform_point3(v.position),
                    normal: matrix.transform_vector3(v.normal),
                    ..v
                }),
            );
        }
    }
}
