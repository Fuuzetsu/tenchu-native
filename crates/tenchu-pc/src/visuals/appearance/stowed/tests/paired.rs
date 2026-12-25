use super::*;
use crate::settings::Settings;
use tenchu_assets::tenchu2::registry::{Registry, StealthEffect};
use tenchu_core::{game::moveset::stealth, input::SQUARE};

fn setup(
    assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    hero: i16,
    style: i16,
) -> (Game, usize) {
    let (mut game, victim) = fixture(
        assets,
        hero,
        match style {
            0 => 1,
            1 => 0,
            _ => 2,
        },
    );
    if style >= 2 {
        let player = game.player();
        let actor = game.roster.get(victim);
        let angle = game
            .math
            .direction(
                player.position.x - actor.position.x,
                player.position.z - actor.position.z,
                actor.rotation[1],
            )
            .unwrap();
        game.roster.get_mut(victim).rotation[1] += angle - if style == 2 { 1024 } else { -1024 };
    }
    (game, victim)
}

fn slots(game: &Game) -> Vec<Option<(i16, usize)>> {
    game.player()
        .weapons
        .iter()
        .map(|slot| slot.as_ref().map(|w| (w.kind, w.model)))
        .collect()
}

fn load() -> (
    tenchu_assets::game::GameAssets<crate::source::DiscSource>,
    library::Library,
) {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = library::Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    (assets, library)
}

fn source_id(library: &library::Library, name: &str) -> String {
    ["tenchu2-jp", "tenchu2-eu"]
        .into_iter()
        .map(|edition| format!("{edition}:{name}"))
        .find(|id| library.get(id).is_some())
        .unwrap()
}

#[test]
#[ignore = "requires both discs; mixed kills retain directional T1 and T2 pairs, default RNG and checkpoint continuation"]
fn mixed_paired_kills_keep_both_games() {
    let (assets, library) = load();
    for hero in 0..2 {
        for style in 0..4 {
            let (mut initial, victim) = setup(&assets, hero, style);
            let mut settings = Settings {
                model_moveset: true,
                moveset_model: source_id(&library, if hero == 0 { "rikimaru" } else { "ayame" }),
                model_stealth_kills: true,
                mix_stealth_kills: true,
                ..Default::default()
            };
            library.apply_player(&mut initial, &settings).unwrap();
            let initial = postcard::to_allocvec(&initial).unwrap();
            let mut choices = [false; 2];
            for seed in 0..8 {
                let mut game: Game = postcard::from_bytes(&initial).unwrap();
                game.random = tenchu_core::random::Random::new(seed);
                let expected = game.random.next15() & 1 != 0;
                game.random = tenchu_core::random::Random::new(seed);
                game.step(SQUARE).unwrap();
                let imported = (MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LEFT)
                    .contains(&game.player().motion.action);
                assert_eq!(
                    imported, expected,
                    "hero {hero}, direction {style}, seed {seed}"
                );
                choices[usize::from(imported)] = true;
                let action = if imported {
                    MOT_ATTACK_IMPORTED_FRONT + style
                } else {
                    MOT_ATTACK_STEALTH_BACK
                        + hero * 3
                        + match style {
                            0 => 1,
                            1 => 0,
                            _ => 2,
                        }
                };
                assert_eq!(game.player().motion.action, action);
                let mut restored: Game =
                    postcard::from_bytes(&postcard::to_allocvec(&game).unwrap()).unwrap();
                for _ in 0..180 {
                    game.step(0).unwrap();
                    restored.step(0).unwrap();
                }
                assert_eq!(game.roster.get(victim).health, 0);
                assert!(game.roster.get(victim).motion.loops < 0);
                assert_eq!(
                    postcard::to_allocvec(&game).unwrap(),
                    postcard::to_allocvec(&restored).unwrap()
                );
            }
            assert_eq!(choices, [true, true]);
            // Without imported motions the mix setting must consume no extra RNG.
            settings.model_stealth_kills = false;
            let mut states = Vec::new();
            for mixed in [false, true] {
                let mut game: Game = postcard::from_bytes(&initial).unwrap();
                settings.mix_stealth_kills = mixed;
                library.apply_player(&mut game, &settings).unwrap();
                game.step(SQUARE).unwrap();
                states.push((game.player().motion.action, game.random));
            }
            assert_eq!(states[0], states[1]);
        }
    }
}

#[test]
#[ignore = "requires both discs; T2 paired source tracks, event frames, weapon slots and complete T1 recovery"]
fn imported_paired_kills_complete_source_sequences() {
    let (assets, library) = load();
    for hero in 0..2 {
        for (source_hero, name) in ["rikimaru", "ayame", "tatumaru"].iter().enumerate() {
            for style in 0..4 {
                let (mut game, victim) = setup(&assets, hero, style);
                let settings = Settings {
                    model_moveset: true,
                    moveset_model: source_id(&library, name),
                    model_stealth_kills: true,
                    ..Default::default()
                };
                library.apply_player(&mut game, &settings).unwrap();
                let source = library
                    .get(&settings.moveset_model)
                    .unwrap()
                    .imported_moveset
                    .as_ref()
                    .unwrap()
                    .stealth
                    .as_ref()
                    .unwrap();
                let events = &source.events[style as usize];
                let before_slots = slots(&game);
                let expected = |action| {
                    source
                        .motions
                        .iter()
                        .find(|m| m.action == action)
                        .unwrap()
                        .clip
                };
                game.step(SQUARE).unwrap();
                assert_eq!(game.player().kind, hero);
                assert_eq!(game.player().mesh_kind, hero);
                assert_eq!(
                    game.player().motion.action,
                    MOT_ATTACK_IMPORTED_FRONT + style,
                    "{hero}/{source_hero}/{style}"
                );
                assert_eq!(
                    game.roster.get(victim).motion.action,
                    MOT_DEAD_IMPORTED_FRONT + style
                );
                for (actor, action) in [
                    (game.player(), MOT_ATTACK_IMPORTED_FRONT + style),
                    (game.roster.get(victim), MOT_DEAD_IMPORTED_FRONT + style),
                ] {
                    assert_eq!(
                        game.mission.clips[actor.motion.clip.unwrap()].id,
                        expected(action)
                    );
                }
                println!(
                    "pair host={hero} source={source_hero} style={style} attacker={} victim={} events={}",
                    game.mission.clips[game.player().motion.clip.unwrap()].duration,
                    game.mission.clips[game.roster.get(victim).motion.clip.unwrap()].duration,
                    events.len()
                );
                let mut observed = Vec::new();
                let mut held = false;
                let mut saw_hold = false;
                let mut frozen = None;
                for _ in 0..600 {
                    let v = game.roster.get(victim);
                    let frame = v.motion.count;
                    let event = (v.motion.loops == 0)
                        .then(|| events.iter().find(|e| e.frame == frame))
                        .flatten();
                    let frozen_pose = v.motion.pose.translation[0];
                    let blood_spawn = event.and_then(|e| match e.effect {
                        StealthEffect::Blood { joint, turn } => {
                            let part = tenchu_assets::tenchu2::BONES
                                .iter()
                                .position(|&b| b == joint)
                                .unwrap();
                            let parent = v.parts[part];
                            let mut velocity =
                                game.math.velocity(v.rotation[1].wrapping_add(turn), 100, 0);
                            velocity[1] += 10;
                            Some((
                                parent,
                                game.scene.world(parent).unwrap().translation,
                                velocity,
                            ))
                        }
                        _ => None,
                    });
                    let mut expected_slots = before_slots.clone();
                    if let Some(event) = event {
                        observed.push(*event);
                        match event.effect {
                            StealthEffect::HoldWeapon => {
                                held = true;
                                saw_hold = true;
                            }
                            StealthEffect::ReleaseWeapon => held = false,
                            _ => (),
                        }
                    }
                    game.step(0).unwrap();
                    assert!(
                        !game.collision.slots[..game.collision.len]
                            .iter()
                            .any(|slot| slot.actor() == Some(game.player_id)
                                && slot.class & tenchu_core::collision::HIT != 0)
                    );
                    if let Some((parent, position, velocity)) = blood_spawn {
                        assert!(game.effects.active_slots().iter().enumerate().any(|(i,e)|
                            game.effects.gore_sources[i] == Some(parent) && matches!(e, Some(tenchu_core::effects::Effect::Blood(b))
                            if b.gore && b.velocity == velocity && b.position == position.wrapping_add(velocity.map(i32::from).into()))),
                            "source blood joint/angle {hero}/{source_hero}/{style} frame{frame}");
                    }
                    for voice in game
                        .intelligence
                        .voices
                        .iter()
                        .filter(|v| v.id & stealth::SOUND_EVENT != 0)
                    {
                        assert!(
                            game.audio_with_burning([], None)
                                .unwrap()
                                .iter()
                                .any(|s| s.sound.id == voice.id & !stealth::SOUND_EVENT
                                    && s.bank.as_ref().is_some_and(|bank| std::sync::Arc::ptr_eq(
                                        bank,
                                        &source.sound.bank
                                    ))),
                            "source common bank {hero}/{source_hero}/{style} frame{frame}"
                        );
                    }
                    if (MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LEFT)
                        .contains(&game.player().motion.action)
                        && held
                    {
                        expected_slots.swap(0, 2);
                    }
                    assert_eq!(
                        slots(&game),
                        expected_slots,
                        "slots {hero}/{source_hero}/{style} frame{frame}"
                    );
                    if let Some(event) = event {
                        match event.effect {
                            StealthEffect::AttackerCue(id) if id >= 12 => assert!(
                                game.intelligence
                                    .voices
                                    .iter()
                                    .any(|v| v.id == stealth::SOUND_EVENT | i16::from(id)),
                                "cue {event:?}"
                            ),
                            StealthEffect::Blood { .. } => assert!(
                                game.intelligence
                                    .voices
                                    .iter()
                                    .any(|v| v.id == stealth::SOUND_EVENT | 30),
                                "blood {event:?}"
                            ),
                            StealthEffect::FreezeRoot => {
                                frozen = Some(frozen_pose);
                                assert_eq!(game.roster.get(victim).motion.mask & 1, 0);
                            }
                            StealthEffect::Finish => {
                                assert!(game.roster.get(victim).motion.loops >= 1)
                            }
                            _ => (),
                        }
                    }
                    if let Some(pose) = frozen {
                        assert_eq!(game.roster.get(victim).motion.pose.translation[0], pose);
                    }
                    if !game.imported_kill_active() {
                        break;
                    }
                }
                assert_eq!(observed, *events, "events {hero}/{source_hero}/{style}");
                assert!(
                    !game.imported_kill_active(),
                    "did not finish {hero}/{source_hero}/{style}"
                );
                assert_eq!(slots(&game), before_slots);
                assert_eq!(saw_hold, source_hero == 2 && style != 0);
                assert_eq!(game.roster.get(victim).health, 0);
                assert_eq!(game.statistics.criticals, 1);
                assert_eq!(
                    game.intelligence.action_halt,
                    tenchu_core::ai::Halt::Running
                );
                assert!(matches!(
                    game.player().status,
                    tenchu_core::actor::State::Normal | tenchu_core::actor::State::Engage
                ));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; authored paired tracks retain 30 Hz events independently of native PAL cadence"]
fn imported_paired_kills_use_authored_tables() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let registry = Registry::load(&disc).unwrap();
    let events = Registry::stealth_events_30hz(&disc).unwrap();
    for styles in &events {
        for pair in &styles[3..] {
            assert!(
                pair.windows(2)
                    .all(|events| events[0].frame < events[1].frame)
            );
        }
    }
    assert_eq!(
        events[2][4]
            .iter()
            .find(|e| e.effect == StealthEffect::HoldWeapon)
            .unwrap()
            .frame,
        41
    );
    assert_eq!(
        events[2][4]
            .iter()
            .find(|e| e.effect == StealthEffect::ReleaseWeapon)
            .unwrap()
            .frame,
        218
    );
    if registry.edition == tenchu_assets::tenchu2::Edition::Japan {
        for (hero, styles) in events.iter().enumerate() {
            for (style, events) in styles.iter().enumerate() {
                assert_eq!(registry.stealth_events(hero, style).unwrap(), events);
            }
        }
    }
}

#[test]
#[ignore = "requires both discs; default/off state and RNG remain identical to the existing ordinary importer"]
fn imported_paired_kills_off_keeps_host_state() {
    let (assets, library) = load();
    for hero in 0..2 {
        for name in ["rikimaru", "ayame", "tatumaru"] {
            for style in 0..3 {
                let (base, _) = fixture(&assets, hero, style);
                let bytes = crate::savestate::encode(&base).unwrap();
                let mut legacy: Game = crate::savestate::decode(&bytes).unwrap();
                let mut off: Game = crate::savestate::decode(&bytes).unwrap();
                let settings = Settings {
                    model_moveset: true,
                    moveset_model: source_id(&library, name),
                    ..Default::default()
                };
                library
                    .get(&settings.moveset_model)
                    .unwrap()
                    .apply_moveset(&mut legacy, settings.model_moveset_options)
                    .unwrap();
                library.apply_player(&mut off, &settings).unwrap();
                // The new custom-audio lookup is presentation metadata; gameplay
                // and RNG must still match the direct importer byte for byte.
                assert!(
                    std::sync::Arc::make_mut(&mut off.mission.moveset_voices)
                        .remove(&tenchu_core::game::moveset::CAMPAIGN_WEAPON_VOICE)
                        .is_some()
                );
                assert_eq!(
                    postcard::to_allocvec(&legacy).unwrap(),
                    postcard::to_allocvec(&off).unwrap()
                );
                for tick in 0..250 {
                    let input = if tick == 0 { SQUARE } else { 0 };
                    legacy.step(input).unwrap();
                    off.step(input).unwrap();
                }
                assert_eq!(
                    postcard::to_allocvec(&legacy).unwrap(),
                    postcard::to_allocvec(&off).unwrap(),
                    "off {hero}/{name}/{style}"
                );
            }
        }
    }
}

#[test]
#[ignore = "requires both discs; held weapon/frozen root save and cached rewind continuation, imports and terrain interruption"]
fn imported_paired_kills_restore_and_interrupt() {
    let (assets, library) = load();
    let pack = Pack::default();
    for (hero, weapon, checkpoint) in [
        (0, "", 60),
        (1, "", 180),
        (0, "disc:0", 60),
        (1, "tatu2", 60),
    ] {
        let (mut game, victim) = setup(&assets, hero, 2);
        let settings = Settings {
            model_moveset: true,
            moveset_model: source_id(&library, "tatumaru"),
            model_stealth_kills: true,
            weapon_model: if weapon == "tatu2" {
                source_id(&library, weapon)
            } else {
                weapon.into()
            },
            ..Default::default()
        };
        library.apply_player(&mut game, &settings).unwrap();
        let original_slots = slots(&game);
        game.step(SQUARE).unwrap();
        for _ in 0..600 {
            if game.roster.get(victim).motion.count >= checkpoint {
                break;
            }
            game.step(0).unwrap();
        }
        assert!(
            game.roster.get(victim).motion.count >= checkpoint,
            "checkpoint {checkpoint} for hero {hero}, weapon {weapon}: attacker {:#x}, victim {:#x}, frame {}",
            game.player().motion.action,
            game.roster.get(victim).motion.action,
            game.roster.get(victim).motion.count
        );
        let bytes = crate::savestate::encode(&game).unwrap();
        let mut save: Game = crate::savestate::decode(&bytes).unwrap();
        let mut recorder = crate::rewind::Recorder::default();
        recorder.begin();
        game.capture(&mut recorder).unwrap();
        let mut rewind: Game = recorder.finish().unwrap().decode().unwrap();
        assert_eq!(
            postcard::to_allocvec(&game).unwrap(),
            postcard::to_allocvec(&rewind).unwrap()
        );
        assert!(game.set_imported_player_kills(None).is_err());
        let mut changed = settings.clone();
        changed.weapon_model = "disc:1".into();
        assert!(library.apply_player(&mut game, &changed).is_err());
        assert_eq!(crate::savestate::encode(&game).unwrap(), bytes);
        let graphics = Graphics::default();
        let models = ["", settings.moveset_model.as_str()].map(|body| {
            Models::build(&game.mission, &pack, &graphics)
                .unwrap()
                .with_player(&game, body, &pack, &pack, &graphics, Some(&library))
                .unwrap()
        });
        let mut history = History::default();
        history.reset(&game);
        for tick in 0..350 {
            game.step(0).unwrap();
            save.step(0).unwrap();
            rewind.step(0).unwrap();
            history.tick(&game);
            if tick % 7 == 0 {
                let before = crate::savestate::encode(&game).unwrap();
                for models in &models {
                    for alpha in [0.0, 0.5, 1.0] {
                        let frame = history.sample(game.tick, alpha);
                        assert!(!parts(&game, models, frame.as_ref()).is_empty());
                    }
                }
                assert_eq!(crate::savestate::encode(&game).unwrap(), before);
            }
            if !game.imported_kill_active() {
                break;
            }
        }
        assert!(!game.imported_kill_active());
        let completed = postcard::to_allocvec(&game).unwrap();
        assert_eq!(completed, postcard::to_allocvec(&save).unwrap());
        assert_eq!(completed, postcard::to_allocvec(&rewind).unwrap());
        assert_eq!(slots(&game), original_slots);
        assert_eq!(game.statistics.criticals, 1);
        assert!(game.set_imported_player_kills(None).unwrap());
        assert!(!game.set_imported_player_kills(None).unwrap());
        // An unequal floor height uses the host interruption; a held blade must be released.
        let mut interrupted: Game = crate::savestate::decode(&bytes).unwrap();
        interrupted.roster.get_mut(victim).position.y -= 100;
        let root = interrupted.roster.get(victim).root_model;
        let position = interrupted.roster.get(victim).position;
        interrupted.scene.set_translation(root, position);
        for _ in 0..10 {
            interrupted.step(0).unwrap();
        }
        assert!(!interrupted.imported_kill_active());
        assert_eq!(slots(&interrupted), original_slots);
        assert_eq!(interrupted.roster.get(victim).motion.action, MOT_DEAD);
        assert_eq!(interrupted.statistics.criticals, 1);
        assert_eq!(
            interrupted.intelligence.action_halt,
            tenchu_core::ai::Halt::Running
        );
        let mut struck: Game = crate::savestate::decode(&bytes).unwrap();
        let health = struck.player().health;
        let body = struck.player().parts[0];
        let body_slot = struck.scene.models[body].conflict.unwrap();
        let center = struck
            .scene
            .world(body)
            .unwrap()
            .transform(struck.collision.slots[body_slot].offset);
        let model = struck.scene.add(
            Some(0),
            Matrix {
                translation: center,
                ..Default::default()
            },
        );
        let hit = struck.collision.insert(&mut struck.scene, model).unwrap();
        struck.collision.slots[hit].owner = Some(tenchu_core::collision::Owner::Actor(victim));
        struck.collision.slots[hit].size = [100; 3];
        struck.collision.slots[hit].class = tenchu_core::collision::HIT;
        struck.step(0).unwrap();
        assert_eq!(struck.player().hit, Some(hit));
        assert_eq!(struck.player().health, health, "host paired damage guard");
        assert_eq!(slots(&struck), original_slots);
        assert!(matches!(
            struck.player().status,
            tenchu_core::actor::State::Normal | tenchu_core::actor::State::Engage
        ));
        struck.collision.remove(&mut struck.scene, model);
        for _ in 0..10 {
            struck.step(0).unwrap();
        }
        assert!(!struck.imported_kill_active());
        assert_eq!(struck.roster.get(victim).motion.action, MOT_DEAD);
        assert_eq!(struck.statistics.criticals, 1);
        // A completed corpse with a reintroduced body slot still runs the host settlement.
        let body = game.roster.get(victim).parts[0];
        let slot = game.collision.insert(&mut game.scene, body).unwrap();
        game.collision.slots[slot].owner = Some(tenchu_core::collision::Owner::Actor(victim));
        game.step(0).unwrap();
        assert!(game.scene.models[body].conflict.is_none());
        assert_eq!(game.roster.get(victim).motion.loops, -1);
        assert_eq!(game.statistics.criticals, 1);
        assert_eq!(slots(&game), original_slots);
    }
}

#[test]
#[ignore = "requires both discs; first-frame player death keeps the host pre-camera/RNG exit"]
fn imported_paired_kills_first_frame_death() {
    let (assets, library) = load();
    for hero in 0..2 {
        let mut observed = Vec::new();
        for enabled in [false, true] {
            let (mut game, victim) = setup(&assets, hero, 2);
            let settings = Settings {
                model_moveset: true,
                moveset_model: source_id(&library, "tatumaru"),
                model_stealth_kills: enabled,
                ..Default::default()
            };
            library.apply_player(&mut game, &settings).unwrap();
            game.step(SQUARE).unwrap();
            assert_eq!(game.player().motion.count, 1);
            let random = game.random;
            game.roster.get_mut(game.player_id).health = 0;
            game.step(0).unwrap();
            assert_eq!(game.player().motion.action, MOT_DEAD);
            assert_ne!(game.camera.mode, tenchu_core::camera::Mode::Critical);
            observed.push(game.random.calls - random.calls);
            if enabled {
                assert_eq!(game.roster.get(victim).motion.action, MOT_DEAD);
                assert!(!game.imported_kill_active());
            }
        }
        assert_eq!(observed[0], observed[1], "host camera RNG {hero}");
    }
}

#[test]
fn imported_paired_kills_setting_defaults_and_presets() {
    let mut settings: Settings = serde_json::from_str("{}").unwrap();
    assert!(!settings.model_stealth_kills);
    assert!(!settings.mix_stealth_kills);
    assert_eq!(settings.enemy_executions.range_percent, 300);
    settings.model_stealth_kills = true;
    settings.mix_stealth_kills = true;
    for preset in [
        0,
        crate::settings::presets::MODERN_HIGH,
        crate::settings::presets::MODERN_ULTRA,
    ] {
        settings.set_visual_preset(preset);
        assert!(settings.model_stealth_kills);
        assert!(settings.mix_stealth_kills);
    }
    let saved: Settings = serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
    assert!(saved.model_stealth_kills);
    let mut restored = Settings::default();
    restored.restore_playback_preferences(&saved);
    assert!(restored.model_stealth_kills);
    assert!(restored.mix_stealth_kills);
    assert!(crate::settings::menu::Item::ModelStealthKills.reset_setting(&mut settings));
    assert!(!settings.model_stealth_kills);
}

#[test]
#[ignore = "requires both discs and TENCHU_MODEL_REVIEW; captures existing/opt-in pairs on original T1 bodies"]
fn imported_paired_kills_capture_comparison() {
    let Some(output) = std::env::var_os("TENCHU_MODEL_REVIEW") else {
        return;
    };
    let output = std::path::PathBuf::from(output);
    std::fs::create_dir_all(&output).unwrap();
    let (assets, library) = load();
    let pack = Pack::default();
    let graphics = Graphics {
        fog: false,
        asset_pack: false,
        ..Default::default()
    };
    for hero in 0..2 {
        for name in ["rikimaru", "ayame", "tatumaru"] {
            for enabled in [false, true] {
                let (mut game, victim) = setup(&assets, hero, 1);
                let settings = Settings {
                    model_moveset: true,
                    moveset_model: source_id(&library, name),
                    model_stealth_kills: enabled,
                    ..Default::default()
                };
                library.apply_player(&mut game, &settings).unwrap();
                let center = Vec3::from(game.player().position.to_array().map(|v| v as f32))
                    + Vec3::new(0.0, -750.0, 0.0);
                let eye = center + Vec3::new(2800.0, -600.0, 3100.0);
                game.step(SQUARE).unwrap();
                for _ in 0..90 {
                    game.step(0).unwrap();
                }
                let before = crate::savestate::encode(&game).unwrap();
                let mut models = Models::build(&game.mission, &pack, &graphics)
                    .unwrap()
                    .with_player(&game, "", &pack, &pack, &graphics, Some(&library))
                    .unwrap();
                let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
                review.configure(graphics.clone());
                review.renderer.bind_models(&mut models);
                let actors = review.renderer.upload(&render_mesh::characters_presented(
                    &game,
                    Some(&models),
                    true,
                    None,
                ));
                let camera =
                    glam::Mat4::perspective_rh(45f32.to_radians(), 1280.0 / 720.0, 10.0, 60000.0)
                        * glam::Mat4::look_at_rh(eye, center, -Vec3::Y);
                let file = format!(
                    "gaisen-hero{hero}-{name}-rear-{}.png",
                    if enabled { "after" } else { "before" }
                );
                review
                    .capture(camera, &[&actors], None, false, &output.join(&file))
                    .unwrap();
                std::fs::write(output.join(file.replace(".png",".json")),serde_json::to_vec_pretty(&serde_json::json!({
                    "fixture":"Isolated T1 rear eligibility; original campaign body; 30 neutral startup ticks, then one attack and 90 neutral ticks",
                    "hero":hero,"settings":settings,"graphics":graphics,"resolution":[1280,720],"eye":eye.to_array(),"target":center.to_array(),"fov":45,
                    "player_action":game.player().motion.action,"player_frame":game.player().motion.count,"victim_action":game.roster.get(victim).motion.action,"victim_frame":game.roster.get(victim).motion.count,
                    "before_semantics":"Option Off reproduces the existing host execution; after enables paired import on the same source/body/fixture"
                })).unwrap()).unwrap();
                assert_eq!(crate::savestate::encode(&game).unwrap(), before);
            }
        }
    }
}

#[test]
#[ignore = "requires both discs; select a paired animation from a different approach on both hosts and both motion sets"]
fn stealth_choice_uses_complete_pairs_and_preserves_eligibility() {
    use tenchu_core::game::executions::StealthChoice::*;
    let (assets, library) = load();
    for hero in 0..2 {
        for imported in [false, true] {
            let settings = Settings {
                model_moveset: imported,
                model_stealth_kills: imported,
                moveset_model: source_id(&library, if hero == 0 { "rikimaru" } else { "ayame" }),
                ..Default::default()
            };
            for (choice, approach, t1, t2) in [
                (Front, 1, 1, 0),
                (Back, 0, 0, 1),
                (Right, 1, 2, 2),
                (Left, 1, 2, 3),
            ] {
                let (mut game, victim) = setup(&assets, hero, approach);
                library.apply_player(&mut game, &settings).unwrap();
                game.combat.stealth_choice = choice;
                let count = game.statistics.criticals;
                game.step(SQUARE).unwrap();
                let (attack, death) = if imported {
                    (MOT_ATTACK_IMPORTED_FRONT + t2, MOT_DEAD_IMPORTED_FRONT + t2)
                } else {
                    (
                        MOT_ATTACK_STEALTH_BACK + hero * 3 + t1,
                        MOT_DEAD_STEALTH_BACK + hero * 3 + t1,
                    )
                };
                assert_eq!(game.player().motion.action, attack);
                assert_eq!(game.roster.get(victim).motion.action, death);
                assert_eq!(game.statistics.criticals, count + 1);
                game.combat.stealth_choice = Approach;
                for _ in 0..200 {
                    game.step(0).unwrap();
                }
                assert!(game.roster.get(victim).motion.loops < 0);
                assert_eq!(game.statistics.criticals, count + 1);
            }
        }
        let (mut game, victim) = setup(&assets, hero, 1);
        game.roster.get_mut(victim).attribute |= ATTR_WEAPON_DRAWN;
        game.combat.stealth_choice = Front;
        game.step(SQUARE).unwrap();
        assert_eq!(game.statistics.criticals, 0);
        assert!(game.roster.get(victim).health > 0);
    }
}

#[test]
#[ignore = "requires both discs"]
fn base_heroes_use_all_seven_imported_pairs_without_replacing_combat() {
    use tenchu_core::game::executions::StealthChoice::*;
    let (assets, library) = load();
    for hero in 0..2 {
        let settings = Settings {
            model_stealth_kills: true,
            ..Default::default()
        };
        let source = library
            .get(&source_id(
                &library,
                if hero == 0 { "rikimaru" } else { "ayame" },
            ))
            .unwrap()
            .imported_moveset
            .as_ref()
            .unwrap()
            .stealth
            .as_ref()
            .unwrap();
        for (style, choice) in [
            Approach, Approach, Approach, Approach, Falling, Crouching, Drawing,
        ]
        .into_iter()
        .enumerate()
        {
            let (mut game, victim) = setup(&assets, hero, (style as i16).min(3));
            let weapons = slots(&game);
            assert!(library.apply_player(&mut game, &settings).unwrap());
            assert!(!library.apply_player(&mut game, &settings).unwrap());
            assert_eq!(game.moveset.kind, None);
            assert_eq!(slots(&game), weapons);
            game.combat.stealth_choice = choice;
            game.step(SQUARE).unwrap();
            for (actor, base) in [
                (game.player(), MOT_ATTACK_IMPORTED_FRONT),
                (game.roster.get(victim), MOT_DEAD_IMPORTED_FRONT),
            ] {
                assert_eq!(actor.motion.action, base + style as i16);
                let clip = source
                    .motions
                    .iter()
                    .find(|m| m.action == actor.motion.action)
                    .unwrap()
                    .clip;
                assert_eq!(game.mission.clips[actor.motion.clip.unwrap()].id, clip);
            }
            assert_eq!(unarmed_kill(&game), style == 6);
            for _ in 0..450 {
                game.step(0).unwrap();
                if !game.imported_kill_active() {
                    break;
                }
            }
            assert!(!game.imported_kill_active());
            assert_eq!(game.statistics.criticals, 1);
            assert_eq!(game.roster.get(victim).health, 0);
            assert!(
                library
                    .apply_player(&mut game, &Settings::default())
                    .unwrap()
            );
        }
    }
}

#[test]
#[ignore = "requires both discs"]
fn imported_paired_kills_follow_crouch_and_leave_unarmed_counters_stowed() {
    use tenchu_core::{game::executions::StealthChoice, input::CIRCLE};
    let (assets, library) = load();
    for hero in 0..2 {
        let settings = Settings {
            model_stealth_kills: true,
            ..Default::default()
        };
        let (mut game, _) = setup(&assets, hero, 1);
        library.apply_player(&mut game, &settings).unwrap();
        for _ in 0..20 {
            game.step(CIRCLE).unwrap();
        }
        game.step(CIRCLE | SQUARE).unwrap();
        assert_eq!(game.player().motion.action, MOT_ATTACK_IMPORTED_FRONT + 5);

        let (mut game, victim) = setup(&assets, hero, 1);
        let position = game.roster.get(victim).position;
        library.apply_player(&mut game, &settings).unwrap();
        crate::sheathing::configure_player(
            &mut game,
            &assets,
            tenchu_core::game::sheathing::Settings {
                enabled: true,
                stay_unarmed: true,
                ..Default::default()
            },
            false,
        )
        .unwrap();
        game.combat.stealth_choice = StealthChoice::Drawing;
        for i in 0..300 {
            game.roster
                .get_mut(game.player_id)
                .sheathing
                .as_mut()
                .unwrap()
                .input(i == 0);
            game.step(0).unwrap();
            if i > 0 && game.player().motion.action == MOT_NORMAL {
                break;
            }
        }
        assert_eq!(game.player().motion.action, MOT_NORMAL);
        assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN, 0);
        game.move_actor(victim, position, 0, true).unwrap();
        game.roster.get_mut(victim).setup_think(0).unwrap();
        game.step(SQUARE).unwrap();
        assert_eq!(game.player().motion.action, MOT_ATTACK_IMPORTED_FRONT + 6);
        for _ in 0..450 {
            assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN, 0);
            game.step(0).unwrap();
        }
        assert!(!game.imported_kill_active());
        assert_eq!(game.statistics.criticals, 1);
    }
}
