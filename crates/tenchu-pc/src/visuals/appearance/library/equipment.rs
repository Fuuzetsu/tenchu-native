use super::*;
use crate::settings::Settings;
use std::borrow::Cow;
use tenchu_assets::weapon::{Draw, Equipment, kind};
use tenchu_core::game::Game;

impl Body {
    pub(crate) fn selected_equipment(&self, moveset: Option<&Body>) -> Option<Cow<'_, Equipment>> {
        let equipment = self.equipment.as_deref()?;
        let hanbe = self
            .moveset_character()
            .is_some_and(|character| character.weapon == kind::KATANAL);
        let izayoi = matches!(
            self.resource.as_str(),
            "tenchu2/actors/tatu2" | "tenchu2/actors/tatu2_m"
        );
        let hanbe_moves = moveset.is_some_and(|body| {
            body.moveset_character()
                .is_some_and(|character| character.weapon == kind::KATANAL)
        });
        let izayoi_moves = moveset.is_some_and(|body| {
            body.imported_moveset.as_ref().is_some_and(|moves| {
                matches!(moves.equipment.draw, Draw::Fixed)
                    && moves.equipment.attachments.iter().any(|attachment| {
                        attachment.slot == 2
                            && attachment.model.source_id == "tenchu2/weapons/izaA/0"
                    })
            })
        });
        if !(hanbe || izayoi) || hanbe_moves || izayoi_moves {
            return Some(Cow::Borrowed(equipment));
        }
        // These source rigs park the blade until a character-specific sequence.
        // An independent sword choice instead follows the host's draw/stow state.
        let mut equipment = equipment.clone();
        equipment.draw = Draw::Single;
        if izayoi {
            for attachment in &mut equipment.attachments {
                if attachment.slot == 2 {
                    attachment.melee = true;
                }
            }
        }
        Some(Cow::Owned(equipment))
    }
}

impl Library {
    pub(super) fn load_equipment(&mut self, assets: &GameAssets<impl ReadAt>) -> Result<()> {
        let mut game = Game::new(
            MissionAssets::load(assets, 0, 0, 1)?,
            &Executable::new(&assets.executable)?,
            0,
            1,
        )?;
        game.events = Default::default();
        self.moveset_contacts = game.mission.weapons.hitboxes.clone();
        self.melee_clips = game
            .mission
            .weapons
            .attacks
            .iter()
            .filter(|attack| attack.start > 0)
            .map(|attack| (attack.clip, attack.clone()))
            .collect();
        for _ in 0..30 {
            game.step(0)?;
        }
        let vram = Arc::new(game.mission.vram.clone());
        let mut known = BTreeMap::new();
        for body in &mut self.bodies {
            let Some(character) = &body.character else {
                continue;
            };
            if body.parts.len() != 15 {
                continue;
            }
            let key = (
                character.weapon,
                character.width,
                (character.kind < 2).then_some(character.kind),
            );
            let equipment = if let Some(equipment) = known.get(&key) {
                Arc::clone(equipment)
            } else {
                game.set_player_moveset(Some(character), &body.clips, Default::default())?;
                self.melee_hitboxes
                    .insert(character.weapon, game.player().weapon_hitbox);
                let equipment =
                    Arc::new(crate::sheathing::equipment(&game, character.kind, &vram)?);
                known.insert(key, equipment.clone());
                equipment
            };
            body.equipment = Some(equipment);
        }
        Ok(())
    }

    pub(super) fn add_rikimaru_sword(&mut self) {
        let Some(body) = self.bodies.iter().find(|body| body.id == "disc:0") else {
            return;
        };
        let Some(scabbard) = crate::visuals::appearance::sheath::scabbard(&body.parts) else {
            return;
        };
        let mut sword = body.clone();
        let Some(equipment) = &mut sword.equipment else {
            return;
        };
        Arc::make_mut(equipment)
            .attachments
            .push(tenchu_assets::weapon::Attachment {
                part: 1,
                slot: 4,
                position: [0; 3],
                melee: false,
                model: Arc::new(tenchu_assets::weapon::ImportedModel {
                    id: "gaisen:rikimaru/scabbard".into(),
                    source_id: "actors/0000/1/scabbard".into(),
                    geometry: vec![scabbard],
                    vram: body.vram.clone(),
                }),
            });
        sword.name = "Rikimaru · sword and back sheath (T1)".into();
        sword.id = "disc:0:scabbard".into();
        sword.character = None;
        self.gaisen_variants.push(sword);
    }

    pub fn weapon(&self, id: &str) -> Result<Option<&Body>> {
        if id.is_empty() {
            return Ok(None);
        }
        self.get(id)
            .filter(|body| body.equipment.is_some())
            .map(Some)
            .ok_or_else(|| format!("Weapon equipment unavailable: {id}"))
    }

    #[cfg(any(not(target_arch = "wasm32"), test))]
    pub fn voice(&self, id: &str) -> Result<Option<&Arc<tenchu_assets::audio::voice::VoiceSet>>> {
        self.voice_in(id, tenchu_assets::script::Language::Japanese)
    }

    pub fn equipment_choices(&self) -> Vec<(String, String)> {
        std::iter::once((String::new(), "Follow moveset".into()))
            .chain(
                self.bodies
                    .iter()
                    .chain(
                        self.gaisen_variants
                            .iter()
                            .filter(|b| b.id == "disc:0:scabbard"),
                    )
                    .filter(|body| body.equipment.is_some())
                    .map(|body| {
                        let name = if matches!(
                            body.resource.as_str(),
                            "tenchu2/actors/tatu2" | "tenchu2/actors/tatu2_m"
                        ) {
                            format!("{} · Izayoi sword", body.name)
                        } else if body.resource == "tenchu2/actors/yorojyu" {
                            format!("{} · Dual katana", body.name)
                        } else if body.resource == "tenchu2/actors/kagami" {
                            format!("{} · Sword", body.name)
                        } else {
                            body.name.clone()
                        };
                        (body.id.clone(), name)
                    }),
            )
            .collect()
    }

    pub fn voice_choices(&self) -> Vec<(String, String)> {
        std::iter::once((String::new(), "Follow moveset".into()))
            .chain(
                self.bodies
                    .iter()
                    .filter(|body| body.moveset_voice().is_some())
                    .flat_map(|body| {
                        let mut choices = vec![(body.id.clone(), body.name.clone())];
                        if !body.is_tenchu2() {
                            choices[0].1.push_str(" · Game language");
                            choices.extend(super::voices::LANGUAGES.map(|(_, code, label)| {
                                (
                                    format!("voice:{code}:{}", body.id),
                                    format!("{} · {label}", body.name),
                                )
                            }));
                        }
                        choices
                    }),
            )
            .collect()
    }

    pub fn apply_player(&self, game: &mut Game, settings: &Settings) -> Result<bool> {
        let moveset = self.moveset(settings)?;
        let weapon = self.weapon(&settings.weapon_model)?;
        let language = game.mission.scripts.language;
        let voice = self.voice_in(&settings.voice_model, language)?;
        let mix = self.resolve_mix(&settings.selected_moves());
        let changed_moves = !game.moveset.matches_style(
            moveset.and_then(|b| b.moveset_character()).map(|c| c.kind),
            settings.model_moveset_options,
            &mix,
        );
        if changed_moves {
            if let Some(body) = moveset {
                body.apply_mix(game, settings.model_moveset_options, &mix)?;
            } else {
                game.set_player_style(None, &[], None, settings.model_moveset_options, &mix)?;
            }
            if let Some(sheathing) = game.player().sheathing.as_ref().map(|s| s.settings) {
                let kind = crate::sheathing::fallback_kind(game);
                let body = self
                    .get(&format!("disc:{kind}"))
                    .ok_or("Missing ninja sheathing motions")?;
                let motions = crate::sheathing::fallback_motions(
                    body.character.as_ref().ok_or("Missing ninja character")?,
                    &body.clips,
                )?;
                game.set_player_sheathing(sheathing, Some(&motions))?;
            }
        }
        let mut changed_language = false;
        if moveset
            .into_iter()
            .chain(weapon)
            .any(|body| body.is_tenchu2())
            && let Some(voice) = self.voice_in(&format!("disc:{}", game.player().kind), language)?
        {
            let key = tenchu_core::game::moveset::CAMPAIGN_WEAPON_VOICE;
            if game
                .mission
                .moveset_voices
                .get(&key)
                .is_none_or(|old| !Arc::ptr_eq(old, voice))
            {
                Arc::make_mut(&mut game.mission.moveset_voices).insert(key, voice.clone());
                changed_language = true;
            }
        }
        let kills = settings
            .model_stealth_kills
            .then(|| {
                let paired = |body: &Body| {
                    body.imported_moveset
                        .as_ref()
                        .is_some_and(|m| m.stealth.is_some())
                };
                moveset.filter(|b| paired(b)).or_else(|| {
                    let resource = match game.player().kind {
                        0 => "tenchu2/actors/rikimaru",
                        1 => "tenchu2/actors/ayame",
                        _ => return None,
                    };
                    self.bodies
                        .iter()
                        .find(|body| body.resource == resource && paired(body))
                })
            })
            .flatten()
            .and_then(|body| body.imported_moveset.as_ref()?.stealth.as_ref());
        let changed_kills = game.set_imported_player_kills(kills)?;
        let changed_mix = game.combat.mix_stealth_kills != settings.mix_stealth_kills;
        game.combat.mix_stealth_kills = settings.mix_stealth_kills;
        if let Some(body) = moveset.filter(|b| !b.is_tenchu2() && b.voice_set.is_some())
            && let Some(kind) = game.moveset.kind
            && let Some(localized) = self.voice_in(&body.id, language)?
            && game
                .mission
                .moveset_voices
                .get(&kind)
                .is_none_or(|old| !Arc::ptr_eq(old, localized))
        {
            Arc::make_mut(&mut game.mission.moveset_voices).insert(kind, localized.clone());
            changed_language = true;
        }
        let selected = weapon.and_then(|body| body.selected_equipment(moveset));
        let equipment = selected
            .as_deref()
            .or_else(|| moveset.and_then(|b| b.imported_moveset.as_ref().map(|m| &m.equipment)));
        let changed_weapon = game.set_player_equipment(
            &settings.weapon_model,
            equipment,
            weapon.and_then(|b| b.moveset_voice()),
        )?;
        let previous = game
            .mission
            .moveset_voices
            .get(&tenchu_core::game::moveset::SELECTED_VOICE);
        let changed_voice = game.moveset.voice_model != settings.voice_model
            || match (previous, voice) {
                (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
                (None, None) => false,
                _ => true,
            };
        if changed_voice {
            game.moveset.voice_model.clone_from(&settings.voice_model);
            let voices = Arc::make_mut(&mut game.mission.moveset_voices);
            voices.remove(&tenchu_core::game::moveset::SELECTED_VOICE);
            if let Some(voice) = voice {
                voices.insert(tenchu_core::game::moveset::SELECTED_VOICE, voice.clone());
            }
        }
        Ok(changed_moves
            || changed_weapon
            || changed_voice
            || changed_language
            || changed_kills
            || changed_mix)
    }
}

#[cfg(test)]
mod tests;
