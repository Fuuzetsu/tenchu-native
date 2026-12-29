use super::{Assets, Resources, Story};
use crate::{
    character::Character,
    hud::Hud,
    mission::Mission,
    motion::Model,
    projection::Projection,
    scenery::{Flicker, FogState, SkyState},
    skin,
    wind::Wind,
};
use std::collections::{BTreeMap, btree_map::Entry};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        scenery::{Environment, Light},
        skin::Skin,
    },
};

pub(super) enum Ambient<'a> {
    Local,
    Actor(&'a Character),
    Scene([f32; 3]),
}

#[derive(serde::Serialize)]
pub struct Display {
    pub hud: Hud,
    #[serde(skip)]
    pub(crate) map_layout: Option<tenchu_assets::kurenai::minimap::Layout>,
    pub(crate) maps: [Option<Box<crate::minimap::Map>>; 2],
    pub wind: Wind,
    pub highlight: [u8; 4],
    #[serde(skip)]
    pub skins: BTreeMap<u16, Skin>,
    #[serde(skip)]
    pub player_archive: u16,
    pub sky: SkyState,
    #[serde(skip)]
    pub environment: Environment,
    pub fog: FogState,
    pub lights: Vec<Light>,
    pub(super) flicker: Flicker,
}

#[derive(serde::Deserialize)]
pub(crate) struct DisplaySnapshot {
    hud: crate::hud::HudSnapshot,
    maps: [Option<Box<crate::minimap::Map>>; 2],
    wind: Wind,
    highlight: [u8; 4],
    sky: SkyState,
    fog: FogState,
    lights: Vec<Light>,
    flicker: Flicker,
}

impl Display {
    pub(crate) fn restore(&mut self, state: DisplaySnapshot) {
        self.hud.restore(state.hud);
        self.maps = state.maps;
        self.wind = state.wind;
        self.highlight = state.highlight;
        self.sky = state.sky;
        self.fog = state.fog;
        self.lights = state.lights;
        self.flicker = state.flicker;
    }
}

impl Display {
    pub(crate) fn costume(model: u16, costume: u8) -> u16 {
        match (model, costume) {
            (0, 0..=2) | (5, 0..=4) => model + u16::from(costume),
            _ => model,
        }
    }

    pub(super) fn load(
        assets: &Assets<impl ReadAt>,
        stage: &crate::Stage,
        data: &Resources,
        story: Option<&Story>,
        animals: &crate::animal::Animals,
        costume: u8,
        life: f32,
    ) -> Result<Self> {
        let environment = assets.environment(stage)?;
        let player_archive = Self::costume(data.definition.model, costume);
        let mut skins = BTreeMap::new();
        for slot in data
            .rigs
            .keys()
            .copied()
            .chain([player_archive])
            .chain(animals.slots())
            .chain((stage.episode == 16).then_some(crate::objects::Spy::RESOURCE))
            .chain(
                story
                    .into_iter()
                    .flat_map(|s| s.cast.members.iter().map(|a| a.archive)),
            )
        {
            if let Entry::Vacant(entry) = skins.entry(slot)
                && let Some(skin) = assets.skin(slot)?
            {
                entry.insert(skin);
            }
        }
        Ok(Self {
            hud: Hud::load(assets, life)?,
            map_layout: assets.minimap(stage.episode)?,
            maps: Default::default(),
            wind: Wind::new(stage.episode),
            highlight: [96; 4],
            skins,
            player_archive,
            sky: SkyState::default(),
            fog: FogState::new(&environment),
            environment,
            lights: Vec::new(),
            flicker: Flicker::default(),
        })
    }

    pub fn archive(&self, resource: u16) -> u16 {
        if resource == 0 && self.player_archive < 5 || resource == 5 && self.player_archive >= 5 {
            self.player_archive
        } else {
            resource
        }
    }

    pub(super) fn advance(
        &self,
        archive: u16,
        model: &mut Model,
        projection: Projection,
        ambient: Ambient<'_>,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let Some(skin) = self.skins.get(&archive) else {
            return;
        };
        // The hide request is consumed by submission, even when presentation
        // does not sample this tick. Keep it visible to repeated draw queries.
        model.skipped_request = model.render_flags & 0x1000 != 0;
        model.render_flags &= !0x1000;
        model.camera_distance_squared = projection.eye.distance_squared(model.position);
        let scene = mission.game.cutscene_status & 1 != 0;
        if skin::visible(skin, model, projection.eye, scene) {
            let target = match ambient {
                Ambient::Scene(rgb) => rgb,
                Ambient::Local => self.environment.lighting(model.translation.into()).ambient,
                Ambient::Actor(c) => {
                    let shade = mission.particles.burning_shade(c.id);
                    self.environment
                        .lighting(c.stage_position.into())
                        .ambient
                        .map(|v| v * shade)
                }
            };
            for (v, color) in model.ambient_color.iter_mut().zip(target) {
                *v = if scene { color } else { *v * 0.8 + color * 0.2 };
            }
            skin::advance(
                skin,
                model,
                projection.eye,
                projection.focal_length,
                self.wind.at(model.position),
                &mut mission.random,
                timer,
            );
        }
    }
}
