//! Architectural collision blueprint only. Source meshes and textures are not
//! installed as visible scenery. Keep openings between authored wall panels.
use crate::extra::Surface;
use glam::Vec3;
use tenchu_assets::{Result, model::Part};

pub fn architecture_walls(parts: &[Part]) -> Result<Vec<Surface>> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for part in parts {
        if part.parent >= 0 {
            return Err("Parented map geometry needs an explicit world transform".into());
        }
        for geometry in &part.geometry {
            for face in geometry
                .faces
                .iter()
                .take_while(|f| f.flags & 1 != 0)
                .filter(|f| !f.translucent)
            {
                let order: &[[usize; 3]] = match face.corners.len() {
                    3 => &[[0, 1, 2]],
                    4 => &[[0, 1, 2], [1, 3, 2]],
                    _ => return Err("Unexpected architectural face".into()),
                };
                for triangle in order {
                    let mut points = [[0.; 3]; 3];
                    for (point, &corner) in points.iter_mut().zip(triangle) {
                        let vertex = geometry
                            .vertices
                            .get(usize::from(face.corners[corner].vertex))
                            .ok_or("Architectural vertex outside source mesh")?;
                        *point = std::array::from_fn(|axis| {
                            (i32::from(part.position[axis]) * 10 + i32::from(vertex[axis])) as f32
                                / 10.
                        });
                    }
                    let [a, b, c] = points.map(Vec3::from_array);
                    let normal = (b - a).cross(c - a).normalize_or_zero();
                    if normal == Vec3::ZERO || normal.y.abs() > 0.5 {
                        continue;
                    }
                    let mut key = points.map(|p| p.map(f32::to_bits));
                    key.sort_unstable();
                    if !seen.insert(key) {
                        continue;
                    }
                    // Thin authored panels can be approached from either side.
                    for winding in [[0, 1, 2], [2, 1, 0]] {
                        out.push(Surface {
                            points: winding.map(|i| points[i]),
                            uv: [[0.; 2]; 3],
                            colors: [0xffff_ffff; 3],
                            flags: 0x40000,
                            texture: String::new(),
                            visible: false,
                        });
                    }
                }
            }
        }
    }
    Ok(out)
}
