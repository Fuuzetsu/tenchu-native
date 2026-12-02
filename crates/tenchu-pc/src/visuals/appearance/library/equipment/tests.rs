use super::*;
use tenchu_core::{
    game::moveset::{SELECTED_VOICE, SELECTED_WEAPON_VOICE},
    ids::*,
};

#[test]
#[ignore = "requires both discs; selected swords draw/stow while their source movesets retain authored equipment"]
fn cross_game_swords_follow_host_draw_state() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    for hero in 0..2 {
        for (selected, blade) in [
            ("disc:129", "weapons/002a"),
            ("tenchu2-jp:tatu2", "tenchu2/weapons/izaA/0"),
            ("tenchu2-jp:tatu2_m", "tenchu2/weapons/izaA/0"),
        ] {
            let source = library.weapon(selected).unwrap().unwrap();
            assert!(matches!(
                source.equipment.as_ref().unwrap().draw,
                Draw::Fixed
            ));
            let mut game = crate::session::Options {
                character: hero,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            game.events = Default::default();
            game.intelligence.ignore_player = true;
            for _ in 0..30 {
                game.step(0).unwrap();
            }
            let settings = Settings {
                weapon_model: selected.into(),
                ..Default::default()
            };
            library.apply_player(&mut game, &settings).unwrap();
            crate::sheathing::configure(
                &mut game,
                &assets,
                tenchu_core::game::sheathing::Settings {
                    enabled: true,
                    ..Default::default()
                },
            )
            .unwrap();
            for (index, drawn) in [true, false, true].into_iter().enumerate() {
                if index > 0 {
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
                assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN != 0, drawn);
                let visible = game.player().weapons[0].as_ref().unwrap();
                let model = &game.mission.weapons.imported_models[&visible.kind];
                assert_eq!(model.source_id == blade, drawn, "{hero} {selected} {drawn}");
                let part = if drawn {
                    13
                } else if selected == "disc:129" {
                    14
                } else {
                    0
                };
                assert_eq!(
                    game.scene.models[visible.model].parent,
                    Some(game.player().parts[part])
                );
                if hero == 0
                    && index < 2
                    && let Some(directory) = std::env::var_os("TENCHU_MODEL_REVIEW")
                {
                    let path = std::path::PathBuf::from(directory);
                    let suffix = if drawn { "" } else { "-stowed" };
                    let state = postcard::to_allocvec(&game).unwrap();
                    crate::sheathing::tests::capture_pose(
                        &game,
                        &path.join(format!("t1-{}{suffix}.png", selected.replace(':', "-"))),
                    );
                    assert!(state == postcard::to_allocvec(&game).unwrap());
                }
            }
            assert!(matches!(
                source.equipment.as_ref().unwrap().draw,
                Draw::Fixed
            ));
        }
    }
    let original = library.weapon("tenchu2-jp:tatumaru").unwrap().unwrap();
    assert!(matches!(
        original.selected_equipment(None).unwrap().draw,
        Draw::Fixed
    ));
    assert!(matches!(
        original.imported_moveset.as_ref().unwrap().equipment.draw,
        Draw::Fixed
    ));
    for id in ["tenchu2-jp:tatu2", "tenchu2-jp:tatu2_m"] {
        let sword = library.weapon(id).unwrap().unwrap();
        for moveset in [original, sword] {
            assert!(matches!(
                sword.selected_equipment(Some(moveset)).unwrap().draw,
                Draw::Fixed
            ));
        }
    }
    let hanbe = library.weapon("disc:129").unwrap().unwrap();
    assert!(matches!(
        hanbe.selected_equipment(Some(hanbe)).unwrap().draw,
        Draw::Fixed
    ));
    let mut base = crate::session::Options::default().load(&assets).unwrap();
    base.events = Default::default();
    base.intelligence.ignore_player = true;
    for _ in 0..30 {
        base.step(0).unwrap();
    }
    let held = |game: &Game| {
        let weapon = game.player().weapons[0].as_ref().unwrap();
        game.scene.models[weapon.model].parent == Some(game.player().parts[13])
    };
    for (moves, skipped) in [
        ("disc:129", false),
        ("tenchu2-jp:tatumaru", false),
        ("tenchu2-jp:tatumaru", true),
    ] {
        let mut original: Game =
            postcard::from_bytes(&postcard::to_allocvec(&base).unwrap()).unwrap();
        let mut settings = Settings {
            model_moveset: true,
            moveset_model: moves.into(),
            ..Default::default()
        };
        library.apply_player(&mut original, &settings).unwrap();
        let mut without_window = (moves == "tenchu2-jp:tatumaru").then(|| {
            let mut game: Game =
                postcard::from_bytes(&postcard::to_allocvec(&original).unwrap()).unwrap();
            let attack = game
                .mission
                .weapons
                .imported_attacks
                .get_mut(&0x40bc)
                .unwrap();
            assert_eq!(attack.holster.take(), Some([5, 31]));
            game
        });
        let mut selected = Vec::new();
        for id in ["disc:129", "tenchu2-jp:tatu2", "tenchu2-jp:tatu2_m"] {
            let mut game: Game =
                postcard::from_bytes(&postcard::to_allocvec(&original).unwrap()).unwrap();
            settings.weapon_model = id.into();
            library.apply_player(&mut game, &settings).unwrap();
            selected.push((id, game));
        }
        let mut states = std::collections::BTreeSet::new();
        let mut clips = std::collections::BTreeSet::new();
        let mut window = std::collections::BTreeMap::new();
        let mut contacts = std::collections::BTreeSet::new();
        for tick in 0..450 {
            let player = original.player();
            let before = (
                player.motion.clip.map(|i| original.mission.clips[i].id),
                player.motion.count,
            );
            let battle = &original.mission.weapons.attacks[player.attack];
            let press = tick == 0
                || player.status == tenchu_core::actor::State::Attack
                    && player.motion.count == battle.combo;
            let input = if tick == 300 && moves == "tenchu2-jp:tatumaru" {
                tenchu_core::input::LEFT | tenchu_core::input::SQUARE
            } else if press {
                tenchu_core::input::SQUARE
            } else {
                0
            };
            let skip = skipped && tick % 3 == 0;
            let cadence = tenchu_core::drawing::Cadence {
                step: if skip {
                    tenchu_core::drawing::Step::Skipped
                } else {
                    tenchu_core::drawing::Step::Normal
                },
                display_swap: !skip,
            };
            original.step_recorded(input, cadence).unwrap();
            states.insert(held(&original));
            let clip = original
                .player()
                .motion
                .clip
                .map(|i| original.mission.clips[i].id);
            clips.insert((original.player().motion.action, clip));
            if before.0 == Some(0x40bc) && clip == before.0 {
                window.insert(before.1, held(&original));
                for (part, &model) in original.player().parts.iter().enumerate() {
                    if let Some(slot) = original.scene.models[model].conflict
                        && original.collision.slots[slot].class == tenchu_core::collision::HIT
                    {
                        contacts.insert(part);
                    }
                }
            }
            if let Some(game) = &mut without_window {
                game.step_recorded(input, cadence).unwrap();
                assert_eq!(
                    game.random, original.random,
                    "tick {tick} skipped {skipped}"
                );
                let actual = game.player();
                let expected = original.player();
                assert_eq!(
                    (
                        actual.position,
                        actual.previous,
                        actual.velocity,
                        actual.rotation,
                        actual.health,
                        actual.attribute,
                        actual.status,
                        actual.attack,
                    ),
                    (
                        expected.position,
                        expected.previous,
                        expected.velocity,
                        expected.rotation,
                        expected.health,
                        expected.attribute,
                        expected.status,
                        expected.attack,
                    ),
                    "tick {tick} skipped {skipped}"
                );
                assert_eq!(
                    postcard::to_allocvec(&actual.motion).unwrap(),
                    postcard::to_allocvec(&expected.motion).unwrap(),
                    "tick {tick} skipped {skipped}"
                );
                assert_eq!(
                    postcard::to_allocvec(&game.collision).unwrap(),
                    postcard::to_allocvec(&original.collision).unwrap(),
                    "tick {tick} skipped {skipped}"
                );
                assert!(!held(game), "source fists without a sword window");
            }
            for (id, game) in &mut selected {
                game.step_recorded(input, cadence).unwrap();
                assert_eq!(held(&original), held(game), "{moves} {id} tick {tick}");
                assert_eq!(game.player().position, original.player().position);
                let actual = &game.player().motion;
                let expected = &original.player().motion;
                assert_eq!(
                    (actual.action, actual.clip, actual.count, actual.loops),
                    (
                        expected.action,
                        expected.clip,
                        expected.count,
                        expected.loops
                    ),
                    "{moves} {id} tick {tick}"
                );
                assert_eq!(
                    postcard::to_allocvec(&actual.pose).unwrap(),
                    postcard::to_allocvec(&expected.pose).unwrap(),
                    "{moves} {id} tick {tick}"
                );
                if moves == "tenchu2-jp:tatumaru" {
                    assert_eq!(game.random, original.random);
                    assert_eq!(
                        postcard::to_allocvec(&game.collision).unwrap(),
                        postcard::to_allocvec(&original.collision).unwrap(),
                        "{moves} {id} tick {tick} skipped {skipped}"
                    );
                }
            }
            if !skipped
                && clip == Some(0x40bc)
                && original.player().motion.count == 12
                && let Some(directory) = std::env::var_os("TENCHU_MODEL_REVIEW")
            {
                let path = std::path::PathBuf::from(directory);
                for (id, game) in std::iter::once(("follow", &original))
                    .chain(selected.iter().map(|(id, game)| (*id, game)))
                {
                    let state = postcard::to_allocvec(game).unwrap();
                    crate::sheathing::tests::capture_pose(
                        game,
                        &path.join(format!(
                            "t1-tatsumaru-left-count12-{}.png",
                            id.replace(':', "-")
                        )),
                    );
                    assert!(state == postcard::to_allocvec(game).unwrap());
                }
            }
        }
        assert_eq!(states, [false, true].into_iter().collect(), "{moves}");
        assert!(
            clips.iter().any(|(action, _)| *action == MOT_ATTACK_SLASH2),
            "{moves}: {clips:x?}"
        );
        if moves == "tenchu2-jp:tatumaru" {
            assert!(clips.contains(&(MOT_ATTACK_LEFT1, Some(0x40bc))));
            for frame in [4, 5, 30, 31] {
                assert_eq!(
                    window.get(&frame),
                    Some(&(5..31).contains(&frame)),
                    "imported clip 0xbc source frame {frame}, skipped {skipped}: {window:?}"
                );
            }
            for (frame, drawn) in window {
                assert_eq!(drawn, (5..31).contains(&frame), "frame {frame}");
            }
            assert!(!contacts.is_empty(), "left attack retains source contacts");
        }
    }
}

#[test]
#[ignore = "requires both discs; independent equipment/voice selection preserves moves, controls and save/rewind resources"]
fn independent_equipment_and_voice_in_gaisen() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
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
        for moves in [
            "",
            "tenchu2-jp:rikimaru",
            "tenchu2-jp:ayame",
            "tenchu2-jp:tatumaru",
        ] {
            let mut settings = Settings {
                model_moveset: !moves.is_empty(),
                moveset_model: moves.into(),
                ..Default::default()
            };
            library.apply_player(&mut game, &settings).unwrap();
            let definition =
                postcard::to_allocvec(&game.mission.characters[game.player().definition]).unwrap();
            let attacks = postcard::to_allocvec(&game.mission.weapons.imported_attacks).unwrap();
            let clip = game.player().motion.clip;
            let controls = game.player().circle_guards(&game.intelligence);
            let health = game.player().health;
            let rng = game.random;
            for selected in [
                "disc:129",
                "tenchu2-jp:kagami",
                "tenchu2-jp:yorojyu",
                "tenchu2-jp:tatu2",
                "disc:1",
            ] {
                settings.weapon_model = selected.into();
                settings.voice_model = "tenchu2-jp:ayame".into();
                assert!(library.apply_player(&mut game, &settings).unwrap());
                assert!(!library.apply_player(&mut game, &settings).unwrap());
                assert_eq!(game.player().motion.clip, clip);
                assert_eq!(game.player().health, health);
                assert_eq!(game.random, rng);
                assert_eq!(game.player().circle_guards(&game.intelligence), controls);
                assert_eq!(controls, !moves.is_empty());
                assert!(
                    definition
                        == postcard::to_allocvec(
                            &game.mission.characters[game.player().definition]
                        )
                        .unwrap()
                );
                assert!(
                    attacks
                        == postcard::to_allocvec(&game.mission.weapons.imported_attacks).unwrap()
                );
                let source = library.weapon(selected).unwrap().unwrap();
                let equipment = source.equipment.as_ref().unwrap();
                assert!(
                    !equipment.attachments.is_empty(),
                    "{selected}: no weapon meshes"
                );
                let actual = game
                    .player_equipment(&Arc::new(game.mission.vram.clone()))
                    .unwrap();
                for a in &actual.attachments {
                    let b = equipment
                        .attachments
                        .iter()
                        .find(|b| b.slot == a.slot)
                        .unwrap();
                    assert_eq!(
                        (a.part, a.slot, a.position, &a.model.id),
                        (b.part, b.slot, b.position, &b.model.id)
                    );
                }
                assert_eq!(actual.attachments.len(), equipment.attachments.len());
                assert!(Arc::ptr_eq(
                    &game.mission.moveset_voices[&SELECTED_VOICE],
                    library.voice(&settings.voice_model).unwrap().unwrap()
                ));
                assert!(Arc::ptr_eq(
                    &game.mission.moveset_voices[&SELECTED_WEAPON_VOICE],
                    source.moveset_voice().unwrap()
                ));
                game.intelligence.voices = vec![
                    game.voice_event(game.player_id, 2),
                    game.voice_event(game.player_id, 9),
                ];
                let sounds = game.audio_with_burning([], None).unwrap();
                assert_eq!(sounds.len(), 2);
                assert!(Arc::ptr_eq(
                    sounds[0].bank.as_ref().unwrap(),
                    &source.moveset_voice().unwrap().bank
                ));
                assert!(Arc::ptr_eq(
                    sounds[1].bank.as_ref().unwrap(),
                    &library.voice(&settings.voice_model).unwrap().unwrap().bank
                ));
                let bytes = postcard::to_allocvec(&game).unwrap();
                let restored: Game = postcard::from_bytes(&bytes).unwrap();
                assert_eq!(restored.moveset.weapon_model, selected);
                assert_eq!(restored.moveset.voice_model, settings.voice_model);
                assert!(
                    restored
                        .audio_with_burning([], None)
                        .unwrap()
                        .iter()
                        .all(|s| s.bank.is_some())
                );
                assert_eq!(
                    game.player().attribute & ATTR_WEAPON_DRAWN,
                    restored.player().attribute & ATTR_WEAPON_DRAWN
                );
            }
            settings.weapon_model.clear();
            settings.voice_model.clear();
            assert!(library.apply_player(&mut game, &settings).unwrap());
            assert!(!game.mission.moveset_voices.contains_key(&SELECTED_VOICE));
            assert!(
                !game
                    .mission
                    .moveset_voices
                    .contains_key(&SELECTED_WEAPON_VOICE)
            );
            assert_eq!(game.player().circle_guards(&game.intelligence), controls);
        }
    }
}
