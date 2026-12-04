use super::*;
use sha2::{Digest, Sha256};
use tenchu_assets::tenchu2::{BONES, registry::StealthEffect};
use tenchu_core::tenchu2::{
    control::StealthAttack,
    input::{ATTACK, CROUCH},
};

const VARIANTS: [(usize, StealthAttack, i16); 4] = [
    (0, StealthAttack::Left, 20),
    (1, StealthAttack::Falling, 11),
    (2, StealthAttack::Left, 33),
    (2, StealthAttack::Front, 105),
];

fn pair(hero: usize, style: StealthAttack) -> (Session, usize) {
    let (mut session, victim) = fixture(hero);
    start(&mut session, victim, style);
    (session, victim)
}

pub(crate) fn start(session: &mut Session, victim: usize, style: StealthAttack) {
    let player = session.world.player;
    session.world.actors[victim].actor.rotation.y = match style {
        StealthAttack::Left => -1024,
        StealthAttack::Front => 2048,
        StealthAttack::Right => 1024,
        _ => 0,
    };
    if matches!(style, StealthAttack::Drawing | StealthAttack::Crouching) {
        let (index, action) = if style == StealthAttack::Drawing {
            (victim, 0x700)
        } else {
            (player, 0x200)
        };
        session.world.actors[index]
            .actor
            .change_motion(action, Velocity::Stop, &session.assets.resources)
            .unwrap();
    }
    if style == StealthAttack::Falling {
        let actor = &mut session.world.actors[player].actor;
        actor
            .change_motion(0x600, Velocity::Stop, &session.assets.resources)
            .unwrap();
        actor.position.y = -500;
        actor.previous = actor.position;
        actor.terrain.height = 500;
        actor.motion.frame =
            session.assets.resources.clips[&actor.motion.clip.unwrap()].duration / 2 + 1;
    }
    session.world.publish(victim, &session.assets);
    session.world.publish(player, &session.assets);
    session.world.actors[player].actor.pad.update(
        ATTACK
            | if style == StealthAttack::Crouching {
                CROUCH
            } else {
                0
            },
    );
    struct Sink;
    impl tenchu_core::tenchu2::environment::Events for Sink {
        fn emit(&mut self, _: environment::Event, _: &mut Random) -> Result<()> {
            Ok(())
        }
    }
    impl Events for Sink {
        fn emit(&mut self, _: EventSource<'_>, _: Event, _: &mut Random) -> Result<()> {
            Ok(())
        }
    }
    session
        .world
        .control_actor(player, &mut session.assets, &mut Sink)
        .unwrap();
    assert_eq!(
        session
            .world
            .controls
            .stealth
            .as_ref()
            .unwrap_or_else(|| panic!(
                "No source pair for hero {} / {style:?}",
                session.assets.hero
            ))
            .playback
            .style,
        style.index()
    );
}

fn restored(session: &Session) -> Session {
    let (mut restored, _) = fixture(session.assets.hero);
    restored
        .restore_state(&session.capture_state().unwrap())
        .unwrap();
    assert_eq!(restored.world.controls.stealth_heads, [0; 4]);
    restored.world.controls.stealth_heads = session.world.controls.stealth_heads;
    restored
}

fn authored_sound(session: &Session, victim: usize) -> Option<u8> {
    let playback = &session.world.controls.stealth.as_ref()?.playback;
    let event = session
        .assets
        .resources
        .registry
        .stealth_events(playback.hero, playback.style)?
        .get(playback.next)?;
    if event.frame != session.world.actors[victim].actor.motion.frame {
        return None;
    }
    let voice = |index, id| {
        if id >= 16 {
            Some(id)
        } else if let Some(voice) = session.actor_voices.get(&index) {
            voice.as_ref().map(|voice| {
                voice.cue(
                    Dialect::Tenchu2,
                    id,
                    session.world.actors[index].actor.health == 0,
                ) as u8
            })
        } else {
            Some(id | session.world.instances[index].voice << 4)
        }
    };
    match event.effect {
        StealthEffect::VictimVoice(id) => voice(victim, id),
        StealthEffect::AttackerCue(id) if id < 12 => voice(session.world.player, id),
        StealthEffect::AttackerCue(id) => Some(id),
        StealthEffect::Blood { .. } => Some(30),
        _ => None,
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; complete paired execution state hashes recorded from 45f76ef4 before the optional extension"]
fn native_extra_dismemberment_source_states() {
    let expected = [
        "83d6385108a81474b06f7bfe17a7a3a325afcbe27cb5f3766ec0d72e3bba7c2f",
        "0f6eca4f18674c08cc78a37b80e98e6c4009c2a4c117b905e12cac3b4b62815f",
        "f1dbb0f600e6944c1d79f06b5f882799ad8369f4d88a090c1a9cde40a990d359",
        "4b66bd43ee1d4033cb99415ee1e658f6215def24d07790eb6115020b8d4eef26",
        "997389aed9e705f5efca76ecec371e3bde5f7f388ac29f4c784b360f4b69e7f9",
        "23e5b4cb86cfeff483f7ea328f2f542df985f90a74c21506f39df489d240e056",
        "3fcfdd40aba1d8b208d48aa465f3375fff1b14f86bf9c530a0c78254080bb8e0",
        "101001cd9a11eaa2f43b895d7f84fac07ea1cfe3bccf5bc3b5bb7e02d291ea52",
    ];
    for (variant, &(hero, style, _)) in VARIANTS.iter().enumerate() {
        let mut other = [100; 4];
        other[variant] = 0;
        for (enabled, chances) in [
            (false, [0; 4]),
            (true, [0; 4]),
            (false, [100; 4]),
            (true, other),
        ] {
            let (mut session, _) = pair(hero, style);
            session.world.controls.dismemberment.enabled = enabled;
            session.world.controls.stealth_heads = chances;
            let mut source = Sha256::new();
            for _ in 0..240 {
                session.step_world(0, true).unwrap();
                source.update(postcard::to_allocvec(&session.world).unwrap());
            }
            let digest = format!("{:x}", source.finalize());
            assert_eq!(digest, expected[variant * 2 + usize::from(enabled)]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; one-shot authored contact choices, masks, source weapons, finishing and checkpoints on all four extra executions"]
fn native_extra_dismemberment_contacts_and_checkpoints() {
    for (option, &(hero, style, contact)) in VARIANTS.iter().enumerate() {
        for chance in [1, 100] {
            let (mut session, victim) = pair(hero, style);
            session.world.controls.dismemberment.enabled = true;
            session.world.controls.stealth_heads[option] = chance;
            let events = session
                .assets
                .resources
                .registry
                .stealth_events(hero, style.index())
                .unwrap();
            let event = events.iter().find(|e| e.frame == contact).unwrap();
            assert!(if option == 3 {
                event.effect == StealthEffect::AttackerCue(14)
            } else {
                matches!(event.effect, StealthEffect::Blood { joint: 2, .. })
            });
            let mut source = restored(&session);
            source.world.controls.stealth_heads = [0; 4];
            let mut checkpoint = None;
            let mut decisions = 0;
            for _ in 0..240 {
                let before = &session.world.actors[victim].actor;
                if before.motion.frame == contact || before.motion.frame == contact + 1 {
                    checkpoint = Some(restored(&session));
                }
                let decided = before.dismemberment.is_some();
                let source_frame = source.world.actors[victim].actor.motion.frame;
                let cue = authored_sound(&source, victim);
                let sound = session.step_world(0, true).unwrap();
                let original_sound = source.step_world(0, true).unwrap();
                assert_eq!(
                    postcard::to_allocvec(&session.world.controls.stealth).unwrap(),
                    postcard::to_allocvec(&source.world.controls.stealth).unwrap()
                );
                if let Some(cue) = cue {
                    let selected = |sounds: &[Sourced<Sound>]| {
                        sounds
                            .iter()
                            .filter(|s| s.sound.id == cue)
                            .map(|s| (s.sound.id, s.sound.note, s.sound.volume))
                            .collect::<Vec<_>>()
                    };
                    let expected = selected(&original_sound);
                    assert!(
                        !expected.is_empty(),
                        "hero {hero}, {style:?}, frame {source_frame}, cue {cue}: {:?}",
                        original_sound.iter().map(|s| s.sound).collect::<Vec<_>>()
                    );
                    assert_eq!(selected(&sound), expected);
                }
                if let Some(restored) = &mut checkpoint {
                    restored.step_world(0, true).unwrap();
                    assert!(
                        postcard::to_allocvec(&session.world).unwrap()
                            == postcard::to_allocvec(&restored.world).unwrap()
                    );
                }
                let actor = &session.world.actors[victim].actor;
                let original = &source.world.actors[victim].actor;
                if actor.dismemberment.is_some() && !decided {
                    decisions += 1;
                    assert_eq!(actor.motion.frame, contact + 1);
                    let mut expected_random = source.world.random;
                    expected_random.next15();
                    assert_eq!(session.world.random, expected_random);
                    assert_eq!(actor.severed().is_some(), chance == 100);
                }
                let mask = if actor.severed().is_some() {
                    !((1 << 2) | (1 << BONES[13]) | (1 << BONES[14]))
                } else {
                    u32::MAX
                };
                assert_eq!(actor.motion.mask, original.motion.mask & mask);
                for index in [session.world.player, victim] {
                    assert_eq!(
                        session.world.instances[index].rig.weapons,
                        source.world.instances[index].rig.weapons
                    );
                    let player = &session.world.actors[index].actor;
                    let original = &source.world.actors[index].actor;
                    assert_eq!(
                        (
                            player.position,
                            player.rotation,
                            player.motion.action,
                            player.motion.frame,
                            player.motion.loops,
                            player.health,
                            player.target,
                            player.attack.contacts,
                            player.attack.trails
                        ),
                        (
                            original.position,
                            original.rotation,
                            original.motion.action,
                            original.motion.frame,
                            original.motion.loops,
                            original.health,
                            original.target,
                            original.attack.contacts,
                            original.attack.trails
                        )
                    );
                }
            }
            assert_eq!(decisions, 1);
            let actor = &session.world.actors[victim].actor;
            assert!(actor.dismemberment.as_ref().unwrap().pending.is_none());
            if chance == 100 {
                let part = actor.severed().unwrap();
                assert_eq!(part.index, 2);
                assert!(!part.moving);
                assert_eq!(
                    session.world.scene.models[session.world.instances[victim].rig.joints[2]]
                        .parent,
                    Some(0)
                );
                assert_eq!(lowest(&session, victim), -2);
            } else {
                assert!(actor.severed().is_none());
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; unrelated paired executions preserve their complete source world and original rear odds"]
fn native_extra_dismemberment_other_pairs_unchanged() {
    for hero in 0..3 {
        for style in [
            StealthAttack::Falling,
            StealthAttack::Crouching,
            StealthAttack::Front,
            StealthAttack::Back,
            StealthAttack::Right,
            StealthAttack::Left,
        ] {
            if VARIANTS.iter().any(|&(h, s, _)| h == hero && s == style) {
                continue;
            }
            let (mut source, _) = pair(hero, style);
            source.world.controls.dismemberment.enabled = true;
            let mut edited = restored(&source);
            edited.world.controls.stealth_heads = [100; 4];
            for _ in 0..240 {
                source.step_world(0, true).unwrap();
                edited.step_world(0, true).unwrap();
                assert!(
                    postcard::to_allocvec(&source.world).unwrap()
                        == postcard::to_allocvec(&edited.world).unwrap(),
                    "hero {hero}, {style:?}"
                );
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; a finished paired motion cannot sever at an unconsumed event"]
fn native_extra_dismemberment_requires_consumed_event() {
    for (option, &(hero, style, contact)) in VARIANTS.iter().enumerate() {
        let (mut pair, victim) = pair(hero, style);
        pair.world.controls.dismemberment.enabled = true;
        while pair.world.actors[victim].actor.motion.frame < contact {
            pair.step_world(0, true).unwrap();
        }
        for loops in [1, i16::MIN] {
            let mut optional = restored(&pair);
            optional.world.controls.stealth_heads[option] = 100;
            optional.world.actors[victim].actor.motion.loops = loops;
            let mut original = restored(&optional);
            original.world.controls.stealth_heads = [0; 4];
            let next = original
                .world
                .controls
                .stealth
                .as_ref()
                .unwrap()
                .playback
                .next;
            optional.step_world(0, true).unwrap();
            original.step_world(0, true).unwrap();
            assert_eq!(
                original
                    .world
                    .controls
                    .stealth
                    .as_ref()
                    .unwrap()
                    .playback
                    .next,
                next
            );
            assert!(optional.world.actors[victim].actor.dismemberment.is_none());
            assert_eq!(
                postcard::to_allocvec(&optional.world).unwrap(),
                postcard::to_allocvec(&original.world).unwrap()
            );
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; body and imported combat moveset choices retain the host paired clip and its independent head option"]
fn native_extra_dismemberment_uses_paired_identity() {
    let mut library = crate::visuals::appearance::library::Library::default();
    library.load_tenchu2(&sheathing_tests::disc()).unwrap();
    let heroes = [
        "tenchu2-jp:rikimaru",
        "tenchu2-jp:ayamea",
        "tenchu2-jp:tatumaru",
    ];
    for (option, &(hero, style, contact)) in VARIANTS.iter().enumerate() {
        let (mut session, victim) = fixture(hero);
        let settings = crate::settings::Settings {
            player_model: heroes[(hero + 1) % 3].into(),
            model_moveset: true,
            moveset_model: heroes[(hero + 2) % 3].into(),
            ..Default::default()
        };
        session
            .models
            .sync_optional(
                &mut session.world,
                &mut session.assets,
                None,
                &library,
                &Arc::default(),
                &settings,
            )
            .unwrap();
        start(&mut session, victim, style);
        let playback = &session.world.controls.stealth.as_ref().unwrap().playback;
        assert_eq!((playback.hero, playback.style), (hero, style.index()));
        for id in [session.world.player, victim] {
            let actor = &session.world.actors[id].actor;
            assert_eq!(
                actor.motion.clip,
                session
                    .assets
                    .resources
                    .registry
                    .clip(hero as i16, actor.motion.action)
            );
        }
        session.world.controls.dismemberment.enabled = true;
        session.world.controls.stealth_heads[option] = 100;
        let mut other = restored(&session);
        other.world.controls.stealth_heads = [100; 4];
        other.world.controls.stealth_heads[option] = 0;
        for _ in 0..240 {
            session.step_world(0, true).unwrap();
            other.step_world(0, true).unwrap();
            if session.world.actors[victim].actor.motion.frame == contact + 1 {
                assert!(session.world.actors[victim].actor.severed().is_some());
                assert!(other.world.actors[victim].actor.dismemberment.is_none());
            }
        }
        assert!(session.world.actors[victim].actor.severed().is_some());
        assert!(other.world.actors[victim].actor.dismemberment.is_none());
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; authored contact poses for the four requested optional execution variants"]
fn native_extra_dismemberment_source_poses() {
    let directory = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&directory).unwrap();
    for (hero, style, frames) in [
        (0, StealthAttack::Left, &[20][..]),
        (1, StealthAttack::Falling, &[11][..]),
        (2, StealthAttack::Left, &[33][..]),
        (2, StealthAttack::Front, &[103, 105, 107][..]),
    ] {
        let (mut session, victim) = pair(hero, style);
        for _ in 0..180 {
            session.step_world(0, true).unwrap();
            let frame = session.world.actors[victim].actor.motion.frame;
            if frames.contains(&frame) {
                let before = session.capture_state().unwrap();
                let path = directory.join(format!(
                    "source-{hero}-{}-frame{frame}.state",
                    style.index()
                ));
                if path.exists() {
                    assert_eq!(std::fs::read(&path).unwrap(), before);
                } else {
                    std::fs::write(&path, &before).unwrap();
                }
                render::capture_stealth_heads(
                    &session,
                    &directory.join(format!("source-{hero}-{}-frame{frame}.png", style.index())),
                );
                assert_eq!(session.capture_state().unwrap(), before);
            }
            if frame >= *frames.last().unwrap() {
                break;
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; matched optional execution captures without simulation mutation"]
fn native_extra_dismemberment_contact_captures() {
    let directory = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&directory).unwrap();
    for (option, &(hero, style, contact)) in VARIANTS.iter().enumerate() {
        for chance in [0, 100] {
            let (mut session, victim) = pair(hero, style);
            session.world.controls.dismemberment.enabled = true;
            session.world.controls.stealth_heads[option] = chance;
            let mut captures = 0;
            for _ in 0..180 {
                session.step_world(0, true).unwrap();
                let frame = session.world.actors[victim].actor.motion.frame;
                if [contact + 1, contact + 6].contains(&frame) {
                    let before = session.capture_state().unwrap();
                    render::capture_stealth_heads(
                        &session,
                        &directory.join(format!(
                            "head-{hero}-{}-frame{frame}-chance{chance}.png",
                            style.index()
                        )),
                    );
                    assert_eq!(session.capture_state().unwrap(), before);
                    captures += 1;
                }
                if frame >= contact + 6 {
                    break;
                }
            }
            assert_eq!(captures, 2);
        }
    }
}
