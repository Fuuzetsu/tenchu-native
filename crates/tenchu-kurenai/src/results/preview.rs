use super::Results;
use crate::menu::{
    Preview,
    preview::{Actor, camera},
};
use tenchu_assets::{
    Result,
    kurenai::menu::{Art, Screen},
};

impl Results {
    pub fn preview(&self) -> Option<Preview<'_>> {
        if self.cast.is_empty() || !self.panel.visible() {
            return None;
        }
        Some(Preview {
            projection: camera(self.panel.camera?),
            light: None,
            layers: self
                .panel
                .effects
                .iter()
                .filter_map(|e| e.layer())
                .collect(),
            actors: self.cast.iter().map(Actor::preview).collect(),
            behind: if self.score.rank() == 4 { 5 } else { 0 },
        })
    }

    pub(super) fn tick_models(&mut self, art: &Art, timer: &mut impl FnMut() -> u16) -> Result<()> {
        let rank = self.score.rank();
        if !self.panel.visible() || !matches!(rank, 0 | 4) {
            self.cast.clear();
            return Ok(());
        }
        if !matches!(art.screen, Screen::Results { hero, rank:panel, .. } if panel==rank && self.hero == hero)
        {
            return Err("Missing Kurenai ranking scene".into());
        }
        if self.cast.is_empty() {
            self.cast = art.cast.iter().map(Actor::new).collect();
            if rank == 4 {
                // Kaiden step 14 returns after motion setup. Monzen falls through.
                return Ok(());
            }
        }
        let projection = camera(self.panel.camera.unwrap());
        let faded = self.fade.alpha >= 127.5;
        for (actor, data) in self.cast.iter_mut().zip(&art.cast) {
            actor.tick(
                data.clip.as_ref().unwrap(),
                projection,
                faded,
                glam::Vec3::ZERO,
                &mut self.random,
                timer,
            );
        }
        Ok(())
    }
}
