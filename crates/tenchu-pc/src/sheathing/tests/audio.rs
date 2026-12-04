use super::super::*;
use std::sync::Arc;
use tenchu_assets::audio::{
    bank::Bank,
    voice::{Dialect, VoiceSet},
};
use tenchu_core::game::moveset::{SELECTED_WEAPON_VOICE, UNARMED_VOICE};

fn render(bank: &Arc<Bank>, id: i16) -> Vec<[f32; 2]> {
    let mut mixer = tenchu_audio::Mixer::new(48000);
    mixer.set_bank(bank.clone());
    mixer.play(id, 126, 64);
    let mut frames = vec![[0.0; 2]; 24000];
    mixer.render(&mut frames);
    frames
}

pub(crate) fn assert_impact(bank: &Arc<Bank>, id: i16, source: &Arc<Bank>, source_id: i16) {
    let frames = render(bank, id);
    assert!(
        frames.iter().flatten().any(|v| v.abs() > 0.01),
        "silent impact"
    );
    assert_eq!(
        frames,
        render(source, source_id),
        "impact differs from original disc"
    );
}

#[test]
#[ignore = "requires TENCHU2_DISC; portable impacts exactly reproduce original Tatsumaru swing and impact cues and old JSON imports remain valid"]
fn unarmed_impact_imports_preserve_samples_and_legacy_files() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let source = Arc::new(tenchu_assets::tenchu2::audio::sound_bank(&disc, 2, 0).unwrap());
    for moves in [
        tenchu_assets::tenchu2::import(&disc).unwrap(),
        tenchu_assets::tenchu2::unarmed::import_wang(&disc).unwrap(),
    ] {
        let bytes = imports::encode(&moves).unwrap();
        assert!(bytes.len() < imports::LIMIT);
        let copy = imports::decode(&bytes).unwrap();
        let impacts = copy.impacts.as_ref().unwrap();
        let mut old_export = copy.clone();
        old_export.impacts = Some(legacy_impacts(impacts));
        let old_export = imports::decode(&imports::encode(&old_export).unwrap()).unwrap();
        for cue in [4, 5] {
            assert_impact(
                &old_export.impacts.as_ref().unwrap().bank,
                cue,
                &source,
                0x40 | cue,
            );
        }
        for cue in [2, 4, 5] {
            assert_impact(&impacts.bank, cue, &source, 0x40 | cue);
        }
        for cue in [0, 1, 3, 6, 9, 15] {
            assert!(
                render(&impacts.bank, cue)
                    .iter()
                    .flatten()
                    .all(|&v| v == 0.0)
            );
        }
        let mut legacy = serde_json::to_value(&moves).unwrap();
        legacy.as_object_mut().unwrap().remove("impacts");
        assert!(
            imports::decode(&serde_json::to_vec(&legacy).unwrap())
                .unwrap()
                .impacts
                .is_none()
        );
        for corruption in 0..3 {
            let mut invalid = copy.clone();
            let bank = Arc::make_mut(&mut invalid.impacts.as_mut().unwrap().bank);
            match corruption {
                0 => bank.programs[0].as_mut().unwrap().tones[4].sample = usize::MAX,
                1 => bank.samples[1].loop_start = Some(bank.samples[1].frames.len()),
                _ => bank.programs[0].as_mut().unwrap().tones[3].volume = 127,
            }
            assert!(imports::decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
        }
    }
}

fn legacy_impacts(voice: &VoiceSet) -> VoiceSet {
    let mut old = voice.clone();
    let bank = Arc::make_mut(&mut old.bank);
    bank.samples.remove(1);
    let tones = &mut bank.programs[0].as_mut().unwrap().tones;
    tones[2].sample = 0;
    tones[2].volume = 0;
    tones[4].sample -= 1;
    tones[5].sample -= 1;
    old.validate_impacts().unwrap();
    old
}

fn toggle_weapon(game: &mut Game) {
    game.roster
        .get_mut(game.player_id)
        .sheathing
        .as_mut()
        .unwrap()
        .input(true);
    for _ in 0..100 {
        game.step(0).unwrap();
        game.roster
            .get_mut(game.player_id)
            .sheathing
            .as_mut()
            .unwrap()
            .input(false);
    }
}

#[test]
#[ignore = "requires both discs; T1 unarmed impacts override weapon choices, survive saved attack completion and reset when changing styles"]
fn unarmed_impacts_follow_attack_not_weapon_or_current_pose() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let tatsumaru = tenchu_assets::tenchu2::import(&disc).unwrap();
    let wang = tenchu_assets::tenchu2::unarmed::import_wang(&disc).unwrap();
    let onikage = onikage_impacts(&assets).unwrap();
    let sword = Arc::new(
        VoiceSet::extract(
            &Bank::load(&assets, 0, 1, tenchu_assets::script::Language::Japanese).unwrap(),
            5,
            Dialect::Gaisen,
        )
        .unwrap(),
    );
    for character in 0..2 {
        let mut game = crate::session::Options {
            character,
            ..Default::default()
        }
        .load(&assets)
        .unwrap();
        game.events = Default::default();
        for _ in 0..30 {
            game.step(0).unwrap();
        }
        for style in [
            UnarmedStyle::Onikage,
            UnarmedStyle::Tatsumaru,
            UnarmedStyle::WangXiaohai,
            UnarmedStyle::Onikage,
        ] {
            configure(
                &mut game,
                &assets,
                Settings {
                    enabled: true,
                    unarmed: true,
                    ..Default::default()
                },
            )
            .unwrap();
            let expected = match style {
                UnarmedStyle::Onikage => &onikage,
                UnarmedStyle::Tatsumaru => {
                    game.set_player_t2_unarmed(&tatsumaru).unwrap();
                    tatsumaru.impacts.as_ref().unwrap()
                }
                UnarmedStyle::WangXiaohai => {
                    game.set_player_t2_unarmed(&wang).unwrap();
                    wang.impacts.as_ref().unwrap()
                }
            };
            game.set_player_sheathing(
                Settings {
                    enabled: true,
                    unarmed: true,
                    unarmed_style: style,
                    ..Default::default()
                },
                None,
            )
            .unwrap();
            assert_impact(
                &game.mission.moveset_voices[&UNARMED_VOICE].bank,
                4,
                &expected.bank,
                4,
            );
            toggle_weapon(&mut game);
            assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN, 0);
            game.step(tenchu_core::input::SQUARE).unwrap();
            assert_eq!(game.player().status, tenchu_core::actor::State::Attack);
            let impacts = [2, 4, 5].map(|cue| game.voice_event(game.player_id, cue));
            let mut old_pack: Game =
                postcard::from_bytes(&postcard::to_allocvec(&game).unwrap()).unwrap();
            Arc::make_mut(&mut old_pack.mission.moveset_voices)
                .insert(UNARMED_VOICE, Arc::new(legacy_impacts(expected)));
            restore_impacts(&mut old_pack, &assets).unwrap();
            old_pack.intelligence.voices = [2, 4, 5]
                .map(|cue| old_pack.voice_event(old_pack.player_id, cue))
                .into();
            for sound in old_pack.audio_with_burning([], None).unwrap() {
                let source = if sound.sound.id == 2 {
                    &onikage.bank
                } else {
                    &expected.bank
                };
                assert_impact(
                    sound.bank.as_ref().unwrap(),
                    sound.sound.id,
                    source,
                    sound.sound.id,
                );
            }
            let mut legacy: Game =
                postcard::from_bytes(&postcard::to_allocvec(&game).unwrap()).unwrap();
            Arc::make_mut(&mut legacy.mission.moveset_voices).remove(&UNARMED_VOICE);
            let before = postcard::to_allocvec(&legacy.roster).unwrap();
            restore_impacts(&mut legacy, &assets).unwrap();
            assert_eq!(postcard::to_allocvec(&legacy.roster).unwrap(), before);
            // Old pending events have no attack-source tag; retain that recorded cue.
            legacy.intelligence.voices = impacts
                .map(|mut event| {
                    event.id &= 15;
                    event
                })
                .into();
            assert!(
                legacy
                    .audio_with_burning([], None)
                    .unwrap()
                    .iter()
                    .all(|s| s.bank.as_ref().is_none_or(|b| !Arc::ptr_eq(
                        b,
                        &legacy.mission.moveset_voices[&UNARMED_VOICE].bank
                    )))
            );
            legacy.intelligence.voices = [2, 4, 5]
                .map(|cue| legacy.voice_event(legacy.player_id, cue))
                .into();
            for sound in legacy.audio_with_burning([], None).unwrap() {
                assert_impact(
                    sound.bank.as_ref().unwrap(),
                    sound.sound.id,
                    &onikage.bank,
                    sound.sound.id,
                );
            }
            for selected in [None, Some(sword.clone())] {
                let voices = Arc::make_mut(&mut game.mission.moveset_voices);
                if let Some(voice) = &selected {
                    voices.insert(SELECTED_WEAPON_VOICE, voice.clone());
                } else {
                    voices.remove(&SELECTED_WEAPON_VOICE);
                }
                game.intelligence.voices = impacts.into();
                let saved = postcard::to_allocvec(&game).unwrap();
                let copy: Game = postcard::from_bytes(&saved).unwrap();
                assert_eq!(postcard::to_allocvec(&copy).unwrap(), saved);
                for state in [&game, &copy] {
                    for sound in state.audio_with_burning([], None).unwrap() {
                        assert_impact(
                            sound.bank.as_ref().unwrap(),
                            sound.sound.id,
                            &expected.bank,
                            sound.sound.id,
                        );
                    }
                }
                assert_eq!(postcard::to_allocvec(&game).unwrap(), saved);
                game.intelligence.voices = [3, 9]
                    .map(|cue| game.voice_event(game.player_id, cue))
                    .into();
                let sounds = game.audio_with_burning([], None).unwrap();
                assert_eq!(sounds[0].bank.is_some(), selected.is_some());
                if let Some(voice) = &selected {
                    assert!(Arc::ptr_eq(sounds[0].bank.as_ref().unwrap(), &voice.bank));
                }
                assert!(sounds[1].bank.is_none(), "unarmed impacts replaced speech");
            }
            for _ in 0..100 {
                game.step(0).unwrap();
            }
            assert_ne!(game.player().status, tenchu_core::actor::State::Attack);
            game.intelligence.voices = impacts.into();
            for sound in game.audio_with_burning([], None).unwrap() {
                assert_impact(
                    sound.bank.as_ref().unwrap(),
                    sound.sound.id,
                    &expected.bank,
                    sound.sound.id,
                );
            }
            toggle_weapon(&mut game);
            assert_ne!(game.player().attribute & ATTR_WEAPON_DRAWN, 0);
            game.intelligence.voices = [2, 4, 5]
                .map(|cue| game.voice_event(game.player_id, cue))
                .into();
            for sound in game.audio_with_burning([], None).unwrap() {
                assert!(Arc::ptr_eq(sound.bank.as_ref().unwrap(), &sword.bank));
            }
            Arc::make_mut(&mut game.mission.moveset_voices).remove(&SELECTED_WEAPON_VOICE);
            for sound in game.audio_with_burning([], None).unwrap() {
                assert!(sound.bank.is_none());
                assert!(matches!(sound.sound.id, 0x52 | 0x54 | 0x55));
            }
            Arc::make_mut(&mut game.mission.moveset_voices)
                .insert(SELECTED_WEAPON_VOICE, sword.clone());
            configure(&mut game, &assets, Settings::default()).unwrap();
            game.intelligence.voices = vec![game.voice_event(game.player_id, 4)];
            assert!(Arc::ptr_eq(
                game.audio_with_burning([], None).unwrap()[0]
                    .bank
                    .as_ref()
                    .unwrap(),
                &sword.bank
            ));
        }
    }
}
