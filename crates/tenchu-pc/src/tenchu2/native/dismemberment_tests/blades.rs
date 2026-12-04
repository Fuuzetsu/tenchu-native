use super::*;
use tenchu_core::tenchu2::control::StealthAttack;

const MOVES: [(usize, StealthAttack, i16); 5] = [
    (2, StealthAttack::Right, 128),
    (0, StealthAttack::Falling, 20),
    (0, StealthAttack::Crouching, 121),
    (1, StealthAttack::Front, 16),
    (1, StealthAttack::Left, 84),
];

#[test]
#[ignore = "requires TENCHU2_DISC; each additional blade execution rolls once at its authored neck cue and restores its detached hierarchy"]
fn native_blade_stealth_heads_follow_each_authored_cut() {
    for (option, &(hero, style, frame)) in MOVES.iter().enumerate() {
        for chance in [0, 100] {
            let (mut session, victim) = fixture(hero);
            session.world.controls.dismemberment.enabled = true;
            session.world.controls.blade_heads[option] = chance;
            variants::start(&mut session, victim, style);
            let mut detached = false;
            let mut restored = false;
            for _ in 0..280 {
                let before = session.world.actors[victim].actor.motion.frame;
                let expected_frame = session
                    .assets
                    .resources
                    .registry
                    .stealth_events(hero, style.index())
                    .unwrap()
                    .iter()
                    .any(|e| {
                        e.frame == frame
                            && matches!(
                                e.effect,
                                tenchu_assets::tenchu2::registry::StealthEffect::Blood {
                                    joint: 2,
                                    ..
                                }
                            )
                    });
                assert!(expected_frame);
                session.step_world(0, true).unwrap();
                if !detached && session.world.actors[victim].actor.severed().is_some() {
                    assert_eq!(before, frame, "{hero}/{style:?}");
                    assert_eq!(chance, 100);
                    detached = true;
                    if let Some(out) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                        let out = std::path::PathBuf::from(out);
                        std::fs::create_dir_all(&out).unwrap();
                        render::capture_stealth_heads(
                            &session,
                            &out.join(format!("blade-{option}.png")),
                        );
                    }
                }
                if detached && !restored {
                    let saved = session.capture_state().unwrap();
                    session.restore_state(&saved).unwrap();
                    assert_eq!(session.world.controls.blade_heads, [0; 5]);
                    session.world.controls.blade_heads[option] = chance;
                    assert_eq!(
                        session.world.actors[victim].actor.severed().unwrap().index,
                        2
                    );
                    restored = true;
                }
            }
            assert_eq!(detached, chance != 0, "{hero}/{style:?}");
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; inactive and unrelated blade sliders preserve every source world byte and RNG"]
fn native_blade_stealth_head_sliders_are_independent() {
    for (option, &(hero, style, _)) in MOVES.iter().enumerate() {
        let (mut source, victim) = fixture(hero);
        source.world.controls.dismemberment.enabled = true;
        variants::start(&mut source, victim, style);
        let (mut changed, _) = fixture(hero);
        changed
            .restore_state(&source.capture_state().unwrap())
            .unwrap();
        changed.world.controls.blade_heads = [100; 5];
        changed.world.controls.blade_heads[option] = 0;
        for _ in 0..280 {
            source.step_world(0, true).unwrap();
            changed.step_world(0, true).unwrap();
            assert_eq!(
                postcard::to_allocvec(&source.world).unwrap(),
                postcard::to_allocvec(&changed.world).unwrap(),
                "{hero}/{style:?}"
            );
        }
    }
}
