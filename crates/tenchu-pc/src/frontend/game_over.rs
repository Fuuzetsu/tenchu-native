use super::*;
use raster::{Blend, Sprite};

pub(super) struct GameOver {
    pub(super) graves: [[Image; 4]; 2],
    title: Image,
}

impl GameOver {
    pub(super) fn load(assets: &GameAssets<DiscSource>, language: Language) -> Result<Self> {
        let suffix = language_suffix(language);
        let grave = |hero: char| -> Result<[Image; 4]> {
            let path = format!("DEMO/GOV_{suffix}_{hero}.ARC");
            Image::archive(&assets.asset(&path)?)?
                .try_into()
                .map_err(|_| format!("{path}: expected a grave and three poem lines"))
        };
        let titles = assets.asset(&format!("DEMO/GOV_{suffix}.ARC"))?;
        Ok(Self {
            graves: [grave('r')?, grave('a')?],
            title: Image::parse(tenchu_assets::model::arc_entry(&titles, 0)?)?,
        })
    }

    pub(super) fn images(&self) -> impl Iterator<Item = &Image> {
        self.graves.iter().flatten().chain([&self.title])
    }
}

impl Frontend {
    pub fn enter_game_over(&mut self) {
        self.set_page(Page::GameOver);
    }

    pub(super) fn paint_game_over(&mut self, campaign: &Campaign) {
        let hero = usize::from(campaign.options.character != 0);
        let grave = &self.game_over.graves[hero];
        self.canvas.sprite(Sprite::new(&grave[0], 0.0, 0.0));
        self.canvas.label(
            Sprite::new(&self.game_over.title, 0.0, -40.0).blend(Blend::Add),
            match self.language {
                Language::English => "GAME OVER",
                Language::French => "PARTIE TERMINÉE",
                Language::Italian => "FINE PARTITA",
                Language::Japanese => "任務失敗",
            },
            egui::Color32::from_rgb(230, 220, 208),
        );
        // Retail's fully revealed (skip) frame, with our existing retry controls.
        for (line, y) in grave[1..].iter().zip([0.0, 20.0, 40.0]) {
            self.canvas
                .sprite(Sprite::new(line, 0.0, y).blend(Blend::Add));
        }
    }
}
