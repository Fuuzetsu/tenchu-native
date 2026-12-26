use super::{Palette, materials::Materials, palette::Material};
use crate::extra::Surface;
use glam::Vec3;
use std::collections::BTreeSet;
use tenchu_assets::{Result, model::Part, texture::Vram};

/// Architectural surfaces and timber details in RFD's material palette.
/// Source geometry supplies the layout; collision is prepared independently.
pub fn gaisen_architecture(
    parts: &[Part],
    vram: &Vram,
    palette: &mut Palette,
) -> Result<Vec<Surface>> {
    architecture(parts, vram, palette, Materials::gaisen()?)
}

pub fn tenchu2_architecture(
    parts: &[Part],
    vram: &Vram,
    palette: &mut Palette,
) -> Result<Vec<Surface>> {
    architecture(parts, vram, palette, Materials::tenchu2()?)
}

fn architecture(
    parts: &[Part],
    vram: &Vram,
    palette: &mut Palette,
    mut materials: Materials,
) -> Result<Vec<Surface>> {
    let mut out = Vec::new();
    let mut beams = BTreeSet::new();
    for part in parts {
        if part.parent >= 0 {
            return Err("Parented architecture needs its world transform".into());
        }
        for geometry in &part.geometry {
            for face in geometry.faces.iter().take_while(|f| f.flags & 1 != 0) {
                let Some((material, region)) = materials.resolve(vram, face)? else {
                    continue;
                };
                let mut points = Vec::new();
                let mut uv = Vec::new();
                for corner in &face.corners {
                    let v = geometry
                        .vertices
                        .get(usize::from(corner.vertex))
                        .ok_or("Invalid architecture vertex")?;
                    points.push(Vec3::from_array(std::array::from_fn(|axis| {
                        f32::from(part.position[axis]) + f32::from(v[axis]) / 10.
                    })));
                    uv.push(material.uv(region.map_or([0.; 2], |r| {
                        std::array::from_fn(|axis| {
                            (f32::from(corner.uv[axis]) - f32::from(r.rect[axis]) + 0.5)
                                / f32::from(r.rect[axis + 2])
                        })
                    })));
                }
                let triangles: &[[usize; 3]] = match points.len() {
                    3 => &[[0, 1, 2]],
                    4 => &[[0, 1, 2], [1, 3, 2]],
                    _ => return Err("Invalid architecture polygon".into()),
                };
                for triangle in triangles {
                    let p = triangle.map(|i| points[i]);
                    if (p[1] - p[0]).cross(p[2] - p[0]).length_squared() < 0.000001 {
                        continue;
                    }
                    out.push(Surface {
                        points: p.map(|p| p.to_array()),
                        uv: triangle.map(|i| uv[i]),
                        colors: [0xffff_ffff; 3],
                        flags: 0,
                        texture: palette.texture(material.path(), material.cutout()),
                        visible: true,
                    });
                    if face.double_sided {
                        let mut back = out.last().unwrap().clone();
                        back.points.swap(0, 2);
                        back.uv.swap(0, 2);
                        out.push(back);
                    }
                }
                if points.len() == 4 && matches!(material, Material::Plaster | Material::Paper) {
                    let normal = (points[1] - points[0])
                        .cross(points[2] - points[0])
                        .normalize_or_zero();
                    if normal != Vec3::ZERO && normal.y.abs() < 0.05 {
                        for [a, b] in [[0, 1], [1, 3], [3, 2], [2, 0]] {
                            let mut key = [
                                points[a].to_array().map(f32::to_bits),
                                points[b].to_array().map(f32::to_bits),
                            ];
                            key.sort_unstable();
                            if beams.insert(key) && points[a].distance(points[b]) > 30. {
                                beam(&mut out, points[a], points[b], normal, palette);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(out)
}

fn beam(out: &mut Vec<Surface>, a: Vec3, b: Vec3, normal: Vec3, palette: &mut Palette) {
    let side = normal.cross((b - a).normalize()) * 3.;
    let depth = normal * 2.;
    let points = [
        a - side - depth,
        a + side - depth,
        b - side - depth,
        b + side - depth,
        a - side + depth,
        a + side + depth,
        b - side + depth,
        b + side + depth,
    ];
    for q in [
        [0, 2, 1, 3],
        [4, 5, 6, 7],
        [0, 4, 2, 6],
        [1, 3, 5, 7],
        [0, 1, 4, 5],
        [2, 6, 3, 7],
    ] {
        for t in [[0, 1, 2], [2, 1, 3]] {
            let p = t.map(|i| points[q[i]]);
            out.push(Surface {
                points: p.map(|p| p.to_array()),
                uv: t.map(|i| Material::Wood.uv([[0., 0.], [1., 0.], [0., 1.], [1., 1.]][i])),
                colors: [0xffff_ffff; 3],
                flags: 0,
                texture: palette.texture(Material::Wood.path(), false),
                visible: true,
            });
        }
    }
}
