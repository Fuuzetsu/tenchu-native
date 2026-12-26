//! Disc-backed source inventory for the extra-mission port.
//! Catalog coverage is separate from playable RFD mission support.

mod actors;
pub(crate) mod captions;
pub mod catalog;
mod dialogue;
pub(crate) mod gaisen;
pub mod mission;
mod prepared;
pub mod scenery;
pub mod source;
pub mod tenchu2;
pub use actors::{Actor, Animal, Waypoint};
pub use dialogue::Dialogue;
pub use prepared::{Prepared, Surface, Texture};

pub(crate) const STAGE: u8 = 31;
pub(crate) const VOID_DEPTH: f32 = 4096.;
pub(crate) const FALL_DEPTH: f32 = 1024.;
pub(crate) const FACES_PER_MESH: usize = 120_000;

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Active {
    pub map: std::sync::Arc<Prepared>,
    pub meshes: u32,
    pub mission: Option<mission::Progress>,
    pub gaisen: Option<gaisen::Director>,
    pub tenchu2: Option<tenchu2::Director>,
    pub dialogue: dialogue::Playback,
    pub subtitles: crate::graphics::subtitles::Subtitles,
}

pub(crate) fn capture<C: tenchu_assets::checkpoint::Capture>(
    active: &Option<Active>,
    out: &mut C,
) -> Result<(), C::Error> {
    out.value(&active.is_some())?;
    if let Some(active) = active {
        out.shared_arc(&active.map, true)?;
        out.value(&active.meshes)?;
        out.value(&active.mission)?;
        out.value(&active.gaisen.is_some())?;
        if let Some(director) = &active.gaisen {
            director.capture(out)?;
        }
        out.value(&active.tenchu2.is_some())?;
        if let Some(director) = &active.tenchu2 {
            director.capture(out)?;
        }
        active.dialogue.capture(out)?;
        out.value(&active.subtitles)?;
    }
    Ok(())
}

impl<S: tenchu_assets::ReadAt> crate::Game<S> {
    /// Launch a prepared map with native RFD controls and combat.
    pub fn start_extra_stage(
        &mut self,
        map: Prepared,
        hero: crate::campaign::Hero,
        difficulty: u8,
    ) -> tenchu_assets::Result<()> {
        self.launch_extra_stage(map, hero, difficulty)?;
        self.host.extra_route = None;
        Ok(())
    }

    fn launch_extra_stage(
        &mut self,
        map: Prepared,
        hero: crate::campaign::Hero,
        difficulty: u8,
    ) -> tenchu_assets::Result<()> {
        map.validate()?;
        if difficulty > 2 {
            return Err("Invalid extra-stage difficulty".into());
        }
        self.launch_mission([hero as u8, STAGE, 0, difficulty])?;
        self.host.extra = Some(Active {
            meshes: map
                .surfaces
                .iter()
                .filter(|s| s.visible)
                .count()
                .div_ceil(FACES_PER_MESH) as u32,
            map: map.into(),
            mission: None,
            gaisen: None,
            tenchu2: None,
            dialogue: Default::default(),
            subtitles: Default::default(),
        });
        Ok(())
    }

    pub fn start_extra_tenchu2_mission(
        &mut self,
        map: Prepared,
        campaign: &tenchu_assets::tenchu2::campaign::Campaign,
        sequence: usize,
        hero: crate::campaign::Hero,
        difficulty: u8,
    ) -> tenchu_assets::Result<()> {
        let mission = mission::Mission::tenchu2(campaign, sequence, &map)?;
        if let Some(route) = &self.host.extra_route {
            route.validate_entry(sequence)?;
        }
        let actors = map.actors.len();
        self.launch_extra_stage(map, hero, difficulty)?;
        self.host.extra.as_mut().unwrap().mission = Some(mission::Progress::new(mission, actors));
        if let Some(route) = &mut self.host.extra_route {
            route.enter();
        }
        Ok(())
    }

    pub fn extra_mission_outcome(&self) -> Option<mission::Outcome> {
        self.host.extra.as_ref()?.mission.as_ref()?.outcome
    }

    pub fn start_extra_tenchu2_scene(
        &mut self,
        mut map: Prepared,
        mut scene: tenchu2::Scene,
        hero: crate::campaign::Hero,
        difficulty: u8,
    ) -> tenchu_assets::Result<()> {
        if let Some(route) = &self.host.extra_route {
            route.validate_entry(scene.sequence)?;
        }
        map.actors = scene.cast.actors.clone();
        map.animals = scene.cast.animals.clone();
        if let Some(actor) = map.actors.first() {
            map.start = actor.start;
        }
        let next = self
            .host
            .extra_route
            .as_ref()
            .and_then(tenchu2::Route::next);
        let dialogue = dialogue::Playback::new(scene.dialogue.take().unwrap_or_default());
        let seed = self
            .host
            .extra_route
            .as_ref()
            .map_or(0x1234, |route| route.scene_seed);
        let director = tenchu2::Director::new(scene, next, seed);
        self.launch_extra_stage(map, hero, difficulty)?;
        self.host.extra.as_mut().unwrap().tenchu2 = Some(director);
        self.host.extra.as_mut().unwrap().dialogue = dialogue;
        if let Some(route) = &mut self.host.extra_route {
            route.enter();
        }
        Ok(())
    }

    pub fn extra_tenchu2_scene(
        &self,
    ) -> Option<(&tenchu2::Scene, &tenchu_core::tenchu2::story::Playback)> {
        let director = self.host.extra.as_ref()?.tenchu2.as_ref()?;
        Some((&director.scene, &director.state))
    }

    pub fn extra_tenchu2_caption(&self) -> Option<&str> {
        let (scene, state) = self.extra_tenchu2_scene()?;
        match &scene.resources.script.commands[state.overlay.caption?].command {
            tenchu_assets::tenchu2::story::Command::Caption { text, .. } => Some(text),
            _ => None,
        }
    }

    pub fn start_extra_tenchu2_route(
        &mut self,
        route: tenchu2::Route,
    ) -> tenchu_assets::Result<()> {
        if self.state.mode != 1 || self.state.title_phase != 1 || self.host.extra.is_some() {
            return Err("Wait for the RFD title prompt before starting an extra mission".into());
        }
        self.host.extra_route = Some(route);
        Ok(())
    }

    pub fn extra_tenchu2_request(&self) -> Option<tenchu2::Destination> {
        if self.state.mode != 1 || self.state.title_phase != 1 {
            return None;
        }
        self.host.extra_route.as_ref()?.request()
    }

    /// Complete an introduction, movie or results screen supplied by the host.
    pub fn advance_extra_tenchu2_presentation(&mut self) -> tenchu_assets::Result<()> {
        use tenchu_assets::tenchu2::campaign::Kind;
        let Some(tenchu2::Destination::Sequence(_, row)) = self.extra_tenchu2_request() else {
            return Err("No T2 presentation is pending".into());
        };
        if !matches!(row.kind, Kind::Introduction | Kind::Movie | Kind::Results) {
            return Err("This T2 sequence must run in the native stage".into());
        }
        let route = self.host.extra_route.as_mut().unwrap();
        route.advance(false)?;
        route.cleanup();
        Ok(())
    }

    pub fn start_extra_gaisen_mission(
        &mut self,
        mut map: Prepared,
        source: tenchu_core::game::Game,
        hero: crate::campaign::Hero,
        difficulty: u8,
    ) -> tenchu_assets::Result<()> {
        let director = gaisen::Director::new(source, &mut map)?;
        self.start_extra_stage(map, hero, difficulty)?;
        self.host.extra.as_mut().unwrap().gaisen = Some(director);
        Ok(())
    }

    pub fn extra_gaisen_director(&self) -> Option<&tenchu_core::game::Game> {
        Some(&self.host.extra.as_ref()?.gaisen.as_ref()?.source)
    }

    pub fn set_extra_dialogue(&mut self, dialogue: Dialogue) -> tenchu_assets::Result<()> {
        let active = self
            .host
            .extra
            .as_mut()
            .ok_or("No extra mission is prepared")?;
        if active.gaisen.as_ref().is_none_or(|d| d.source.tick != 0) {
            return Err("Prepare T1 dialogue before the mission starts".into());
        }
        active.dialogue = dialogue::Playback::new(dialogue);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
