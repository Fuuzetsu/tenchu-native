use super::*;
use tenchu_core::tenchu2::{actor::Velocity, ai::Program};

fn held(session: &Session) -> bool {
    let rig = &session.world.instances[session.world.player].rig;
    session.world.scene.models[rig.weapons[0].unwrap()].parent == Some(rig.joints[BONES[13]])
}

#[test]
#[ignore = "requires both discs; Hanbe's imported native T2 attacks retain their four source blade windows"]
fn native_hanbe_blade_windows() {
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = donor(&gaisen).unwrap();
    for hero in 0..3 {
        let mut session = Session::with_options(
            &disc,
            9,
            tenchu_core::tenchu2::world::Options {
                hero,
                difficulty: 2,
                seed: 17,
                inventory: Default::default(),
            },
            false,
        )
        .unwrap();
        let owner = session.world.player;
        for (id, agent) in session.world.actors.iter_mut().enumerate() {
            if id != owner {
                agent.behavior.programs.idle = Program::Disabled;
            }
        }
        for _ in 0..30 {
            session.step(0).unwrap();
        }
        for body in ["", "disc:129"] {
            for weapon in ["", "disc:129", "tenchu2-jp:tatu2"] {
                let settings = Settings {
                    player_model: body.into(),
                    model_moveset: true,
                    moveset_model: "disc:129".into(),
                    weapon_model: weapon.into(),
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
                let initial = session.capture_state().unwrap();
                for (action, start, end) in [
                    (0x900, 6, 42),
                    (0x901, 1, 52),
                    (0x907, 16, 52),
                    (0x90a, 13, 43),
                ] {
                    session.restore_state(&initial).unwrap();
                    let actor = &mut session.world.actors[owner].actor;
                    actor
                        .change_motion(action, Velocity::Stop, &session.assets.resources)
                        .unwrap();
                    assert!(actor.imported_attack().is_some());
                    assert!(!held(&session));
                    let mut expected = false;
                    let mut seen = BTreeSet::new();
                    for tick in 0..100 {
                        let motion = &session.world.actors[owner].actor.motion;
                        let frame = motion.frame;
                        if motion.action != action {
                            break;
                        }
                        if frame == start {
                            expected = true;
                        }
                        if frame == end {
                            expected = false;
                        }
                        session.step(0).unwrap();
                        seen.insert(held(&session));
                        if hero == 0
                            && weapon.is_empty()
                            && action == 0x900
                            && frame == 6
                            && let Some(directory) = std::env::var_os("TENCHU_HANBE_REVIEW")
                        {
                            let directory = std::path::PathBuf::from(directory);
                            std::fs::create_dir_all(&directory).unwrap();
                            super::super::sheathing::capture(
                                &session,
                                &donor,
                                &directory.join(format!(
                                    "hanbe-{}.png",
                                    if body.is_empty() {
                                        "native"
                                    } else {
                                        "imported"
                                    }
                                )),
                            );
                        }
                        assert_eq!(
                            held(&session),
                            expected,
                            "hero {hero} body {body} weapon {weapon} action {action:x} frame {frame} tick {tick}"
                        );
                    }
                    assert_eq!(seen, [false, true].into_iter().collect());
                    assert!(!held(&session));
                }
            }
        }
    }
}

#[test]
#[ignore = "requires both discs; imported temporary blades preserve frozen frames, mid-attack checkpoints and real damage interruption"]
fn native_imported_blades_freeze_save_and_damage() {
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = donor(&gaisen).unwrap();
    for hero in 0..3 {
        for (moves, weapon, action, start, end) in [
            ("disc:129", "", 0x900, 6, 42),
            ("disc:129", "tenchu2-jp:tatu2", 0x90a, 13, 43),
            ("tenchu2-jp:tatumaru", "disc:129", 0x90a, 5, 31),
        ] {
            let (mut session, guard) = crate::tenchu2::native::dismemberment_tests::fixture(hero);
            let owner = session.world.player;
            session
                .models
                .sync(
                    &mut session.world,
                    &mut session.assets,
                    &mut donor,
                    &library,
                    &Arc::default(),
                    &Settings {
                        model_moveset: true,
                        moveset_model: moves.into(),
                        weapon_model: weapon.into(),
                        ..Default::default()
                    },
                )
                .unwrap();
            crate::tenchu2::native::sheathing_tests::weapon(&mut session, true);
            session.world.actors[owner]
                .actor
                .change_motion(action, Velocity::Stop, &session.assets.resources)
                .unwrap();
            while session.world.actors[owner].actor.motion.frame < start {
                session.step(0).unwrap();
            }
            assert!(!held(&session));
            session.world.actors[owner].actor.motion.loops = -4;
            let voice = session.models.weapon_voice.as_ref().unwrap();
            let bank = voice.bank.clone();
            let cue = voice.cue(tenchu_assets::audio::voice::Dialect::Tenchu2, 0, false);
            let mut sounds = 0;
            for tick in 0..4 {
                sounds += session
                    .step(0)
                    .unwrap()
                    .iter()
                    .filter(|s| {
                        i16::from(s.sound.id) == cue
                            && s.bank.as_ref().is_some_and(|b| Arc::ptr_eq(b, &bank))
                    })
                    .count();
                assert!(held(&session), "{hero} {moves} {weapon} frozen tick {tick}");
                assert_eq!(
                    session.world.actors[owner].actor.motion.frame,
                    start + i16::from(tick == 3)
                );
            }
            assert_eq!(sounds, 1, "{hero} {moves} {weapon}");
            let saved = session.capture_state().unwrap();
            let mut ticks = 0;
            while session.world.actors[owner].actor.motion.action == action
                && session.world.actors[owner].actor.motion.frame <= end
            {
                session.step(0).unwrap();
                ticks += 1;
                assert!(ticks < 150);
            }
            assert!(!held(&session), "{hero} {moves} {weapon}: recovery");
            let continued = session.capture_state().unwrap();
            session.restore_state(&saved).unwrap();
            assert!(held(&session));
            for _ in 0..ticks {
                session.step(0).unwrap();
            }
            assert_eq!(session.capture_state().unwrap(), continued);

            session.restore_state(&saved).unwrap();
            let actor = &mut session.world.actors[guard].actor;
            actor
                .set_weapon(
                    &mut session.world.instances[guard].rig,
                    guard,
                    &mut session.world.collision,
                    &session.assets.resources,
                    WeaponMode::Draw,
                )
                .unwrap();
            actor
                .change_motion(0x900, Velocity::Stop, &session.assets.resources)
                .unwrap();
            actor.flags |= 2;
            actor.attack.index = session
                .assets
                .resources
                .weapons
                .attacks
                .iter()
                .position(|a| Some(a.clip) == actor.motion.clip);
            session.world.publish(guard, &session.assets);
            session.world.finish_tick(&session.assets, 6).unwrap();
            let hit = session
                .world
                .collision
                .slots()
                .iter()
                .position(|s| s.owner == Some(guard) && s.flags & 0x4000 != 0)
                .unwrap();
            let actor = &mut session.world.actors[owner].actor;
            let health = actor.health;
            actor.flags |= tenchu_core::tenchu2::physics::HIT;
            actor.hit = Some(hit);
            session
                .world
                .control_actor(
                    owner,
                    &mut session.assets,
                    &mut crate::tenchu2::native::bleeding_tests::Recorded::default(),
                )
                .unwrap();
            assert!(session.world.actors[owner].actor.health < health);
            assert!(
                !held(&session),
                "{hero} {moves} {weapon}: blade remains drawn after damage"
            );
            assert_eq!(session.world.actors[owner].actor.flags & 0x200000, 0);
        }
    }
}

#[test]
#[ignore = "requires both discs; legacy Hanbe checkpoints hydrate only absent blade metadata without changing the restored pose"]
fn native_hanbe_legacy_checkpoint_keeps_live_state() {
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load(&gaisen).unwrap();
    let mut donor = donor(&gaisen).unwrap();
    let (mut session, _) = crate::tenchu2::native::dismemberment_tests::fixture(0);
    let owner = session.world.player;
    let settings = Settings {
        model_moveset: true,
        moveset_model: "disc:129".into(),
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
    let actor = &mut session.world.actors[owner].actor;
    actor
        .change_motion(0x900, Velocity::Stop, &session.assets.resources)
        .unwrap();
    actor.motion.frame = 5;
    let definition = actor.definition_kind();
    let authored = session
        .assets
        .resources
        .registry
        .clip(definition, 0x901)
        .unwrap();
    let imported = actor.moveset.as_mut().unwrap();
    for attack in imported.attacks.values_mut() {
        attack.holster = None;
    }
    imported.attacks.get_mut(&authored).unwrap().holster = Some([2, 51]);
    let legacy = session.capture_state().unwrap();
    for frame in [5, 20] {
        session.restore_state(&legacy).unwrap();
        session.world.actors[owner].actor.motion.frame = frame;
        if frame == 20 {
            session.world.actors[owner].actor.motion.loops = -3;
        }
        session
            .restore_state(&session.capture_state().unwrap())
            .unwrap();
        assert!(!session.models.holsters_checked);
        let motion = postcard::to_allocvec(&session.world.actors[owner].actor.motion).unwrap();
        let rig = postcard::to_allocvec(&session.world.instances[owner].rig).unwrap();
        let random = session.world.random;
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
        assert_eq!(
            postcard::to_allocvec(&session.world.actors[owner].actor.motion).unwrap(),
            motion
        );
        assert_eq!(
            postcard::to_allocvec(&session.world.instances[owner].rig).unwrap(),
            rig
        );
        assert_eq!(session.world.random, random);
        let actor = &session.world.actors[owner].actor;
        for (action, window) in [
            (0x900, [6, 42]),
            (0x901, [2, 51]),
            (0x907, [16, 52]),
            (0x90a, [13, 43]),
        ] {
            let clip = session
                .assets
                .resources
                .registry
                .clip(definition, action)
                .unwrap();
            assert_eq!(
                actor.moveset.as_ref().unwrap().attacks[&clip].holster,
                Some(window)
            );
        }
        let hydrated = session.capture_state().unwrap();
        assert!(session.models.holsters_checked);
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
        assert_eq!(session.capture_state().unwrap(), hydrated);
        assert!(!held(&session));
        session.step(0).unwrap();
        assert!(!held(&session));
        session.step(0).unwrap();
        assert_eq!(held(&session), frame == 5);
        if frame == 20 {
            assert_eq!(session.world.actors[owner].actor.motion.frame, 20);
        }
    }
}
