use super::{Assets, Resources, Story};
use crate::{
    hud::Hud,
    motion::Model,
    projection::Projection,
    random::Random,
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

pub struct Display {
    pub hud: Hud,
    pub wind: Wind,
    pub highlight: [u8; 4],
    pub skins: BTreeMap<u16, Skin>,
    pub player_archive: u16,
    pub sky: SkyState,
    pub environment: Environment,
    pub fog: FogState,
    pub lights: Vec<Light>,
    pub(super) flicker: Flicker,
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
        scene: bool,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        let Some(skin) = self.skins.get(&archive) else {
            return;
        };
        // The hide request is consumed by submission, even when presentation
        // does not sample this tick. Keep it visible to repeated draw queries.
        model.skipped_request = model.render_flags & 0x1000 != 0;
        model.render_flags &= !0x1000;
        if skin::visible(skin, model, projection.eye, scene) {
            skin::advance(
                skin,
                model,
                projection.eye,
                projection.focal_length,
                self.wind.at(model.position),
                random,
                timer,
            );
        }
    }
}
