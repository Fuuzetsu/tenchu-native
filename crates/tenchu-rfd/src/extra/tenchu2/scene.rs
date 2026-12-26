//! Owned source scene timing. Native actors, cameras and effects consume it;
//! the T2 gameplay world is never instantiated by an RFD scene.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    checkpoint::Capture,
    disc::Disc,
    tenchu2::{self, Edition, campaign::Sequence, effects::Rules, level::Level, story::Resources},
};
use tenchu_core::{math::Math, tenchu2::story::Playback};

#[derive(Serialize, Deserialize)]
pub struct Scene {
    pub sequence: usize,
    pub event: u16,
    pub resources: Resources,
    pub level: Level,
    pub math: Math,
    pub cast: super::super::source::Population,
    pub(crate) dialogue: Option<super::super::Dialogue>,
    #[serde(with = "serde_big_array::BigArray")]
    basis: [[i16; 4]; 33],
    rules: Rules,
}

impl Scene {
    pub fn load(disc: &Disc<impl ReadAt>, sequence: usize, event: u16) -> Result<Self> {
        let resources = Resources::load(disc, event)?;
        let level = Level::japanese_scene(disc, resources.area, sequence, true)?;
        let cast = super::super::source::tenchu2_scene_population(
            &resources,
            &tenchu2::registry::Registry::load(disc)?,
        )?;
        let dialogue = Some(super::super::Dialogue::tenchu2(disc, &resources)?);
        Ok(Self {
            sequence,
            event,
            resources,
            level,
            cast,
            dialogue,
            math: Math {
                tables: tenchu2::math_tables(disc)?,
            },
            basis: tenchu2::motions::spline_basis(disc)?,
            rules: Rules::load(disc)?,
        })
    }

    pub fn prepare_map(&self) -> Result<super::super::Prepared> {
        use super::super::{scenery, source};
        let mut surfaces = source::tenchu2_surfaces(&self.level.collision, "");
        for surface in &mut surfaces {
            surface.visible = false;
        }
        surfaces.extend(source::architecture_walls(&self.level.map)?);
        let mut palette = scenery::Palette::default();
        surfaces.extend(scenery::tenchu2_architecture(
            &self.level.map,
            &self.level.vram,
            &mut palette,
        )?);
        let [x, y, z] = self.resources.script.camera.origin.map(|v| v as f32 / 10.);
        Ok(super::super::Prepared {
            name: format!("Tenchu 2 · scene {}", self.event),
            start: self
                .cast
                .actors
                .first()
                .map_or([x, y, z, 0.], |actor| actor.start),
            surfaces,
            texture_groups: Vec::new(),
            textures: palette.textures,
            actors: self.cast.actors.clone(),
            animals: self.cast.animals.clone(),
        })
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Director {
    pub scene: Arc<Scene>,
    pub state: Playback,
    pub next: Option<Sequence>,
    last_frame: Option<u32>,
    phase: u8,
}

impl Director {
    pub fn new(scene: Scene, next: Option<Sequence>, seed: u32) -> Self {
        let mut state = Playback::new(&scene.resources, seed);
        state.effects.particles.weather = tenchu_core::tenchu2::effects::weather::Weather::for_map(
            scene.level.id,
            scene.event,
            true,
        );
        Self {
            scene: scene.into(),
            state,
            next,
            last_frame: None,
            phase: 0,
        }
    }

    pub fn capture<C: Capture>(&self, out: &mut C) -> std::result::Result<(), C::Error> {
        out.shared_arc(&self.scene, true)?;
        out.value(&self.state)?;
        out.value(&self.next)?;
        out.value(&self.last_frame)?;
        out.value(&self.phase)
    }

    pub fn finished(&self) -> bool {
        self.state.ending.is_some_and(|ending| ending.complete)
    }

    /// Called once per active native frame, regardless of presentation passes.
    pub fn update(&mut self, frame: u32) -> Result<bool> {
        if self.last_frame == Some(frame) || self.finished() {
            return Ok(false);
        }
        self.last_frame = Some(frame);
        self.phase += match self.scene.resources.edition {
            Edition::Japan => 30,
            Edition::Europe => 25,
        };
        if self.phase < 60 {
            return Ok(false);
        }
        self.phase -= 60;
        self.state.step(
            &self.scene.resources,
            &self.scene.basis,
            &self.scene.math,
            &self.scene.rules,
            &self.scene.level,
            true,
        )?;
        if self.state.ending.is_none() && self.state.finished(&self.scene.resources.script) {
            self.state
                .begin_exit(self.next, false, self.scene.resources.results_fade);
        }
        Ok(true)
    }
}
