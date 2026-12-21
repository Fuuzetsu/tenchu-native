use std::sync::Arc;
use tenchu_assets::{ReadAt, Result, disc::Disc, tenchu2::frontend};
use tenchu_core::tenchu2::progress;

pub struct Failure {
    pub image: tenchu_assets::frontend::Image,
    pub music: Arc<tenchu_assets::audio::stream::Clip>,
    pub ticks: u8,
}

impl Failure {
    pub fn load(disc: &Disc<impl ReadAt>, hero: usize) -> Result<Box<Self>> {
        let cue = tenchu_assets::tenchu2::music::cues(disc)?
            .remove(&4)
            .ok_or("Missing game over music")?;
        Ok(Box::new(Self {
            image: frontend::failure(disc, hero)?,
            music: Arc::new(tenchu_assets::audio::stream::Clip::load(disc, &cue)?),
            ticks: 0,
        }))
    }
}

pub struct Results {
    pub resources: frontend::Results,
    pub buttons: tenchu_assets::frontend::Image,
    pub values: progress::Results,
    pub bank: Arc<tenchu_assets::audio::bank::Bank>,
    pub exit: Option<(super::campaign::Action, u8)>,
}

impl Results {
    pub fn load(disc: &Disc<impl ReadAt>, values: progress::Results) -> Result<Self> {
        Ok(Self {
            resources: frontend::Results::load(disc)?,
            buttons: tenchu_assets::tenchu2::selection::menu_buttons(disc)?,
            values,
            bank: Arc::new(tenchu_assets::tenchu2::audio::menu(disc)?),
            exit: None,
        })
    }
}
