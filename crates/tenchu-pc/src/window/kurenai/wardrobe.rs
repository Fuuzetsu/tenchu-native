//! Local player models share the live pose, never the campaign's equipment.
//! Extra attachment chains use the same hair physics on a private RNG copy.
mod gallery;
use super::campaign::{Campaign, Disc};
use crate::settings::Settings;
use crate::{startup::Destination, window::roster::Roster};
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
    roster: Roster,
    stance: Option<Box<Model>>,
    missing: [Option<String>; 2],
    pub heroes: [Option<Look>; 2],
}

pub(super) struct Look {
    pub skin: Arc<Skin>,
    imported: String,
    artwork: bool,
    hero: usize,
    pub model: Box<Model>,
    pub previous: Attachments,
    field: u32,
}

pub(super) const PLAYERS: [SkinActor; 2] = [SkinActor::Player, SkinActor::Partner];

// Only live playable heroes can use local models. Scripted actors and
// Henge keep their own equipment even if the base weapon happens to match.
pub(super) fn hero(world: &World, owner: usize) -> Option<tenchu_assets::kurenai::player::Hero> {
    if world.mission.game.cutscene_status & 1 != 0 {
        return None;
    }
    let (player, data) = match owner {
        0 => (&world.player, &world.data),
        1 => {
            let p = world.partner.as_deref()?;
            (&p.player, &p.data)
        }
        _ => return None,
    };
    (player.actor.model_resource == data.definition.model).then_some(data.definition.hero)
}

fn selected<'a>(world: &'a World, index: usize, settings: &Settings) -> Option<(usize, &'a Model)> {
    let hero = hero(world, index)? as usize;
    let (model, equipped) = if index == 0 {
        (&world.player.model, world.display.player_archive)
    } else {
        let p = world.partner.as_deref()?;
        (&p.player.model, p.archive())
    };
    let changed = settings.kurenai_bodies[hero].map_or_else(
        || !settings.kurenai_imported_bodies[hero].is_empty(),
        |id| id != equipped,
    );
    changed.then_some((hero, model))
}

impl Wardrobe {
    pub fn skin(&self, owner: usize) -> Option<&Skin> {
        self.heroes
            .get(owner)?
            .as_ref()
            .map(|look| look.skin.as_ref())
    }

    pub(super) fn apply_styles(
        &mut self,
        campaign: &mut Campaign,
        settings: &Settings,
    ) -> Result<()> {
        let assets = campaign.assets.clone();
        let Some(world) = campaign.world_mut() else {
            return Ok(());
        };
        for owner in 0..=1 {
            let active = hero(world, owner);
            let data = if owner == 0 {
                &mut world.data
            } else if let Some(p) = world.partner.as_deref_mut() {
                &mut p.data
            } else {
                continue;
            };
            let id = active.map_or("", |h| settings.kurenai_styles[h as usize].as_str());
            if data.moveset() == id {
                continue;
            }
            if id.is_empty() {
                data.set_moveset(String::new(), Default::default());
                continue;
            }
            let roster = self
                .roster
                .load(Destination::Kurenai, true)
                .ok_or("Character library unavailable")?;
            let style = roster.style(id, assets.fighter(data.definition.hero)?);
            match style {
                Ok(clips) => data.set_moveset(id.into(), clips),
                Err(e) => {
                    data.set_moveset(id.into(), Default::default());
                    return Err(e);
                }
            }
        }
        Ok(())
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
            let Some((hero, model)) = selected(world, index, settings) else {
                *entry = None;
                continue;
            };
            let native = settings.kurenai_bodies[hero];
            let imported = &settings.kurenai_imported_bodies[hero];
            let artwork = settings.graphics.asset_pack && !settings.retro;
            if entry.as_ref().is_none_or(|look| {
                look.hero != hero
                    || native.map_or_else(
                        || look.imported != *imported || look.artwork != artwork,
                        |id| look.skin.resource != id,
                    )
            }) {
                let skin = if let Some(id) = native {
                    assets.skin(id)?.ok_or("Missing Kurenai player model")?
                } else {
                    if self.missing[hero].as_ref() == Some(imported) {
                        *entry = None;
                        continue;
                    }
                    let discs = self
                        .roster
                        .load(Destination::Kurenai, true)
                        .ok_or("Missing library")?;
                    match discs.outfit(assets, hero, imported, artwork) {
                        Ok(skin) => skin,
                        Err(error) => {
                            eprintln!("Player model {imported} unavailable: {error}");
                            self.missing[hero] = Some(imported.clone());
                            *entry = None;
                            continue;
                        }
                    }
                };
                let mut pose = Box::new(model.clone());
                pose.attachments = Attachments::default();
                *entry = Some(Look {
                    skin: Arc::new(skin),
                    imported: imported.clone(),
                    artwork,
                    hero,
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
    let value = |item| {
        rows.iter()
            .find(|row| row.item == item)
            .unwrap()
            .value
            .as_str()
    };
    assert_eq!(value(Item::KurenaiBody(0)), "Ayame · Alternate 3");
    assert_eq!(value(Item::KurenaiBody(1)), "Rin · Original");
    for hero in 0..2 {
        assert_eq!(value(Item::RfdMoveset(hero)), s.kurenai_styles[hero]);
        assert_eq!(value(Item::KurenaiWeapon(hero)), "Equipped weapon");
    }
    assert_eq!(value(Item::KurenaiVoice(0)), "Rin");
    assert_eq!(value(Item::KurenaiVoice(1)), "Ayame");
    assert!(Item::KurenaiVoice(0).change_setting(&mut s, 1));
    assert!(
        Runtime::Darkness
            .unavailable(Item::KurenaiWeapon(0))
            .is_some()
    );
    assert!(Item::KurenaiWeapon(0).change_setting(&mut s, -1));
    assert!(Item::KurenaiWeapon(1).change_setting(&mut s, 1));
    s.set_visual_preset(crate::settings::presets::MODERN_HIGH);
    let mut s: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    assert_eq!(s.kurenai_bodies, [Some(9), Some(0)]);
    assert_eq!(s.kurenai_weapons, [Some(21), Some(0)]);
    assert_eq!(
        s.kurenai_voices,
        [tenchu_assets::kurenai::player::Hero::Ayame; 2]
    );
    assert!(Item::KurenaiVoice(0).reset_setting(&mut s));
    assert_eq!(s.kurenai_voices, Settings::default().kurenai_voices);
    s.retro = true;
    assert_eq!(s.rendering().kurenai_bodies, [None; 2]);
    assert_eq!(s.rendering().kurenai_weapons, [None; 2]);
    s.retro = false;
    assert!(Item::KurenaiWeapon(0).reset_setting(&mut s));
    assert_eq!(s.kurenai_weapons, [None, Some(0)]);
    s.kurenai_weapons = [Some(20), Some(99)];
    assert!(Item::KurenaiBody(1).reset_setting(&mut s));
    assert_eq!(s.kurenai_bodies, [Some(9), None]);
    s.kurenai_bodies = [Some(3), Some(77)];
    s.validate();
    assert_eq!(s.kurenai_bodies, [None; 2]);
    assert_eq!(s.kurenai_weapons, [None; 2]);
    s.kurenai_imported_bodies = ["disc:0".into(), "pack:rfd/pl01".into()];
    let mut restored: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    restored.validate();
    assert_eq!(restored.kurenai_model(1), "pack:rfd/pl01");
    restored.retro = true;
    assert!(restored.rendering().kurenai_model(1).is_empty());
    restored.retro = false;
    assert!(Item::KurenaiBody(0).change_setting(&mut restored, 1));
    assert_eq!(restored.kurenai_model(0), "pack:kurenai/0");
    assert!(Item::KurenaiBody(0).reset_setting(&mut restored));
    assert!(restored.kurenai_model(0).is_empty());
    assert_eq!(restored.kurenai_model(1), "pack:rfd/pl01");
}
