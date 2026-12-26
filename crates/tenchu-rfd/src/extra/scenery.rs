//! Place native RFD scenery independently of the source collision blueprint.
use super::Surface;
use glam::{Mat4, Vec3};
use tenchu_assets::{Result, darkness::props::Mesh};
mod architecture;
mod materials;
pub use architecture::architecture;

#[derive(Default)]
pub struct Palette {
    pub textures: Vec<super::Texture>,
}

impl Palette {
    pub fn bind(&mut self, surfaces: &mut [Surface], group: &str) {
        for surface in surfaces.iter_mut().filter(|s| !s.texture.is_empty()) {
            let path = format!("{group}/{}.dds", surface.texture);
            let index = if let Some(index) = self.textures.iter().position(|t| t.path == path) {
                index
            } else {
                let index = self.textures.len();
                self.textures.push(super::Texture {
                    key: format!("extra{index}"),
                    path,
                });
                index
            };
            surface.texture.clone_from(&self.textures[index].key);
        }
    }
}

pub fn prop(mesh: &Mesh, transform: Mat4) -> Result<Vec<Surface>> {
    if !transform.is_finite() || transform.determinant() <= 0. {
        return Err("Invalid RFD scenery transform".into());
    }
    let mut out = Vec::new();
    let mut texture = "";
    for material in &mesh.materials {
        let name = &mesh.materials[material.texture].name;
        if !name.is_empty() {
            texture = name;
        }
        for triangle in mesh.indices[material.indices.clone()].chunks_exact(3) {
            let vertices =
                [triangle[0], triangle[1], triangle[2]].map(|i| mesh.vertices[usize::from(i)]);
            let positions = vertices.map(|v| {
                let [x, y, z] = v.position;
                transform.transform_point3(Vec3::new(x, -y, z))
            });
            let [a, b, c] = positions;
            if (b - a).cross(c - a).length_squared() < 0.000001 {
                continue;
            }
            out.push(Surface {
                points: positions.map(|p| p.to_array()),
                uv: vertices.map(|v| v.uv),
                colors: vertices.map(|v| v.color),
                flags: 0,
                texture: texture.to_owned(),
                visible: true,
            });
        }
    }
    Ok(out)
}
