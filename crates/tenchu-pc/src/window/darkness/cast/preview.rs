//! Player and custom wave portraits use the disc mesh and an RFD idle pose.
use super::*;
use crate::frontend::raster::{Blend, Canvas, Vertex};
use glam::{Mat3, Mat4, Vec2, Vec3};
use tenchu_assets::darkness::characters::{self, Character};

impl Cast {
    pub(in crate::window::darkness) fn preview(
        &mut self,
        game: &Game,
        xbox: &Path,
        id: &str,
    ) -> Result<egui::ColorImage> {
        let imported = if id.contains(':') {
            let body = self
                .discs
                .as_ref()
                .and_then(|d| d.library.get(id))
                .ok_or("Missing model")?;
            Some((body.parts.as_slice(), body.vram.as_ref()))
        } else {
            None
        };
        let model = game.preview_body(id, imported)?;
        let index = characters::fighter(id).unwrap_or(0);
        self.load_heroes(xbox)?;
        let hero = self.heroes.get(index).ok_or("Missing RFD hero")?;
        let idle = hero
            .motions
            .iter()
            .find(|m| m.action == 0)
            .and_then(|m| m.frames.first())
            .ok_or("Missing RFD stance")?;
        draw(model, &hero.rig, idle)
    }

    pub(in crate::window::darkness) fn wave_portrait(
        game: &Game,
        kind: u8,
    ) -> Result<egui::ColorImage> {
        let (model, rig, idle) = game.wave_portrait(kind)?;
        draw(model, &rig, &idle)
    }
}

fn draw(model: Character, rig: &motions::Rig, idle: &motions::Frame) -> Result<egui::ColorImage> {
    let world = crate::darkness::movesets::world_transforms(rig, idle);
    let skin: [Mat4; 31] =
        std::array::from_fn(|i| world[i] * Mat4::from_cols_array(&model.mesh.inverse_bind[i]));
    let camera = Mat3::from_rotation_x(-0.08) * Mat3::from_rotation_y(-0.35);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    let mut triangles = Vec::with_capacity(model.mesh.triangles.len());
    for triangle in model.mesh.triangles {
        let mut depth = 0.;
        let vertices = triangle.vertices.map(|v| {
            let [a, b] = v.joints.map(|i| skin[i as usize]);
            let transform = a * v.weights[0] + b * v.weights[1];
            let point = camera * transform.transform_point3(Vec3::from(v.position));
            let normal = camera * transform.transform_vector3(Vec3::from(v.normal));
            min = min.min(point);
            max = max.max(point);
            depth += point.z;
            Vertex {
                position: point.truncate(),
                uv: Vec2::from(v.uv),
                color: Vec3::splat(125. + 48. * (-normal.z).max(0.)),
            }
        });
        triangles.push((depth, triangle.texture, vertices));
    }
    triangles.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut canvas = Canvas::with_size([160, 208]);
    canvas.clear();
    let size = Vec2::new(160., 208.);
    let scale = (size / (max - min).truncate()).min_element() * 0.94;
    let center = (min + max).truncate() * 0.5;
    for (_, texture, mut vertices) in triangles {
        for v in &mut vertices {
            v.position = (v.position - center) * scale + size * 0.5;
        }
        let image = &model.textures[texture];
        canvas.triangle(vertices, Blend::Opaque, |uv| {
            let [x, y] = std::array::from_fn(|i| {
                (uv[i].rem_euclid(1.) * image.size[i] as f32) as usize % image.size[i] as usize
            });
            let start = (y * image.size[0] as usize + x) * 4;
            let c = &image.rgba[start..start + 4];
            if c[3] < 128 {
                0
            } else {
                0x8000
                    | u16::from(c[0] >> 3)
                    | u16::from(c[1] >> 3) << 5
                    | u16::from(c[2] >> 3) << 10
            }
        });
    }
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        canvas.size,
        &canvas.pixels,
    ))
}
