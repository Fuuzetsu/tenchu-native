//! Player and custom wave portraits use the disc mesh and an RFD idle pose.
use super::*;
use crate::window::portrait::skinned as draw;
use tenchu_assets::darkness::characters;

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
