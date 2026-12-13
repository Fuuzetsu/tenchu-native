use super::*;
use crate::{settings::Settings, visuals::appearance::library::Library};
use tenchu_assets::{audio::stream::Clip, tenchu2::Edition};
use tenchu_core::game::Game;
mod fall;

fn prepared(assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>) -> Game {
    let mut game = crate::session::Options::default().load(assets).unwrap();
    game.events = Default::default();
    for _ in 0..30 {
        game.step(0).unwrap();
    }
    game.music.clear();
    game
}

#[test]
#[ignore = "requires TENCHU_DISC; one acrobatic recording, independent action overrides"]
fn acrobatic_actions_share_retail_audio_but_accept_independent_overrides() {
    use tenchu_assets::audio::context::Context;
    use tenchu_audio::library::{Library as Sounds, Rule, Selection, context_source};
    use tenchu_core::ids::*;

    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut game = prepared(&assets);
    let bank = Arc::new(crate::audio::game_bank(&assets, &game).unwrap());
    let sounds = Arc::new(std::sync::Mutex::new(Sounds::default()));
    let mut play = |action| {
        game.roster.get_mut(game.player_id).motion.action = action;
        game.intelligence.voices = vec![game.voice_event(game.player_id, 0x13)];
        let event = game.audio_with_burning([], None).unwrap().remove(0);
        let (tx, rx) = mpsc::channel();
        let mut playback = Playback::new(48000, rx);
        tx.send(Command::Bank(bank.clone())).unwrap();
        tx.send(Command::Library(sounds.clone())).unwrap();
        tx.send(Command::Effect(event)).unwrap();
        playback.update();
        (0..4800)
            .map(|_| playback.mixer.frame())
            .collect::<Vec<_>>()
    };
    let original = play(MOT_SQUAT_BACKFLIP);
    assert!(original.iter().flatten().any(|&v| v != 0.0));
    let shared = sounds.lock().unwrap().recent[0].id.clone();
    let actions = [
        (MOT_SQUAT_ROLL_F, Context::CrouchRoll),
        (MOT_MOVE_DASH_LEFT, Context::Feint),
        (MOT_CHASE_DASH_BACK, Context::Feint),
        (MOT_STATE_CLIMB, Context::StepUp),
    ];
    for (action, context) in actions {
        assert_eq!(play(action), original);
        let id = sounds.lock().unwrap().recent[0].id.clone();
        assert_eq!(context_source(&id), Some((context, shared.as_str())));
    }
    for (action, context) in actions {
        play(action);
        let id = sounds.lock().unwrap().recent[0].id.clone();
        sounds.lock().unwrap().install(
            true,
            [(
                id,
                Rule {
                    clips: vec![],
                    selection: Selection::First,
                    gain: 1.0,
                    muted: true,
                },
            )]
            .into(),
        );
        for (other, target) in actions {
            let pcm = play(other);
            if context == target {
                assert!(pcm.iter().flatten().all(|&v| v == 0.0));
            } else {
                assert_eq!(pcm, original);
            }
        }
        assert_eq!(play(MOT_SQUAT_BACKFLIP), original);
    }
}

#[test]
#[ignore = "requires Gaisen and T2 discs; custom campaign weapon rules survive imported styles and preserve source PCM without overrides"]
fn imported_combat_styles_preserve_campaign_sound_rules() {
    use tenchu_assets::audio::context::Context;
    use tenchu_audio::library::{Library as Sounds, Rule, Selection, contextual_id};
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut different = 0;
    for hero in 0..2 {
        let mut game = crate::session::Options {
            character: hero,
            ..Default::default()
        }
        .load(&assets)
        .unwrap();
        game.events = Default::default();
        for _ in 0..30 {
            game.step(0).unwrap();
        }
        let campaign = Arc::new(crate::audio::game_bank(&assets, &game).unwrap());
        for name in ["rikimaru", "ayame", "tatumaru"] {
            let id = ["tenchu2-jp", "tenchu2-eu"]
                .into_iter()
                .map(|p| format!("{p}:{name}"))
                .find(|id| library.get(id).is_some())
                .unwrap();
            let settings = Settings {
                model_moveset: true,
                moveset_model: id,
                model_stealth_kills: true,
                voice_model: format!("disc:{hero}"),
                ..Default::default()
            };
            library.apply_player(&mut game, &settings).unwrap();
            let campaign_voice = game.mission.moveset_voices
                [&tenchu_core::game::moveset::CAMPAIGN_WEAPON_VOICE]
                .clone();
            for cue in 0..6 {
                for context in [Context::DrawWeapon, Context::StealthKill] {
                    let mut voice = game.voice_event(game.player_id, cue);
                    voice.context = Some(context);
                    game.intelligence.voices = vec![voice];
                    let event = game.audio_with_burning([], None).unwrap().remove(0);
                    let (campaign_bank, campaign_id) = event.campaign_sound.as_ref().unwrap();
                    assert!(Arc::ptr_eq(campaign_bank, &campaign_voice.bank));
                    assert_eq!(
                        *campaign_id,
                        campaign_voice.cue(
                            tenchu_assets::audio::voice::Dialect::Gaisen,
                            cue as u8,
                            false
                        )
                    );
                    let bank = event.bank.as_ref().unwrap();
                    let sound = event.sound;
                    let sounds = Arc::new(std::sync::Mutex::new(Sounds::default()));
                    let mut original = Mixer::new(48000);
                    original.set_library(sounds.clone());
                    original.set_bank(campaign.clone());
                    original.play_from(campaign_bank, *campaign_id, sound.volume, sound.pan);
                    let key = sounds.lock().unwrap().recent[0].id.clone();
                    original.clear_effects();
                    original.play_from(bank, sound.id, sound.volume, sound.pan);
                    different += usize::from(sounds.lock().unwrap().recent[0].id != key);
                    let expected: Vec<_> = (0..4800).map(|_| original.frame()).collect();
                    assert!(expected.iter().flatten().any(|&v| v != 0.0));
                    for rules in [None, Some(false), Some(true)] {
                        let (sender, receiver) = mpsc::channel();
                        let mut output = Playback::new(48000, receiver);
                        let key = if rules == Some(true) {
                            contextual_id(voice.context.unwrap(), &key)
                        } else {
                            key.clone()
                        };
                        sounds.lock().unwrap().install(
                            true,
                            rules
                                .map(|_| {
                                    [(
                                        key,
                                        Rule {
                                            clips: vec![],
                                            selection: Selection::First,
                                            gain: 1.0,
                                            muted: true,
                                        },
                                    )]
                                    .into()
                                })
                                .unwrap_or_default(),
                        );
                        sender.send(Command::Bank(campaign.clone())).unwrap();
                        sender.send(Command::Library(sounds.clone())).unwrap();
                        sender.send(Command::Effect(event.clone())).unwrap();
                        output.update();
                        let actual: Vec<_> = (0..4800).map(|_| output.mixer.frame()).collect();
                        if rules.is_some() {
                            assert!(actual.iter().flatten().all(|&v| v == 0.0));
                        } else {
                            assert_eq!(actual, expected);
                        }
                    }
                }
            }
            game.intelligence.voices = vec![game.voice_event(game.player_id, 6)];
            assert!(
                game.audio_with_burning([], None)
                    .unwrap()
                    .iter()
                    .all(|e| e.campaign_sound.is_none())
            );
        }
    }
    assert!(
        different > 0,
        "owned T2 imports expose distinct sound identities"
    );
    eprintln!(
        "{different} imported cues use a different identity while retaining campaign overrides"
    );
}

fn selected(id: &str, follow: bool) -> Settings {
    Settings {
        player_model: id.into(),
        model_moveset: true,
        moveset_model: id.into(),
        voice_model: if follow { String::new() } else { id.into() },
        ..Default::default()
    }
}

fn playback(
    assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    game: &Game,
) -> (crate::audio::Audio, Playback) {
    let path = std::env::var_os("TENCHU_DISC").unwrap();
    let (audio, receiver) = super::super::super::tests::recording(path.as_ref(), assets);
    audio.output().send(Command::Bank(Arc::new(
        crate::audio::game_bank(assets, game).unwrap(),
    )));
    (audio, Playback::new(48000, receiver))
}

fn live(
    assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    game: &Game,
) -> Vec<[f32; 2]> {
    let (mut audio, mut playback) = playback(assets, game);
    audio.tick(game, None, Default::default(), []).unwrap();
    playback.update();
    let mut frames = vec![[0.0; 2]; 48000 * 4];
    playback.mixer.render(&mut frames);
    frames
}

fn from_clip(clip: Arc<Clip>) -> Vec<[f32; 2]> {
    let mut mixer = Mixer::new(48000);
    mixer.replace_effect(clip, 126, 64);
    let mut frames = vec![[0.0; 2]; 48000 * 4];
    mixer.render(&mut frames);
    frames
}

fn configured_library() -> (
    tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    Library,
) {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    for path in ["TENCHU2_EU_DISC", "TENCHU2_DISC"] {
        crate::tenchu2::menu::remember(std::env::var_os(path).unwrap().as_ref()).unwrap();
    }
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load(&assets).unwrap();
    (assets, library)
}

fn source_clip(edition: Edition, hero: u16, falling: bool) -> Arc<Clip> {
    let path = if edition == Edition::Japan {
        "TENCHU2_DISC"
    } else {
        "TENCHU2_EU_DISC"
    };
    let disc = crate::source::open_disc(std::env::var_os(path).unwrap().as_ref()).unwrap();
    let tracks = tenchu_assets::tenchu2::music::cues(&disc).unwrap();
    Arc::new(Clip::load(&disc, &tracks[&(14 + hero * 2 + u16::from(falling))]).unwrap())
}

fn capture(id: &str, falling: bool, frames: &[[f32; 2]]) {
    let Some(directory) = std::env::var_os("TENCHU_T1_DEATH_CAPTURE") else {
        return;
    };
    let directory = std::path::PathBuf::from(directory);
    std::fs::create_dir_all(&directory).unwrap();
    let name = format!(
        "{}-{}",
        id.replace(':', "-"),
        if falling { "fall" } else { "ordinary" }
    );
    let length = frames.len() as u32 * 4;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + length).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(48000u32.to_le_bytes());
    bytes.extend((48000u32 * 4).to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(length.to_le_bytes());
    bytes.extend(
        frames
            .iter()
            .flatten()
            .flat_map(|s| ((s * 32768.0).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes()),
    );
    std::fs::write(directory.join(format!("{name}.wav")), bytes).unwrap();
    std::fs::write(directory.join(format!("{name}.json")), serde_json::to_vec_pretty(&serde_json::json!({
        "campaign_hero": "Rikimaru", "player_model": id, "model_moveset": true, "moveset_model": id,
        "voice_model": id, "falling": falling, "source_cue": if falling { 0x49 } else { 8 },
        "method": "isolated source fatal event through real Audio.tick and output Playback; not ordinary play",
        "output": "48000Hz stereo; normal source volume126/pan64; mixer master0.5"
    })).unwrap()).unwrap();
}

#[test]
#[ignore = "requires JP, EU, Gaisen discs and isolated TENCHU_T2_CONFIG; selected hero death/fall source events through T1 live output"]
fn t1_selected_hero_death_vocals_follow_source_events() {
    let (assets, library) = configured_library();
    let mut game = prepared(&assets);
    let mut mismatches = Vec::new();
    let mut cases = 0;
    let registries: Vec<_> = ["TENCHU2_DISC", "TENCHU2_EU_DISC"]
        .into_iter()
        .map(|path| {
            let disc = crate::source::open_disc(std::env::var_os(path).unwrap().as_ref()).unwrap();
            tenchu_assets::tenchu2::registry::Registry::load(&disc).unwrap()
        })
        .collect();
    for body in &library.bodies {
        if let Some(moves) = &body.imported_moveset {
            let edition = if body.id.starts_with("tenchu2-jp:") {
                Edition::Japan
            } else {
                Edition::Europe
            };
            let (decoded, kind) =
                crate::tenchu2::voices::imported_source(moves.character.kind).unwrap();
            assert_eq!(decoded, edition);
            let registry = registries.iter().find(|r| r.edition == edition).unwrap();
            let original = registry.actors.iter().find(|a| a.kind == kind).unwrap();
            assert_eq!(moves.character.model, original.model, "{}", body.id);
        }
    }
    for edition in [Edition::Japan, Edition::Europe] {
        for (name, hero) in [
            ("rikimaru", 0),
            ("rikia", 0),
            ("ayame", 1),
            ("ayamea", 1),
            ("tatumaru", 2),
            ("tatua", 2),
            ("tatua_m", 2),
            ("tatu2", 2),
            ("tatu2_m", 2),
        ] {
            let id = format!("{}{name}", edition.model_prefix());
            for follow in [false, true] {
                game.roster.get_mut(game.player_id).health = 100;
                let settings = selected(&id, follow);
                library.apply_player(&mut game, &settings).unwrap();
                assert_eq!(game.player().kind, 0);
                game.roster.get_mut(game.player_id).health = 0;
                for falling in [false, true] {
                    game.intelligence.voices =
                        vec![game.voice_event(game.player_id, if falling { 0x49 } else { 8 })];
                    let actual = live(&assets, &game);
                    let frames = from_clip(source_clip(edition, hero, falling));
                    if actual != frames {
                        mismatches.push(format!("{id} follow={follow} falling={falling}"));
                    }
                    if !follow && name == "ayame" {
                        capture(&id, falling, &actual);
                    }
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 72);
    assert!(
        mismatches.is_empty(),
        "wrong selected death audio: {mismatches:?}"
    );
}

#[test]
#[ignore = "requires JP, EU, Gaisen discs and isolated TENCHU_T2_CONFIG; actual saved/cached Follow identity and live/export parity"]
fn t1_selected_death_survives_save_and_export() {
    use crate::visuals::{appearance::Appearance, pack::Pack};
    let (assets, library) = configured_library();
    let mut game = prepared(&assets);
    let directory =
        std::env::temp_dir().join(format!("tenchu-death-export-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    for edition in [Edition::Japan, Edition::Europe] {
        let id = format!("{}ayame", edition.model_prefix());
        for follow in [false, true] {
            game.roster.get_mut(game.player_id).health = 100;
            let settings: Settings =
                serde_json::from_slice(&serde_json::to_vec(&selected(&id, follow)).unwrap())
                    .unwrap();
            library.apply_player(&mut game, &settings).unwrap();
            game.roster.get_mut(game.player_id).health = 0;
            for falling in [false, true] {
                game.intelligence.voices =
                    vec![game.voice_event(game.player_id, if falling { 0x49 } else { 8 })];
                let saved = crate::savestate::encode(&game).unwrap();
                let mut recorder = crate::rewind::Recorder::default();
                game.capture(&mut recorder).unwrap();
                let cached = recorder.finish().unwrap();
                let expected = from_clip(source_clip(edition, 1, falling));
                for (index, restored) in [
                    &game,
                    &crate::savestate::decode::<Game>(&saved).unwrap(),
                    &cached.decode().unwrap(),
                ]
                .into_iter()
                .enumerate()
                {
                    assert_eq!(restored.player().kind, 0);
                    let body = Appearance::build(
                        restored,
                        &settings.player_model,
                        &Pack::default(),
                        &Pack::default(),
                        &Default::default(),
                        Some(&library),
                    )
                    .unwrap()
                    .unwrap();
                    assert_eq!(
                        postcard::to_allocvec(&body.parts).unwrap(),
                        postcard::to_allocvec(&library.get(&id).unwrap().parts).unwrap()
                    );
                    let before = postcard::to_allocvec(restored).unwrap();
                    assert!(
                        live(&assets, restored) == expected,
                        "{id} follow={follow} fall={falling} restore={index}"
                    );
                    let path = directory.join("audio.f32le");
                    let mut export = crate::video::ExportSound::new(&path).unwrap();
                    export.reload(&assets, restored, None).unwrap();
                    export
                        .tick(&assets, restored, None, Default::default(), [])
                        .unwrap();
                    for _ in 0..240 {
                        export.frame().unwrap();
                    }
                    export.flush().unwrap();
                    let bytes = std::fs::read(&path).unwrap();
                    assert!(
                        bytes
                            .iter()
                            .copied()
                            .eq(expected.iter().flatten().flat_map(|s| s.to_le_bytes())),
                        "export {id} follow={follow} fall={falling} restore={index}"
                    );
                    assert!(postcard::to_allocvec(restored).unwrap() == before);
                }
            }
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
#[ignore = "requires JP, EU, Gaisen discs and isolated TENCHU_T2_CONFIG; NPC fatal falls, original events and missing-XA fallback"]
fn t1_selected_death_preserves_other_events_and_falls_back() {
    use tenchu_assets::audio::voice::Dialect;
    let (assets, library) = configured_library();
    let mut game = prepared(&assets);
    let campaign = Arc::new(crate::audio::game_bank(&assets, &game).unwrap());
    let mut cases = 0;
    for prefix in ["disc:", "tenchu2-jp:", "tenchu2:"] {
        let bodies: Vec<_> = library
            .bodies
            .iter()
            .filter(|body| {
                body.id.starts_with(prefix)
                    && body.has_moveset()
                    && body.moveset_voice().is_some()
                    && body.id != "disc:0"
                    && body.id != "disc:1"
                    && crate::tenchu2::voices::selected_hero(&body.id).is_none()
            })
            .filter(|body| {
                let voice = body.moveset_voice().unwrap();
                tenchu_audio::voice_clip(
                    &voice.bank,
                    voice.cue(Dialect::Gaisen, 8, true),
                    44100 * 3,
                )
                .is_some()
            })
            .take(3)
            .collect();
        assert_eq!(bodies.len(), 3, "{prefix}");
        for body in bodies {
            for follow in [false, true] {
                game.roster.get_mut(game.player_id).health = 100;
                library
                    .apply_player(&mut game, &selected(&body.id, follow))
                    .unwrap();
                game.roster.get_mut(game.player_id).health = 0;
                let voice = game
                    .mission
                    .moveset_voices
                    .get(&tenchu_core::game::moveset::SELECTED_VOICE)
                    .or_else(|| game.mission.moveset_voices.get(&game.moveset.kind.unwrap()))
                    .unwrap();
                let mut expected = Mixer::new(48000);
                expected.play_from(&voice.bank, voice.cue(Dialect::Gaisen, 8, true), 126, 64);
                let mut frames = vec![[0.0; 2]; 48000 * 4];
                expected.render(&mut frames);
                game.intelligence.voices = vec![game.voice_event(game.player_id, 0x49)];
                assert!(
                    live(&assets, &game) == frames,
                    "NPC fall {} follow={follow}",
                    body.id
                );
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 18);
    for (code, language) in [
        ("en", tenchu_assets::script::Language::English),
        ("ja", tenchu_assets::script::Language::Japanese),
        ("fr", tenchu_assets::script::Language::French),
        ("it", tenchu_assets::script::Language::Italian),
    ] {
        for hero in 0..2 {
            let id = format!("voice:{code}:disc:{hero}");
            game.roster.get_mut(game.player_id).health = 100;
            library
                .apply_player(
                    &mut game,
                    &Settings {
                        voice_model: id.clone(),
                        ..Default::default()
                    },
                )
                .unwrap();
            game.roster.get_mut(game.player_id).health = 0;
            let bank = Arc::new(Bank::load(&assets, 0, hero, language).unwrap());
            for falling in [false, true] {
                game.intelligence.voices =
                    vec![game.voice_event(game.player_id, if falling { 0x49 } else { 8 })];
                let mut mixer = Mixer::new(48000);
                mixer.play_from(&bank, if falling { 0x49 } else { 0x58 }, 126, 64);
                let mut frames = vec![[0.0; 2]; 48000 * 4];
                mixer.render(&mut frames);
                assert!(
                    live(&assets, &game) == frames,
                    "T1 original voice {id} fall={falling}"
                );
            }
        }
    }
    for id in [
        "",
        "disc:1",
        "voice:ja:disc:1",
        "tenchu2-jp:ayame",
        "tenchu2:ayame",
    ] {
        game.roster.get_mut(game.player_id).health = 100;
        library
            .apply_player(
                &mut game,
                &Settings {
                    voice_model: id.into(),
                    ..Default::default()
                },
            )
            .unwrap();
        let npc = *game
            .roster
            .order
            .iter()
            .find(|&&id| id != game.player_id)
            .unwrap();
        for dead in [false, true] {
            game.roster.get_mut(game.player_id).health = if dead { 0 } else { 100 };
            let mut event = game.voice_event(npc, 0x49);
            event.position = game.player().position;
            let mut events = vec![
                game.voice_event(game.player_id, 7),
                event,
                game.voice_event(game.player_id, 0x48),
                game.voice_event(game.player_id, 0x4c),
            ];
            if !dead {
                events.push(game.voice_event(game.player_id, 8));
            }
            game.intelligence.voices = events;
            let extra = [(game.player().position, 0x49).into()];
            let expected = game
                .audio_with_burning(extra, Some(Default::default()))
                .unwrap();
            assert!(expected.iter().all(|e| e.player_death.is_none()));
            let (mut audio, mut output) = playback(&assets, &game);
            output.update();
            audio.tick(&game, None, Default::default(), extra).unwrap();
            let actual: Vec<_> = output.commands.try_iter().collect();
            assert_eq!(actual.len(), expected.len());
            for (actual, expected) in actual.iter().zip(expected) {
                let Command::Effect(actual) = actual else {
                    panic!("replaced unmarked event {id}")
                };
                assert_eq!(actual.sound, expected.sound);
                assert_eq!(actual.combat, expected.combat);
                assert_eq!(actual.player_death, expected.player_death);
                assert!(match (&actual.bank, expected.bank) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, &b),
                    (None, None) => true,
                    _ => false,
                });
            }
        }
    }
    let config = std::path::PathBuf::from(std::env::var_os("TENCHU_T2_CONFIG").unwrap());
    let connected = std::fs::read(&config).unwrap();
    for edition in [Edition::Japan, Edition::Europe] {
        let id = format!("{}ayame", edition.model_prefix());
        for follow in [false, true] {
            game.roster.get_mut(game.player_id).health = 100;
            library
                .apply_player(&mut game, &selected(&id, follow))
                .unwrap();
            game.roster.get_mut(game.player_id).health = 0;
            for falling in [false, true] {
                game.intelligence.voices =
                    vec![game.voice_event(game.player_id, if falling { 0x49 } else { 8 })];
                let saved = crate::savestate::encode(&game).unwrap();
                let restored: Game = crate::savestate::decode(&saved).unwrap();
                std::fs::write(&config, b"{\"entries\":[]}").unwrap();
                let actual = live(&assets, &restored);
                std::fs::write(&config, &connected).unwrap();
                let mut expected = Mixer::new(48000);
                expected.play_from(&campaign, if falling { 0x49 } else { 0x58 }, 126, 64);
                let mut frames = vec![[0.0; 2]; actual.len()];
                expected.render(&mut frames);
                assert!(
                    actual == frames,
                    "campaign fallback {id} follow={follow} fall={falling}"
                );
                assert!(live(&assets, &restored) == from_clip(source_clip(edition, 1, falling)));
            }
        }
    }
    for invalid in 0..3 {
        game.roster.get_mut(game.player_id).health = 100;
        library
            .apply_player(
                &mut game,
                &Settings {
                    voice_model: "disc:1".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        game.roster.get_mut(game.player_id).health = 0;
        let mut voice = (**library
            .voice_in("disc:1", game.mission.scripts.language)
            .unwrap()
            .unwrap())
        .clone();
        let bank = Arc::make_mut(&mut voice.bank);
        match invalid {
            0 => bank.programs.clear(),
            1 => bank.samples.clear(),
            _ => bank.volume = 0,
        }
        Arc::make_mut(&mut game.mission.moveset_voices)
            .insert(tenchu_core::game::moveset::SELECTED_VOICE, Arc::new(voice));
        for falling in [false, true] {
            game.intelligence.voices =
                vec![game.voice_event(game.player_id, if falling { 0x49 } else { 8 })];
            let mut expected = Mixer::new(48000);
            expected.play_from(&campaign, if falling { 0x49 } else { 0x58 }, 126, 64);
            let mut frames = vec![[0.0; 2]; 48000 * 4];
            expected.render(&mut frames);
            assert!(
                live(&assets, &game) == frames,
                "invalid voice {invalid} fall={falling}"
            );
        }
    }
}

#[test]
fn selected_death_clip_uses_one_source_slot_and_preserves_playing_audio() {
    let (sender, receiver) = mpsc::channel();
    let mut playback = Playback::new(48000, receiver);
    sender.send(Command::Bank(bank())).unwrap();
    sender
        .send(Command::Effect(Sound::local(3).into()))
        .unwrap();
    for _ in 0..23 {
        sender
            .send(Command::Effect(
                Sound {
                    id: 3,
                    volume: 0,
                    pan: 64,
                }
                .into(),
            ))
            .unwrap();
    }
    let clip = Arc::new(Clip {
        rate: 37800,
        frames: vec![[4000, -2000]; 37800 * 4],
    });
    let music = Arc::new(Clip {
        rate: 44100,
        frames: vec![[1000, 500]; 4410],
    });
    sender
        .send(Command::Music(Some(music.clone()), true))
        .unwrap();
    sender
        .send(Command::EffectClip(Sound::local(8), clip.clone()))
        .unwrap();
    playback.update();
    let mut expected = Mixer::new(48000);
    expected.music(Some(music.clone()), true);
    expected.replace_effect(clip, 126, 64);
    for _ in 0..500 {
        assert_eq!(playback.mixer.frame(), expected.frame());
    }
    sender
        .send(Command::Pause {
            paused: true,
            music_while_paused: false,
        })
        .unwrap();
    playback.update();
    for _ in 0..100 {
        assert_eq!(playback.mixer.frame(), [0.0; 2]);
    }
    sender
        .send(Command::Pause {
            paused: false,
            music_while_paused: false,
        })
        .unwrap();
    playback.update();
    for _ in 0..500 {
        assert_eq!(playback.mixer.frame(), expected.frame());
    }
    for _ in 0..23 {
        sender
            .send(Command::Effect(
                Sound {
                    id: 3,
                    volume: 0,
                    pan: 64,
                }
                .into(),
            ))
            .unwrap();
    }
    playback.update();
    for _ in 0..500 {
        assert_eq!(playback.mixer.frame(), expected.frame());
    }
    sender
        .send(Command::Effect(
            Sound {
                id: 3,
                volume: 0,
                pan: 64,
            }
            .into(),
        ))
        .unwrap();
    playback.update();
    expected.clear_effects();
    for _ in 0..500 {
        assert_eq!(playback.mixer.frame(), expected.frame());
    }
}

#[test]
#[ignore = "requires JP, EU, Gaisen discs and isolated TENCHU_T2_CONFIG; actual fatal collision through Game.step and live audio"]
fn t1_selected_death_routes_real_fatal_hits_after_restore() {
    use tenchu_core::{
        ids::*,
        math::{Matrix, Position},
    };
    let (assets, library) = configured_library();
    for edition in [Edition::Japan, Edition::Europe] {
        let id = format!("{}ayame", edition.model_prefix());
        for follow in [false, true] {
            let mut game = prepared(&assets);
            library
                .apply_player(&mut game, &selected(&id, follow))
                .unwrap();
            let victim = game.player_id;
            let attacker = *game
                .roster
                .order
                .iter()
                .find(|&&id| {
                    let actor = game.roster.get(id);
                    id != victim
                        && game.mission.characters[actor.definition]
                            .motions
                            .iter()
                            .filter(|m| m.action == MOT_ATTACK)
                            .any(|m| {
                                game.mission
                                    .weapons
                                    .attacks
                                    .iter()
                                    .any(|a| a.clip == m.clip && a.power > 0)
                            })
                })
                .unwrap();
            for actor in game
                .roster
                .actors
                .iter_mut()
                .flatten()
                .filter(|a| a.id != victim)
            {
                actor.attribute |= ATTR_SUSPEND;
            }
            let position = game.player().position;
            let enemy = game.roster.get_mut(attacker);
            enemy.position = position.wrapping_add(Position::new(0, 0, 100));
            enemy.motion.change(
                MOT_ATTACK,
                &game.mission.characters[enemy.definition].motions,
                &game.mission.common_motions,
                &game.mission.clips,
            );
            let player = game.roster.get_mut(victim);
            player.health = 1;
            player.attribute |= ATTR_WEAPON_DRAWN;
            let body = player.parts[0];
            let body_slot = game.scene.models[body].conflict.unwrap();
            let center = game
                .scene
                .world(body)
                .unwrap()
                .transform(game.collision.slots[body_slot].offset);
            let model = game.scene.add(
                Some(0),
                Matrix {
                    translation: center,
                    ..Default::default()
                },
            );
            let hit = game.collision.insert(&mut game.scene, model).unwrap();
            game.collision.slots[hit].owner = Some(tenchu_core::collision::Owner::Actor(attacker));
            game.collision.slots[hit].size = [100; 3];
            game.collision.slots[hit].class = tenchu_core::collision::HIT;
            let saved = crate::savestate::encode(&game).unwrap();
            let mut recorder = crate::rewind::Recorder::default();
            game.capture(&mut recorder).unwrap();
            let cached = recorder.finish().unwrap();
            let mut expected_state = None;
            for mut game in [
                game,
                crate::savestate::decode::<Game>(&saved).unwrap(),
                cached.decode().unwrap(),
            ] {
                game.step(0).unwrap();
                assert_eq!(game.player().health, 0, "{id} follow={follow}");
                assert_eq!(
                    game.intelligence
                        .voices
                        .iter()
                        .filter(|v| v.actor == victim && v.id == 8)
                        .count(),
                    1
                );
                let state = postcard::to_allocvec(&game).unwrap();
                if let Some(expected) = &expected_state {
                    assert!(&state == expected);
                } else {
                    expected_state = Some(state.clone());
                }
                let mut expected = Mixer::new(48000);
                expected.set_bank(Arc::new(crate::audio::game_bank(&assets, &game).unwrap()));
                let mut marked = 0;
                for event in game
                    .audio_with_burning(
                        crate::visuals::death::blood::sounds(&game.effects, None),
                        Some(Default::default()),
                    )
                    .unwrap()
                {
                    let sound = event.sound;
                    if event.player_death.is_some() {
                        assert_eq!(event.player_death, Some(0x58));
                        expected.replace_effect(
                            source_clip(edition, 1, false),
                            sound.volume,
                            sound.pan,
                        );
                        marked += 1;
                    } else if let Some(bank) = event.bank {
                        expected.play_from(&bank, sound.id, sound.volume, sound.pan);
                    } else {
                        expected.play(sound.id, sound.volume, sound.pan);
                    }
                }
                assert_eq!(marked, 1);
                let mut frames = vec![[0.0; 2]; 48000 * 4];
                expected.render(&mut frames);
                game.music.clear();
                let before = postcard::to_allocvec(&game).unwrap();
                assert!(live(&assets, &game) == frames, "{id} follow={follow}");
                assert!(postcard::to_allocvec(&game).unwrap() == before);
            }
        }
    }
}
