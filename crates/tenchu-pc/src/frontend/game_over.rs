use super::*;
use raster::Sprite;

fn first(assets: &GameAssets<DiscSource>, path: &str) -> Result<Image> {
    let archive = assets.asset(path)?;
    Image::parse(tenchu_assets::model::arc_entry(&archive, 0)?)
}

pub(super) fn backgrounds(assets: &GameAssets<DiscSource>) -> Result<[Image; 2]> {
    // Entry zero is identical in every localized Gov_* archive.
    Ok([
        first(assets, "DEMO/GOVER_R.ARC")?,
        first(assets, "DEMO/GOVER_A.ARC")?,
    ])
}

pub(super) fn title(assets: &GameAssets<DiscSource>, language: Language) -> Result<Image> {
    first(
        assets,
        &format!("DEMO/GOV_{}.ARC", language_suffix(language)),
    )
}

impl Frontend {
    pub fn enter_game_over(&mut self) {
        self.set_page(Page::GameOver);
    }

    pub(super) fn paint_game_over(&mut self, campaign: &Campaign) {
        let hero = usize::from(campaign.options.character != 0);
        self.canvas
            .sprite(Sprite::new(&self.game_over_backgrounds[hero], 0.0, 0.0));
        self.canvas.label(
            Sprite::new(&self.game_over_title, 0.0, -40.0),
            match self.language {
                Language::English => "GAME OVER",
                Language::French => "PARTIE TERMINÉE",
                Language::Italian => "FINE PARTITA",
                Language::Japanese => "任務失敗",
            },
            egui::Color32::from_rgb(230, 220, 208),
        );
    }
}
