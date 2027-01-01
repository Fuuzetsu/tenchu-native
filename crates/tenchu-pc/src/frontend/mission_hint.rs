use super::*;
use crate::settings::MenuButtons;
use glam::{Vec2, Vec3};
use raster::{Blend, Sprite, Vertex};
use tenchu_assets::{frontend::mission::Screens, stage::MissionAssets};

pub(super) struct MissionHint {
    pub background: Image,
    order: usize,
    language: Language,
    prompts: [Image; 2],
}

// Assemble one strip so the original access meter's four vertex colors
// interpolate across the entire prompt, including the spaces between words.
fn prompt(mission: &MissionAssets, text: &[u8]) -> Image {
    let font = &mission.font;
    let width = text.iter().map(|&c| font.width(c) as usize).sum::<usize>();
    let mut pixels = vec![0; width * 16];
    let mut x = 0;
    for &code in text {
        let glyph = Image::from_vram(&mission.vram, font.glyph(code).0);
        for (row, dest) in glyph
            .pixels
            .chunks_exact(glyph.size[0])
            .zip(pixels.chunks_exact_mut(width))
        {
            for (&pixel, target) in row.iter().zip(&mut dest[x..]) {
                if pixel != 0 {
                    *target = pixel;
                }
            }
        }
        x += font.width(code) as usize;
    }
    Image::from_pixels([width, 16], pixels)
}

impl Frontend {
    pub fn enter_mission_hint(
        &mut self,
        campaign: &Campaign,
        assets: &GameAssets<DiscSource>,
    ) -> Result<()> {
        let stage = &campaign.stages[stage_id(campaign, campaign.options.mission)];
        let screens = Screens::load(&assets.executable, self.language)?;
        let mission = &campaign.game.mission;
        let background = Image::parse(&assets.asset(&screens.title_path(stage))?)?;
        let id = draw::identity(&draw::pixels(&background));
        self.mission_hint = Some(MissionHint {
            background,
            order: campaign.options.mission,
            language: self.language,
            prompts: [b"PRESS X TO CONTINUE", b"PRESS O TO CONTINUE"].map(|s| prompt(mission, s)),
        });
        self.set_page(Page::MissionHint);
        if self.available_artwork.has_texture(&id)
            && !self.artwork.contains_key(&id)
            && let Err(error) = self.reload_artwork()
        {
            eprintln!("Mission hint asset pack: {error}");
        }
        Ok(())
    }

    pub(super) fn paint_mission_hint(&mut self) {
        let hint = self.mission_hint.as_ref().unwrap();
        if let Some(panel) = self.regional.hints.get(&hint.order) {
            if hint.language == Language::Japanese {
                // GAME.EXE 800307e4 draws two 128-wide halves at (-128,-86) and (0,-86).
                self.canvas.sprite(Sprite::new(panel, 0.0, -17.5));
            } else {
                // Keep the complete painted heading and the localized Gaisen tips.
                // The empty band between them differs by mission and language.
                let top = match (hint.order, hint.language) {
                    (1, Language::English) => 88,
                    (7, _) => 100,
                    _ => 94,
                };
                self.canvas
                    .sprite(Sprite::new(panel, 0.0, -60.0).region([0, 0, 256, 80]));
                self.canvas
                    .sprite(Sprite::new(&hint.background, 0.0, 60.0).region([0, top, 320, 140]));
            }
        } else {
            self.canvas.sprite(Sprite::new(&hint.background, 0.0, 0.0));
        }
        self.canvas
            .sprite(Sprite::new(&self.mission_art.logo, 84.0, 82.0));

        let prompt = &hint.prompts[usize::from(self.menu_buttons == MenuButtons::CircleCross)];
        let [w, h] = prompt.size.map(|v| v as f32);
        let origin = Vec2::new(286.0 - w, 217.0);
        let uv = [
            Vec2::ZERO,
            Vec2::new(w, 0.0),
            Vec2::new(0.0, h),
            Vec2::new(w, h),
        ];
        // FILEIO.C cbAccess, clocked by frontend VBlanks.
        let a = f32::from((self.ticks as u8).wrapping_mul(8));
        let b = 255.0 - a;
        let colors = [[a, a, b], [a, b, a], [b, a, a], [a, a, a]];
        let vertices = [0, 1, 2, 1, 3, 2].map(|i| Vertex {
            position: origin + uv[i],
            uv: uv[i],
            color: Vec3::from_array(colors[i]),
        });
        self.canvas
            .image_triangles(prompt, &vertices, Blend::Opaque);
    }
}
