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
    Unshaded,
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
    pub(super) skin_order: [u16; 82],
    #[serde(skip)]
    pub player_archive: u16,
    #[serde(skip)]
    resident: [u16; 2],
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
    pub(super) fn load(
        assets: &Assets<impl ReadAt>,
        stage: &crate::Stage,
        data: &Resources,
        story: Option<&Story>,
        animals: &crate::animal::Animals,
        life: f32,
    ) -> Result<Self> {
        let environment = assets.environment(stage)?;
        let player_archive = data.player_archive;
        let mut resident = [16, 19];
        if let Some(story) = story {
            for member in &story.cast.members {
                match member.resource {
                    16 => resident[0] = member.archive,
                    19 => resident[1] = member.archive,
                    _ => (),
                }
            }
        }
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
            skin_order: assets.skin_order()?,
            player_archive,
            resident,
            sky: SkyState::default(),
            fog: FogState::new(&environment),
            environment,
            lights: Vec::new(),
            flicker: Flicker::default(),
        })
    }

    pub fn archive(&self, resource: u16) -> u16 {
        match resource {
            0 if self.player_archive < 5 => self.player_archive,
            5 if self.player_archive >= 5 => self.player_archive,
            16 => self.resident[0],
            19 => self.resident[1],
            _ => resource,
        }
    }

    pub(super) fn advance(
        &self,
        skin: &Skin,
        model: &mut Model,
        projection: Projection,
        ambient: Ambient<'_>,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let scene = mission.game.cutscene_status & 1 != 0;
        let target = match ambient {
            Ambient::Scene(rgb) => rgb,
            Ambient::Unshaded => self.environment.material(false).ambient,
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
