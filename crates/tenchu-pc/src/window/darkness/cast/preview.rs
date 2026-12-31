//! Player and custom wave portraits use the disc mesh and an RFD idle pose.
use super::*;
use glam::{Mat4, Vec3};
use tenchu_assets::darkness::characters::{self, Character};

impl Cast {
    pub(in crate::window::darkness) fn preview(
        &mut self,
        game: &Game,
        xbox: &Path,
        id: &str,
    ) -> Result<egui::ColorImage> {
        let model = if id.contains(':') {
            let discs = self.roster.discs.as_ref().ok_or("Missing library")?;
            if let Some(model) = discs.character(id) {
                game.preview_imported_body(model)?
            } else {
                let body = discs.library.get(id).ok_or("Missing model")?;
                game.preview_body(id, Some((&body.parts, &body.vram)))?
            }
        } else {
            game.preview_body(id, None)?
        };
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
    crate::window::portrait::draw(
        &model.textures,
        model.mesh.triangles.iter().map(|triangle| {
            (
                triangle.texture,
                triangle.vertices.map(|v| {
                    let [a, b] = v.joints.map(|i| skin[i as usize]);
                    let transform = a * v.weights[0] + b * v.weights[1];
                    (
                        transform.transform_point3(Vec3::from(v.position)),
                        transform.transform_vector3(Vec3::from(v.normal)),
                        v.uv,
                    )
                }),
            )
        }),
    )
}
