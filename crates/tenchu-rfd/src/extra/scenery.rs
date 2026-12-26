//! Place native RFD scenery independently of the source collision blueprint.
use super::Surface;
use glam::{Mat4, Vec3};
use tenchu_assets::{Result, darkness::props::Mesh};
mod architecture;
mod materials;
pub use architecture::architecture;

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
