use super::*;
use crate::tenchu2::native::{Output, Session};
use tenchu_core::tenchu2::world::controls::{Event, EventSource, Events};

mod hanbe;

#[test]
#[ignore = "requires both discs; explicit parked swords preserve native/imported Tatsumaru's fists and temporary sword attacks"]
fn selected_swords_preserve_native_tatsumaru_equipment() {
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = donor(&gaisen).unwrap();
    let held = |session: &Session| {
        let rig = &session.world.instances[session.world.player].rig;
        session.world.scene.models[rig.weapons[0].unwrap()].parent == Some(rig.joints[BONES[13]])
    };
    for moves in ["", "tenchu2-jp:tatumaru"] {
        let mut sessions = Vec::new();
        for id in ["", "disc:129", "tenchu2-jp:tatu2", "tenchu2-jp:tatu2_m"] {
            let mut session = Session::with_options(
                &disc,
                9,
                tenchu_core::tenchu2::world::Options {
                    hero: 2,
                    difficulty: 2,
                    seed: 17,
                    inventory: Default::default(),
                },
                false,
            )
            .unwrap();
            for _ in 0..30 {
                session.step(0).unwrap();
            }
            let settings = Settings {
                model_moveset: !moves.is_empty(),
                moveset_model: moves.into(),
                weapon_model: id.into(),
                ..Default::default()
            };
            session
                .models
                .sync(
                    &mut session.world,
                    &mut session.assets,
                    &mut donor,
                    &library,
                    &Arc::default(),
                    &settings,
                )
                .unwrap();
            crate::tenchu2::native::sheathing_tests::weapon(&mut session, true);
            assert!(session.world.mission.input_allowed());
            sessions.push((id, session));
        }
        let ((_, original), selected) = sessions.split_first_mut().unwrap();
        let mut states = BTreeSet::new();
        let mut clips = BTreeSet::new();
        for tick in 0..450 {
            let player = &original.world.actors[original.world.player].actor;
            let combo = player
                .motion
                .clip
                .and_then(|clip| original.assets.resources.weapons.attack(clip));
            let press = tick == 0
                || player.state == State::Attack
                    && combo.is_some_and(|attack| player.motion.frame == i16::from(attack.combo));
            let input = if tick == 300 {
                ATTACK | tenchu_core::tenchu2::input::LEFT
            } else if press {
                ATTACK
            } else {
                0
            };
            original.step(input).unwrap();
            states.insert(held(original));
            let motion = &original.world.actors[original.world.player].actor.motion;
            clips.insert((motion.action, motion.clip));
            for (id, session) in &mut *selected {
                session.step(input).unwrap();
                assert_eq!(held(original), held(session), "{moves} {id} tick {tick}");
                let actual = &session.world.actors[session.world.player].actor;
                let expected = &original.world.actors[original.world.player].actor;
                assert_eq!(actual.position, expected.position);
                assert_eq!(
                    postcard::to_allocvec(&actual.motion).unwrap(),
                    postcard::to_allocvec(&expected.motion).unwrap()
                );
            }
        }
        assert_eq!(states, [false, true].into_iter().collect(), "{moves}");
        assert!(
            clips.iter().any(|(action, _)| *action == 0x901),
            "{moves}: {clips:x?}"
        );
        assert!(
            clips.iter().any(|(action, _)| *action == 0x90a),
            "{moves}: {clips:x?}"
        );
    }
}

#[test]
#[ignore = "requires both discs; independent native equipment retains attack contacts and separates weapon/voice audio"]
fn independent_equipment_and_voice_in_native_t2() {
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = donor(&gaisen).unwrap();
    let mut session = Session::load(&disc, 9, 1).unwrap();
    for _ in 0..30 {
        session.step(0).unwrap();
    }
    let owner = session.world.player;
    let bodies = Arc::default();
    for moves in ["", "tenchu2-jp:ayame", "disc:0"] {
        let mut settings = Settings {
            model_moveset: !moves.is_empty(),
            moveset_model: moves.into(),
            ..Default::default()
        };
        session
            .models
            .sync(
                &mut session.world,
                &mut session.assets,
                &mut donor,
                &library,
                &bodies,
                &settings,
            )
            .unwrap();
        let actor = &session.world.actors[owner].actor;
        let definition = session
            .assets
            .resources
            .registry
            .actor(actor.definition_kind())
            .unwrap();
        let registrations = postcard::to_allocvec(&definition.motions).unwrap();
        let contacts = session
            .assets
            .resources
            .weapons
            .parts(definition.weapon)
            .filter(|p| p.radius > 0)
            .map(|p| (p.bone, p.radius, p.center, p.trail))
            .collect::<Vec<_>>();
        assert!(!contacts.is_empty());
        let original = actor.kind;
        let rng = session.world.random;
        for selected in [
            "disc:129",
            "tenchu2-jp:kagami",
            "tenchu2-jp:yorojyu",
            "tenchu2-jp:tatu2",
            "disc:1",
            "disc:0:scabbard",
        ] {
            let position = session.world.actors[owner].actor.position;
            let motion = postcard::to_allocvec(&session.world.actors[owner].actor.motion).unwrap();
            settings.weapon_model = selected.into();
            settings.voice_model = "tenchu2-jp:ayame".into();
            assert!(
                session
                    .models
                    .sync(
                        &mut session.world,
                        &mut session.assets,
                        &mut donor,
                        &library,
                        &bodies,
                        &settings
                    )
                    .unwrap()
            );
            assert!(
                !session
                    .models
                    .sync(
                        &mut session.world,
                        &mut session.assets,
                        &mut donor,
                        &library,
                        &bodies,
                        &settings
                    )
                    .unwrap()
            );
            assert_eq!(session.world.random, rng);
            let actor = &session.world.actors[owner].actor;
            assert_eq!(actor.kind, original);
            assert_eq!(actor.position, position);
            assert!(motion == postcard::to_allocvec(&actor.motion).unwrap());

            let definition = session
                .assets
                .resources
                .registry
                .actor(actor.definition_kind())
                .unwrap();
            assert!(registrations == postcard::to_allocvec(&definition.motions).unwrap());
            let current = session
                .assets
                .resources
                .weapons
                .parts(definition.weapon)
                .filter(|p| p.radius > 0)
                .map(|p| (p.bone, p.radius, p.center, p.trail))
                .collect::<Vec<_>>();
            assert_eq!(current, contacts);
            let source = library.weapon(selected).unwrap().unwrap();
            let equipment = source.equipment.as_ref().unwrap();
            assert!(!equipment.attachments.is_empty());
            assert_eq!(
                session.assets.weapon_imports.len(),
                equipment.attachments.len()
            );
            for attachment in &equipment.attachments {
                assert!(
                    session
                        .assets
                        .weapon_imports
                        .values()
                        .any(|m| m.id == attachment.model.id)
                );
            }
            for drawn in [true, false] {
                let actor = &mut session.world.actors[owner].actor;
                actor
                    .set_weapon(
                        &mut session.world.instances[owner].rig,
                        owner,
                        &mut session.world.collision,
                        &session.assets.resources,
                        if drawn {
                            WeaponMode::Draw
                        } else {
                            WeaponMode::Sheathe
                        },
                    )
                    .unwrap();
                assert_eq!(actor.weapon_drawn(), drawn);
                if matches!(selected, "disc:129" | "tenchu2-jp:tatu2") {
                    let rig = &session.world.instances[owner].rig;
                    let part = if drawn {
                        13
                    } else if selected == "disc:129" {
                        14
                    } else {
                        0
                    };
                    assert_eq!(
                        session.world.scene.models[rig.weapons[0].unwrap()].parent,
                        Some(rig.joints[BONES[part]]),
                        "{moves} {selected} {drawn}"
                    );
                }
            }
            let listener = session.world.listener();
            let mut pending = BTreeSet::new();
            let mut output = Output {
                player: owner,
                feedback: &mut session.feedback,
                bank: None,
                voice: session.models.voice.as_ref(),
                death_voice_hero: None,
                weapon_voice: session.models.weapon_voice.as_ref(),
                actor_voices: &session.actor_voices,
                listener,
                requests: Vec::new(),
                wounds: Vec::new(),
                melee_hits: BTreeSet::new(),
                gunshots: Vec::new(),
                music: None,
                pending: &mut pending,
            };
            for cue in [0, 1, 2, 10, 13, 15] {
                output
                    .emit(
                        EventSource {
                            listener,
                            voice: session.world.instances[owner].voice,
                            index: owner,
                            actor: &session.world.actors[owner].actor,
                            rig: &session.world.instances[owner].rig,
                            scene: &mut session.world.scene,
                        },
                        Event::Voice(cue),
                        &mut session.world.random,
                    )
                    .unwrap();
                let (bank, sound) = output.requests.pop().unwrap().source.unwrap();
                let expected = if cue <= 5 {
                    source.moveset_voice().unwrap()
                } else {
                    library.voice(&settings.voice_model).unwrap().unwrap()
                };
                assert!(Arc::ptr_eq(&bank, &expected.bank));
                assert_eq!(
                    i16::from(sound),
                    expected.cue(tenchu_assets::audio::voice::Dialect::Tenchu2, cue, false)
                );
            }
            drop(output);
            if let Some(folder) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                let path = std::path::PathBuf::from(folder);
                std::fs::create_dir_all(&path).unwrap();
                session.world.actors[owner]
                    .actor
                    .set_weapon(
                        &mut session.world.instances[owner].rig,
                        owner,
                        &mut session.world.collision,
                        &session.assets.resources,
                        WeaponMode::Draw,
                    )
                    .unwrap();
                session.world.publish(owner, &session.assets);
                let mut camera =
                    crate::debug::camera::Camera::from_view(session.world.camera.view, 300.0);
                camera.focus(
                    glam::Vec3::from(
                        session.world.actors[owner]
                            .actor
                            .position
                            .to_array()
                            .map(|v| v as f32),
                    ) - glam::Vec3::Y * 1000.0,
                    false,
                );
                session.world.camera.view = camera.source_view();
                let capture = Settings {
                    show_hud: false,
                    graphics: crate::settings::Graphics {
                        fog: false,
                        asset_pack: false,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                crate::tenchu2::native::render::capture(
                    &session,
                    &capture,
                    &path.join(format!(
                        "weapons-{}-{}.png",
                        moves.replace(':', "-"),
                        selected.replace(':', "-")
                    )),
                )
                .unwrap();
            }
        }
        settings.weapon_model.clear();
        settings.voice_model.clear();
        session
            .models
            .sync(
                &mut session.world,
                &mut session.assets,
                &mut donor,
                &library,
                &bodies,
                &settings,
            )
            .unwrap();
        let definition = session
            .assets
            .resources
            .registry
            .actor(session.world.actors[owner].actor.definition_kind())
            .unwrap();
        assert!(registrations == postcard::to_allocvec(&definition.motions).unwrap());
    }
}

#[test]
#[ignore = "requires both discs; native T2 emits localized T1 vocal cues independently of weapon sounds"]
fn native_t2_uses_explicit_english_t1_voices() {
    use tenchu_assets::{
        audio::{
            bank::Bank,
            voice::{Dialect, VoiceSet},
        },
        script::Language,
    };
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = donor(&gaisen).unwrap();
    let mut session = Session::load(&disc, 9, 1).unwrap();
    for _ in 0..30 {
        session.step(0).unwrap();
    }
    let player = session.world.player;
    let expected = VoiceSet::extract(
        &Bank::load(&gaisen, 0, 1, Language::English).unwrap(),
        5,
        Dialect::Gaisen,
    )
    .unwrap();
    for moves in ["", "tenchu2-jp:ayame", "disc:1"] {
        let settings = Settings {
            model_moveset: !moves.is_empty(),
            moveset_model: moves.into(),
            weapon_model: "tenchu2-jp:kagami".into(),
            voice_model: "voice:en:disc:1".into(),
            ..Default::default()
        };
        session
            .models
            .sync(
                &mut session.world,
                &mut session.assets,
                &mut donor,
                &library,
                &Arc::default(),
                &settings,
            )
            .unwrap();
        assert!(
            !session
                .models
                .sync(
                    &mut session.world,
                    &mut session.assets,
                    &mut donor,
                    &library,
                    &Arc::default(),
                    &settings
                )
                .unwrap()
        );
        let checkpoint = session.capture_state().unwrap();
        session.restore_state(&checkpoint).unwrap();
        let listener = session.world.listener();
        let mut pending = BTreeSet::new();
        let mut output = Output {
            player,
            feedback: &mut session.feedback,
            bank: None,
            voice: session.models.voice.as_ref(),
            death_voice_hero: None,
            weapon_voice: session.models.weapon_voice.as_ref(),
            actor_voices: &session.actor_voices,
            listener,
            requests: Vec::new(),
            wounds: Vec::new(),
            melee_hits: BTreeSet::new(),
            gunshots: Vec::new(),
            music: None,
            pending: &mut pending,
        };
        for cue in [0, 1, 2, 6, 10, 13, 14, 15] {
            output
                .emit(
                    EventSource {
                        listener,
                        voice: session.world.instances[player].voice,
                        index: player,
                        actor: &session.world.actors[player].actor,
                        rig: &session.world.instances[player].rig,
                        scene: &mut session.world.scene,
                    },
                    Event::Voice(cue),
                    &mut session.world.random,
                )
                .unwrap();
            let (bank, sound) = output.requests.pop().unwrap().source.unwrap();
            let voice = if cue <= 5 {
                library.voice("tenchu2-jp:kagami").unwrap().unwrap()
            } else {
                &Arc::new(expected.clone())
            };
            let mut original: Bank =
                postcard::from_bytes(&postcard::to_allocvec(&bank).unwrap()).unwrap();
            original.programs.truncate(voice.bank.programs.len());
            original.samples.truncate(voice.bank.samples.len());
            assert!(
                postcard::to_allocvec(&original).unwrap()
                    == postcard::to_allocvec(&voice.bank).unwrap()
            );
            assert_eq!(i16::from(sound), voice.cue(Dialect::Tenchu2, cue, false));
        }
    }
}
