use super::*;
use tenchu_core::tenchu2::{input::ATTACK, physics};

fn start(session: &mut Session) {
    let player = session.world.player;
    session.world.actors[player].actor.pad.update(ATTACK);
    session
        .world
        .control_actor(
            player,
            &mut session.assets,
            &mut bleeding_tests::Recorded::default(),
        )
        .unwrap();
}

fn paired(session: &Session) -> bool {
    (0x920..=0x926).contains(
        &session.world.actors[session.world.player]
            .actor
            .motion
            .action,
    )
}

#[test]
#[ignore = "requires TENCHU2_DISC; bounded slope entry retains source vulnerability, water and large-height rejection"]
fn native_stealth_terrain_entry_is_bounded_and_optional() {
    for hero in 0..3 {
        let (mut session, victim) = dismemberment_tests::fixture(hero);
        let initial = session.world.clone();
        for height in [-501i32, -500, -250, 0, 250, 500, 501] {
            for enabled in [false, true] {
                session.world = initial.clone();
                session.world.controls.stealth_terrain = enabled;
                let target = &mut session.world.actors[victim].actor;
                target.position.y = height;
                target.terrain.floor = Some(height);
                start(&mut session);
                assert_eq!(
                    paired(&session),
                    height == 0 || enabled && height.abs() <= 500,
                    "hero={hero} height={height} enabled={enabled}"
                );
                if paired(&session) {
                    assert_eq!(
                        session.world.actors[session.world.player].actor.position.y,
                        session.world.actors[victim].actor.position.y
                    );
                }
            }
        }
        for flag in [physics::IN_WATER, physics::FALLING] {
            let (mut session, victim) = dismemberment_tests::fixture(hero);
            session.world.controls.stealth_terrain = true;
            session.world.actors[victim].actor.position.y = 250;
            session.world.actors[victim].actor.terrain.floor = Some(250);
            session.world.actors[victim].actor.flags |= flag;
            start(&mut session);
            assert!(!paired(&session), "relaxation admitted an invalid victim");
        }
    }
}

fn slope(session: &mut Session) {
    let node = &mut session.world.terrain.cells[0].nodes[0];
    node.y = -600;
    node.dy = 1200;
    node.attributes = 0xc000;
    session.assets.level.collision = session.world.terrain.clone();
}

fn obstruction(session: &mut Session) {
    session.world.terrain.cells[0].nodes[0].bounds[2] = 20;
    session.assets.level.collision = session.world.terrain.clone();
}

fn ledge(session: &mut Session) {
    let mut ledge = session.world.terrain.cells[0].nodes[0];
    ledge.y = -25;
    ledge.bounds[3] = 0;
    session.world.terrain.cells[0].nodes.insert(0, ledge);
    session.assets.level.collision = session.world.terrain.clone();
}

#[test]
#[ignore = "requires TENCHU2_DISC; actual slope sampling can no longer interrupt a bounded paired kill, with original behavior retained when disabled"]
fn native_stealth_terrain_completes_after_floor_divergence() {
    check_completion(slope, "slope", true);
}

#[test]
#[ignore = "requires TENCHU2_DISC; native corner probes block the pair near a missing-floor boundary"]
fn native_stealth_terrain_completes_near_an_obstruction() {
    check_completion(obstruction, "obstruction", true);
}

#[test]
#[ignore = "requires TENCHU2_DISC; a nearby raised obstruction interrupts the source pair but bounded relaxation completes and recovers"]
fn native_stealth_terrain_completes_near_a_ledge() {
    check_completion(ledge, "ledge", true);
}

fn check_completion(change: fn(&mut Session), name: &str, expect_interruption: bool) {
    let mut interruptions = 0;
    for hero in 0..3 {
        for enabled in [false, true] {
            let (mut session, victim) = dismemberment_tests::fixture(hero);
            session.world.controls.stealth_terrain = enabled;
            start(&mut session);
            assert!(paired(&session));
            let playback = session.world.controls.stealth.as_ref().unwrap().playback;
            let count = session
                .assets
                .resources
                .registry
                .stealth_events(playback.hero, playback.style)
                .unwrap()
                .len();
            let mut maximum = playback.next;
            for tick in 0..360 {
                if tick == 12 {
                    change(&mut session);
                }
                session.step_world(0, true).unwrap();
                if tick == 20 && enabled {
                    let before = postcard::to_allocvec(&session.world).unwrap();
                    let mut recorder = crate::rewind::Recorder::default();
                    session.world.capture(&mut recorder).unwrap();
                    let snapshot = recorder.finish().unwrap();
                    assert_eq!(snapshot.bytes().unwrap(), before);
                    session.world = snapshot.decode().unwrap();
                    // The host restores this skipped control from saved preferences.
                    session.world.controls.stealth_terrain = true;
                    assert_eq!(postcard::to_allocvec(&session.world).unwrap(), before);
                }
                if tick == 35
                    && hero == 0
                    && let Some(output) = std::env::var_os("TENCHU_MODEL_REVIEW")
                {
                    let output = std::path::PathBuf::from(output);
                    std::fs::create_dir_all(&output).unwrap();
                    render::capture_stealth_heads(
                        &session,
                        &output.join(format!("terrain-{name}-relaxed-{enabled}.png")),
                    );
                }
                maximum = maximum.max(
                    session
                        .world
                        .controls
                        .stealth
                        .as_ref()
                        .unwrap()
                        .playback
                        .next,
                );
            }
            eprintln!(
                "{name} hero={hero} relaxed={enabled} events={maximum}/{count} player={:?} victim={:?}",
                session.world.actors[session.world.player].actor.position,
                session.world.actors[victim].actor.position
            );
            if enabled || !expect_interruption {
                assert_eq!(maximum, count, "relaxed kill was interrupted, hero {hero}");
                assert!(!paired(&session), "player did not recover");
                let player = &session.world.actors[session.world.player].actor;
                assert!(
                    player
                        .terrain
                        .floor
                        .is_some_and(|floor| floor.abs_diff(player.position.y) <= 40),
                    "player did not settle back onto terrain"
                );
            } else if maximum < count {
                interruptions += 1;
            }
        }
    }
    if expect_interruption {
        assert!(
            interruptions > 0,
            "fixture did not reproduce source terrain interruption"
        );
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; genuine lost pairing, water and excessive floor displacement still interrupt relaxed executions"]
fn native_stealth_terrain_keeps_real_interruptions() {
    for hero in 0..3 {
        let (mut session, victim) = dismemberment_tests::fixture(hero);
        session.world.controls.stealth_terrain = true;
        start(&mut session);
        for _ in 0..12 {
            session.step_world(0, true).unwrap();
        }
        let initial = session.world.clone();
        for boundary in ["lost pair", "water", "large height"] {
            session.world = initial.clone();
            match boundary {
                "lost pair" => session.world.actors[victim].actor.target = None,
                "water" => session.world.terrain.cells[0].nodes[0].attributes = 0x200,
                "large height" => session.world.terrain.cells[0].nodes[0].y = -60,
                _ => unreachable!(),
            }
            session.assets.level.collision = session.world.terrain.clone();
            for _ in 0..5 {
                session.step_world(0, true).unwrap();
            }
            assert!(!paired(&session), "hero={hero} {boundary} was ignored");
        }
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC; unobstructed executions retain every serialized world state with the option enabled"]
fn native_stealth_terrain_preserves_clear_ground() {
    use sha2::{Digest, Sha256};
    for hero in 0..3 {
        let (mut session, _) = dismemberment_tests::fixture(hero);
        let initial = session.world.clone();
        let mut expected = Vec::new();
        for enabled in [false, true] {
            session.world = initial.clone();
            session.world.controls.stealth_terrain = enabled;
            start(&mut session);
            for tick in 0..360 {
                session.step_world(0, true).unwrap();
                let digest = Sha256::digest(postcard::to_allocvec(&session.world).unwrap());
                if enabled {
                    assert_eq!(digest, expected[tick], "hero={hero} tick={tick}");
                } else {
                    expected.push(digest);
                }
            }
        }
    }
}
