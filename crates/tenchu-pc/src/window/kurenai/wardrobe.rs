//! Local player models share the live pose, never the campaign's equipment.
//! Extra attachment chains use the same hair physics on a private RNG copy.
use super::campaign::{Campaign, Disc};
use crate::settings::Settings;
use std::sync::Arc;
use tenchu_assets::{
    Result,
    kurenai::skin::{Geometry, Skin},
};
use tenchu_kurenai::{
    motion::Model,
    skin::{self, Attachments},
    world::{SkinActor, World},
};

#[derive(Default)]
pub(super) struct Wardrobe {
    generation: u64,
    pub heroes: [Option<Look>; 2],
}

pub(super) struct Look {
    pub skin: Arc<Skin>,
    pub model: Box<Model>,
    pub previous: Attachments,
    field: u32,
}

pub(super) const PLAYERS: [SkinActor; 2] = [SkinActor::Player, SkinActor::Partner];

fn selected<'a>(world: &'a World, index: usize, settings: &Settings) -> Option<(u16, &'a Model)> {
    let (player, data, equipped) = if index == 0 {
        (&world.player, &world.data, world.display.player_archive)
    } else {
        let p = world.partner.as_deref()?;
        (&p.player, &p.data, p.archive())
    };
    let id = settings.kurenai_bodies[data.definition.hero as usize]?;
    // Henge and scripted model changes take priority.
    (player.actor.model_resource == data.definition.model && id != equipped)
        .then_some((id, &player.model))
}

impl Wardrobe {
    pub fn skin(&self, owner: usize) -> Option<&Skin> {
        self.heroes
            .get(owner)?
            .as_ref()
            .map(|look| look.skin.as_ref())
    }

    pub fn update(&mut self, campaign: &Campaign, settings: &Settings) -> Result<()> {
        if self.generation != campaign.generation {
            self.heroes = Default::default();
            self.generation = campaign.generation;
        }
        if let Some(world) = campaign
            .world()
            .filter(|w| !settings.retro && w.mission.game.cutscene_status & 1 == 0)
        {
            self.fit(&campaign.assets, world, settings)?;
        } else {
            self.heroes = Default::default();
        }
        Ok(())
    }

    pub fn fit(&mut self, assets: &Disc, world: &World, settings: &Settings) -> Result<()> {
        for (index, entry) in self.heroes.iter_mut().enumerate() {
            let Some((id, model)) = selected(world, index, settings) else {
                *entry = None;
                continue;
            };
            if entry.as_ref().is_none_or(|look| look.skin.resource != id) {
                let skin = assets.skin(id)?.ok_or("Missing Kurenai player model")?;
                let mut pose = Box::new(model.clone());
                pose.attachments = Attachments::default();
                *entry = Some(Look {
                    skin: Arc::new(skin),
                    model: pose,
                    previous: Attachments::default(),
                    field: world.mission.total_count.wrapping_sub(1),
                });
            }
            let look = entry.as_mut().unwrap();
            look.update(world, model, index);
        }
        Ok(())
    }
}

impl Look {
    fn update(&mut self, world: &World, source: &Model, index: usize) {
        let Geometry::Character(character) = &self.skin.geometry else {
            return;
        };
        let Some(level) = character.level(0) else {
            return;
        };
        let field = world.mission.total_count;
        let moved = self.model.position != source.position;
        if self.field == field
            && !moved
            && self.model.render_flags == source.render_flags
            && self.model.parts & 0xfff == source.parts & 0xfff
            && self.model.frame == source.frame
        {
            return;
        }
        let reset = self.field.wrapping_add(1) != field
            || (source.position - self.model.position).abs().max_element() >= 200.;
        let chains = if reset {
            Attachments::default()
        } else {
            std::mem::take(&mut self.model.attachments)
        };
        self.previous = chains.clone();
        self.field = field;
        let model = &mut *self.model;
        model.clone_from(source);
        model.attachments = chains;
        // Keep the animation's face, hands and stowed weapon bits, but
        // use the target skin's own hair and armor detail switches.
        model.parts = (source.parts & !0x3000) | (level.rig.parts & 0x3000);
        // The source already advanced face and hand expressions this field.
        model.render_flags |= 0x10;
        if !world.mission.game.paused {
            model.flags |= 0x40000000;
        }
        let camera = world.projection_for(index);
        let wind = world.display.wind.at(source.position);
        let mut random = world.mission.random;
        skin::advance(
            &self.skin,
            model,
            camera.eye,
            camera.focal_length,
            wind,
            &mut random,
            &mut || field as u16,
        );
        model.render_flags = source.render_flags;
    }
}

#[test]
fn kurenai_body_settings_follow_the_hero() {
    use crate::settings::{
        menu::{Item, Page, rows_for},
        runtime::Runtime,
    };
    let mut s: Settings = serde_json::from_str("{}").unwrap();
    assert!(Runtime::Kurenai.pages().contains(&Page::PlayerModel));
    for i in 0..2 {
        let item = Item::KurenaiBody(i);
        assert!(Runtime::Tenchu2.unavailable(item).is_some());
        assert!(item.change_setting(&mut s, if i == 0 { -1 } else { 1 }));
    }
    let rows = rows_for(
        Runtime::Kurenai,
        Page::PlayerModel,
        &s,
        &Default::default(),
        false,
    );
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].value, "Ayame · Alternate 3");
    assert_eq!(rows[1].value, "Rin · Original");
    s.set_visual_preset(crate::settings::presets::MODERN_HIGH);
    let mut s: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    assert_eq!(s.kurenai_bodies, [Some(9), Some(0)]);
    s.retro = true;
    assert_eq!(s.rendering().kurenai_bodies, [None; 2]);
    s.retro = false;
    assert!(Item::KurenaiBody(1).reset_setting(&mut s));
    assert_eq!(s.kurenai_bodies, [Some(9), None]);
    s.kurenai_bodies = [Some(3), Some(77)];
    s.validate();
    assert_eq!(s.kurenai_bodies, [None; 2]);
}
