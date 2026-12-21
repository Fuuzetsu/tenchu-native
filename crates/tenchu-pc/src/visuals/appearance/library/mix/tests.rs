use super::*;
use crate::settings::{Settings, mix::Preset, styles};
use tenchu_core::{
    game::Game,
    ids::*,
    input::{DOWN, LEFT, RIGHT, SQUARE},
};

fn clip(game: &Game, action: i16) -> i16 {
    game.mission.characters[game.player().definition]
        .motions
        .iter()
        .find(|r| r.action == action)
        .unwrap()
        .clip
}

#[test]
#[ignore = "requires T1 and JP T2 discs"]
fn mixed_style_gaisen_uses_source_tracks_and_plays_both_combo_directions() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut settings = Settings::default();
    let t1 = "disc:0";
    let t2 = "tenchu2-jp:rikimaru";
    let mut preset = Preset {
        name: "Alternating".into(),
        base: t1.into(),
        ..Default::default()
    };
    for action in [
        MOT_ENGAGE_STANCE,
        MOT_ATTACK,
        MOT_ATTACK_SLASH2,
        MOT_ATTACK_SLASH3,
        MOT_ATTACK_LEFT1,
        MOT_ATTACK_LEFT2_RIGHT,
        MOT_ATTACK_DIVE,
        MOT_ATTACK_DIVE_LAND,
    ] {
        preset.moves.insert(action, t2.into());
    }
    preset.moves.insert(MOT_ATTACK_LUNGE_BACK, t1.into());
    preset.moves.insert(MOT_ATTACK_LUNGE, t1.into());
    preset.moves.insert(MOT_ATTACK_LEFT2, "disc:1".into());
    settings.save_style(preset);
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    game.events = Default::default();
    for _ in 0..30 {
        game.step(0).unwrap();
    }
    let original = game.player().definition;
    assert!(library.apply_player(&mut game, &settings).unwrap());
    assert_eq!(clip(&game, MOT_ENGAGE_STANCE), 0x3042);
    assert_eq!(clip(&game, MOT_ATTACK_LUNGE), 0xb5);
    assert_eq!(clip(&game, MOT_ATTACK_LUNGE_BACK), 0xb8);
    assert_eq!(clip(&game, MOT_ATTACK_SLASH3), 0x3068);
    assert!(!game.combat.back_special);
    for (input, attack, frame, follow, end) in [
        (LEFT, 0x306b, 17, RIGHT, 0x306c),
        (LEFT, 0x306b, 17, LEFT, 0xd5),
        (RIGHT, 0xb0, 16, LEFT, 0xb1),
        (0, 0x3066, 10, 0, 0x3067),
        (DOWN, 0xb8, 0, 0, 0),
    ] {
        game.step(input | SQUARE).unwrap();
        let current = |game: &Game| game.mission.clips[game.player().motion.clip.unwrap()].id;
        assert_eq!(
            current(&game),
            attack,
            "action {:x}",
            game.player().motion.action
        );
        for _ in 0..100 {
            assert!(!library.apply_player(&mut game, &settings).unwrap());
            if game.player().motion.count == frame && frame > 0 {
                game.step(follow | SQUARE).unwrap();
                assert_eq!(current(&game), end);
                break;
            }
            game.step(0).unwrap();
        }
        if frame > 0 {
            assert_eq!(current(&game), end);
        }
        for _ in 0..90 {
            game.step(0).unwrap();
        }
    }
    game.step(tenchu_core::input::CROSS).unwrap();
    for _ in 0..60 {
        game.step(SQUARE).unwrap();
        if game.player().motion.action == MOT_ATTACK_DIVE {
            break;
        }
    }
    assert_eq!(game.player().motion.action, MOT_ATTACK_DIVE);
    assert_eq!(clip(&game, MOT_ATTACK_DIVE), 0x306f);
    let mut landed = false;
    for _ in 0..90 {
        game.step(0).unwrap();
        landed |= game.player().motion.action == MOT_ATTACK_DIVE_LAND;
    }
    assert!(landed && styles::gaisen_ready(&game));
    let mut updated = settings.mixed_styles[0].clone();
    updated.moves.insert(MOT_ATTACK_SLASH2, t1.into());
    updated.moves.insert(MOT_ATTACK_LUNGE_BACK, t2.into());
    settings.save_style(updated);
    assert!(library.apply_player(&mut game, &settings).unwrap());
    assert_eq!(clip(&game, MOT_ATTACK_SLASH2), 0xae);
    let start = game.player().rotation[1];
    game.step(DOWN | SQUARE).unwrap();
    assert_eq!(game.player().motion.action, MOT_ATTACK_LUNGE_BACK);
    for _ in 0..85 {
        game.step(0).unwrap();
    }
    assert_eq!(game.player().rotation[1].wrapping_sub(start) & 4095, 2048);
    settings.combat_styles = [Some(settings.moveset_model.clone()), Some(t1.into()), None];
    styles::switch_gaisen(&mut game, &mut settings, &library).unwrap();
    assert_eq!(clip(&game, MOT_ATTACK), 0xad);
    styles::switch_gaisen(&mut game, &mut settings, &library).unwrap();
    assert_eq!(clip(&game, MOT_ATTACK), 0x3066);
    settings.model_moveset = false;
    library.apply_player(&mut game, &settings).unwrap();
    assert_eq!(game.player().definition, original);
    assert_eq!(clip(&game, MOT_ATTACK), 0xad);
}

#[test]
#[ignore = "requires T1, JP T2 and an Xbox or PS2 resource disc"]
fn mixed_style_resource_disc_strike_into_t2_follow_up_on_t1_base() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    game.events = Default::default();
    for _ in 0..30 {
        game.step(0).unwrap();
    }
    let mut settings = Settings::default();
    let third = &library.extra_movesets[0];
    settings.save_style(Preset {
        name: "Three games".into(),
        base: "disc:0".into(),
        moves: [
            (MOT_ATTACK, third.id.clone()),
            (MOT_ATTACK_SLASH2, "tenchu2-jp:rikimaru".into()),
        ]
        .into(),
        ..Default::default()
    });
    library.apply_player(&mut game, &settings).unwrap();
    let start = clip(&game, MOT_ATTACK);
    let [frame, _] = game.mission.weapons.imported_attacks[&start]
        .combo_window
        .unwrap();
    game.step(SQUARE).unwrap();
    for _ in 0..90 {
        if game.player().motion.count == frame {
            game.step(SQUARE).unwrap();
            break;
        }
        game.step(0).unwrap();
    }
    let motion = &game.player().motion;
    assert_eq!(game.mission.clips[motion.clip.unwrap()].id, 0x3067);
    assert_eq!(clip(&game, MOT_ATTACK_SLASH3), 0xaf);
}

#[test]
#[ignore = "requires T1 and JP T2 discs"]
fn mixed_style_gaisen_stance_preserves_rikimaru_attack_turns() {
    use tenchu_core::input::{CIRCLE, UP};
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let run = |stance: &str| {
        let mut game = crate::session::Options::default().load(&assets).unwrap();
        game.events = Default::default();
        for _ in 0..30 {
            game.step(0).unwrap();
        }
        let mut settings = Settings::default();
        settings.model_moveset_options.no_idle_taunts = true;
        settings.save_style(Preset {
            name: "Rikimaru".into(),
            base: "disc:0".into(),
            moves: [
                (MOT_ENGAGE_STANCE, stance.into()),
                (MOT_ATTACK_LEFT1, "tenchu2-jp:rikimaru".into()),
                (MOT_ATTACK_LUNGE_BACK, "disc:0".into()),
                (MOT_ATTACK_LUNGE, "disc:0".into()),
            ]
            .into(),
            ..Default::default()
        });
        library.apply_player(&mut game, &settings).unwrap();
        let mut results = Vec::new();
        let idle = game.player().motion.clip.unwrap();
        let stance_yaw = game.mission.clips[idle].bones[0][0].value[1];
        for (inputs, action) in [
            (&[CIRCLE | SQUARE][..], MOT_ATTACK_CROUCH),
            (&[RIGHT | SQUARE], MOT_ATTACK_RIGHT2_LEFT),
            (&[DOWN | SQUARE], MOT_ATTACK_LUNGE_BACK),
            (&[UP, 0, UP, SQUARE], MOT_ATTACK_LUNGE),
            (&[LEFT | SQUARE], MOT_ATTACK_LEFT1),
        ] {
            let initial = game.player().rotation[1];
            for &buttons in inputs {
                game.step(buttons).unwrap();
            }
            if action == MOT_ATTACK_RIGHT2_LEFT {
                assert_eq!(game.player().motion.action, MOT_ATTACK_RIGHT1);
                for _ in 0..40 {
                    if game.player().motion.count == 16 {
                        break;
                    }
                    game.step(0).unwrap();
                }
                game.step(LEFT | SQUARE).unwrap();
                game = postcard::from_bytes(&postcard::to_allocvec(&game).unwrap()).unwrap();
            }
            assert_eq!(game.player().motion.action, action);
            for _ in 0..80 {
                game.step(0).unwrap();
            }
            assert_eq!(game.player().motion.action, MOT_ENGAGE_STANCE);
            let turn = game.player().rotation[1].wrapping_sub(initial);
            let camera = &game.camera;
            let heading = game
                .math
                .vector_rotation(camera.position, camera.reference)
                .unwrap()[1];
            results.push((turn, heading));
        }
        (stance_yaw, results)
    };
    let (t1, original) = run("disc:0");
    let (t2, mixed) = run("tenchu2-jp:rikimaru");
    assert_ne!(t1, t2);
    assert_eq!(mixed, original);
}

#[test]
#[ignore = "requires TENCHU_DISC; switch between both Onikage styles with localized voices"]
fn onikage_moveset_selection_keeps_the_alternate_advance() {
    use crate::settings::edit::Preference;
    use std::sync::Arc;

    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load_gaisen(&assets).unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    game.events = Default::default();
    for _ in 0..30 {
        game.step(0).unwrap();
    }
    let mut settings = Settings::default();
    for (language, _, _) in super::super::voices::LANGUAGES {
        game.mission.scripts.language = language;
        let voice = library.voice_in("disc:135", language).unwrap().unwrap();
        for (id, expected) in [("disc:135", 109), ("style:gaisen-onikage-8a", 93)] {
            Preference::MovesetModel(id.into()).apply(&mut settings);
            assert!(library.apply_player(&mut game, &settings).unwrap());
            let body = library.style(id).unwrap();
            assert_eq!(
                library.pick_move(body, MOT_CHASE).unwrap().clip.id,
                expected
            );
            assert_eq!(clip(&game, MOT_CHASE), expected);
            let kind = game.moveset.kind.unwrap();
            assert!(Arc::ptr_eq(&game.mission.moveset_voices[&kind], voice));
            settings = serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
            settings.validate();
            assert_eq!(settings.moveset_id(), Some(id));
            assert!(!library.apply_player(&mut game, &settings).unwrap());
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC and TENCHU2_DISC"]
fn sheath_and_body_transitions_are_independent() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    game.events = Default::default();
    game.step(0).unwrap();
    let original = game.player().definition;
    let settings = Settings {
        player_model: "tenchu2-jp:ayame".into(),
        model_transitions: true,
        weapon_model: "disc:0:scabbard".into(),
        ..Default::default()
    };
    assert!(library.apply_player(&mut game, &settings).unwrap());
    assert_eq!(game.player().definition, original);
    assert_eq!(game.moveset.kind, None);
    assert!(!library.apply_player(&mut game, &settings).unwrap());
    for action in [MOT_STATE_DRAW, MOT_STATE_SHEATHE] {
        let id = library
            .pick_move(library.get(&settings.player_model).unwrap(), action)
            .unwrap()
            .clip
            .id;
        assert!(
            game.mission
                .weapons
                .imported_weapon_frames
                .contains_key(&id)
        );
        assert!(game.mission.clips.iter().any(|c| c.id == id));
    }
    let sheath = game.player().weapons[4].as_ref().unwrap();
    let model = &game.mission.weapons.imported_models[&sheath.kind];
    assert_eq!(model.geometry[0].faces.len(), 15);
    assert!(
        library
            .apply_player(&mut game, &Default::default())
            .unwrap()
    );
    assert!(game.player().weapons[4].is_none());
    assert!(game.moveset.matches(None, Default::default()));
}
