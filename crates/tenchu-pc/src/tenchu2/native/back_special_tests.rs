use super::*;
use tenchu_core::tenchu2::{
    actor::Velocity,
    collision::{DISABLED, WEAPON},
    input::*,
    physics::FALLING,
};

fn ready(hero: usize) -> Session {
    let (mut session, guard) = dismemberment_tests::fixture(hero);
    session.world.actors[guard].actor.flags |= 8 | 0x10;
    session.world.script_hidden.insert(guard);
    for &joint in &session.world.instances[guard].rig.joints {
        session.world.collision.remove(joint);
    }
    sheathing_tests::weapon(&mut session, true);
    session.world.actors[session.world.player]
        .actor
        .motion
        .frame = 5;
    session
}

fn drive(world: &mut World, assets: &mut Assets, held: u16) {
    world.actors[world.player].actor.pad.update(held);
    world
        .control_actor(
            world.player,
            assets,
            &mut bleeding_tests::Recorded::default(),
        )
        .unwrap();
}

fn bytes(world: &World) -> Vec<u8> {
    postcard::to_allocvec(world).unwrap()
}

#[test]
#[ignore = "requires Japanese TENCHU2_DISC; Back + attack matches the authored backward-dodge attack, contacts, turn and continuation"]
fn native_back_special_matches_source_backdash_attack() {
    for hero in 0..3 {
        let mut session = ready(hero);
        let player = session.world.player;
        let registry = &session.assets.resources.registry;
        let clip = registry.clip(hero as i16, 0x913).unwrap();
        assert_eq!(clip, [0x6d, 0x4d3, 0x4c1][hero]);
        let mut source = session.world.clone();
        let mut shortcut = source.clone();
        source.actors[player]
            .actor
            .change_motion(0x112, Velocity::Keep, &session.assets.resources)
            .unwrap()
            .unwrap();
        source.actors[player].actor.motion.frame = 5;
        shortcut.actors[player].actor.motion_changes = source.actors[player].actor.motion_changes;
        shortcut.controls.back_special = true;
        drive(&mut source, &mut session.assets, ATTACK);
        drive(&mut shortcut, &mut session.assets, DOWN | ATTACK);
        assert_eq!(source.actors[player].actor.motion.action, 0x913);
        assert_eq!(shortcut.actors[player].actor.motion.clip, Some(clip));
        for world in [&mut source, &mut shortcut] {
            world.actors[player].actor.pad = Default::default();
        }
        assert!(bytes(&shortcut) == bytes(&source), "hero {hero} entry");
        let mut contacts = 0;
        let mut turned = false;
        for tick in 0..100 {
            for world in [&mut source, &mut shortcut] {
                world
                    .step(
                        [0, 0],
                        &mut session.assets,
                        &mut bleeding_tests::Recorded::default(),
                    )
                    .unwrap();
            }
            contacts += shortcut
                .collision
                .slots()
                .iter()
                .filter(|s| s.owner == Some(player) && s.flags & (WEAPON | DISABLED) == WEAPON)
                .count();
            turned |= shortcut.actors[player].actor.rotation.y == 2048;
            assert!(
                bytes(&shortcut) == bytes(&source),
                "hero {hero}, tick {tick}"
            );
        }
        assert!(contacts > 0, "hero {hero} contacts");
        assert!(turned, "hero {hero} source half-turn");
        for action in [0x100, 0x101, 0x102, 0x103, 0x104] {
            let mut world = session.world.clone();
            world.controls.back_special = true;
            world.actors[player]
                .actor
                .change_motion(action, Velocity::Motion, &session.assets.resources)
                .unwrap()
                .unwrap();
            world.actors[player].actor.motion.frame = 5;
            world.actors[player].actor.pad.update(DOWN);
            drive(&mut world, &mut session.assets, DOWN | ATTACK);
            assert_eq!(
                world.actors[player].actor.motion.action, 0x913,
                "hero {hero}, stance {action:x}"
            );
        }
        let original = session.world.clone();
        let mut expected = original.clone();
        expected.controls.back_special = true;
        drive(&mut expected, &mut session.assets, DOWN | ATTACK);
        for quarter in 0..4 {
            session.world = original.clone();
            session.world.controls.back_special = true;
            let yaw = quarter as f32 * std::f32::consts::FRAC_PI_2;
            session.navigation = Some(NavigationInput {
                yaw,
                pitch: 0,
                sticks: [glam::Vec2::new(-yaw.sin(), yaw.cos()), glam::Vec2::ZERO],
                deadzone: 18,
                align_aim: false,
            });
            let held = navigation::apply(&mut session, ATTACK).unwrap();
            assert_eq!(held, DOWN | ATTACK);
            drive(&mut session.world, &mut session.assets, held);
            assert!(
                bytes(&session.world) == bytes(&expected),
                "camera quarter {quarter}, hero {hero}"
            );
        }
    }
}

#[test]
#[ignore = "requires Japanese TENCHU2_DISC; source controls, unsupported moves, competing buttons and committed states remain unchanged"]
fn native_back_special_preserves_source_priority_and_disabled_state() {
    for hero in 0..3 {
        let mut session = ready(hero);
        let player = session.world.player;
        for scenario in 0..20 {
            let mut source = session.world.clone();
            let registry = session.assets.resources.registry.clone();
            let mut held = DOWN | ATTACK;
            let action = match scenario {
                0 => {
                    held = ATTACK;
                    0x100
                }
                1 => {
                    held |= UP;
                    0x100
                }
                2 => {
                    held |= RIGHT;
                    0x100
                }
                3 => {
                    held |= LEFT;
                    0x100
                }
                4 => {
                    held |= GUARD;
                    0x100
                }
                5 => {
                    held |= CROUCH;
                    0x100
                }
                6 => 0x110,
                7 => 0x111,
                8 => 0x112,
                9 => 0x200,
                10 => 0x600,
                11 => 0x900,
                12 => {
                    source.script = 1;
                    0x100
                }
                13 => {
                    source.camera.mode = 6;
                    0x100
                }
                14 => {
                    source.actors[player].actor.flags |= FALLING;
                    0x100
                }
                15 => {
                    source.actors[player].behavior.programs.idle =
                        tenchu_core::tenchu2::ai::Program::Disabled;
                    0x100
                }
                16 | 17 => 0x100,
                18 => {
                    source.mission.phase = tenchu_core::tenchu2::mission::Phase::Ending {
                        outcome: tenchu_core::tenchu2::mission::Outcome::Arrived,
                        remaining: 30,
                        finished_at: 0,
                    };
                    0x100
                }
                19 => {
                    source.camera.mode = 20;
                    0x100
                }
                _ => unreachable!(),
            };
            if scenario == 16 {
                source.actors[player]
                    .actor
                    .set_weapon(
                        &mut source.instances[player].rig,
                        player,
                        &mut source.collision,
                        &session.assets.resources,
                        tenchu_core::tenchu2::rig::WeaponMode::Sheathe,
                    )
                    .unwrap();
            }
            if scenario == 17 {
                for actor in &mut session.assets.resources.registry.actors {
                    actor.motions.retain(|motion| motion.action != 0x913);
                }
                session
                    .assets
                    .resources
                    .registry
                    .common
                    .retain(|motion| motion.action != 0x913);
            }
            source.actors[player]
                .actor
                .change_motion(action, Velocity::Keep, &session.assets.resources)
                .unwrap();
            source.actors[player].actor.motion.frame = 5;
            let mut enabled = source.clone();
            enabled.controls.back_special = true;
            drive(&mut source, &mut session.assets, held);
            drive(&mut enabled, &mut session.assets, held);
            assert!(
                bytes(&source) == bytes(&enabled),
                "hero {hero}, scenario {scenario}"
            );
            session.assets.resources.registry = registry;
        }
        let mut source = session.world.clone();
        drive(&mut source, &mut session.assets, DOWN | ATTACK);
        assert_eq!(source.actors[player].actor.motion.action, 0x900);
        let mut enabled = session.world.clone();
        enabled.controls.back_special = true;
        let mut source = session.world.clone();
        assert_eq!(
            bytes(&source),
            bytes(&enabled),
            "runtime flag preserves checkpoint bytes"
        );
        for input in [0, UP, UP, 0, ATTACK, 0, 0, 0, 0, 0] {
            for world in [&mut source, &mut enabled] {
                world
                    .step(
                        [input, 0],
                        &mut session.assets,
                        &mut bleeding_tests::Recorded::default(),
                    )
                    .unwrap();
            }
            assert!(
                bytes(&source) == bytes(&enabled),
                "unrelated inputs, hero {hero}"
            );
        }
    }
}

#[test]
#[ignore = "requires Japanese TENCHU2_DISC; native stealth entry and NPC attacks retain source selection with the shortcut enabled"]
fn native_back_special_preserves_stealth_and_npc_attacks() {
    for hero in 0..3 {
        let (mut session, victim) = dismemberment_tests::fixture(hero);
        sheathing_tests::weapon(&mut session, true);
        let player = session.world.player;
        session.world.actors[player].actor.motion.frame = 5;
        let mut source = session.world.clone();
        let mut enabled = source.clone();
        enabled.controls.back_special = true;
        drive(&mut source, &mut session.assets, DOWN | ATTACK);
        drive(&mut enabled, &mut session.assets, DOWN | ATTACK);
        assert!((0x920..=0x926).contains(&source.actors[player].actor.motion.action));
        assert!(bytes(&source) == bytes(&enabled), "hero {hero} stealth");

        source = session.world.clone();
        source.player = victim;
        enabled = source.clone();
        enabled.controls.back_special = true;
        for world in [&mut source, &mut enabled] {
            world.actors[player].actor.pad.update(DOWN | ATTACK);
            world
                .control_actor(
                    player,
                    &mut session.assets,
                    &mut bleeding_tests::Recorded::default(),
                )
                .unwrap();
        }
        assert!(bytes(&source) == bytes(&enabled), "hero {hero} as NPC");
    }
}
