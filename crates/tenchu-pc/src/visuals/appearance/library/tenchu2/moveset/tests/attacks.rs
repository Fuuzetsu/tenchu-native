use super::*;
use tenchu_core::game::Game;

fn armed_player(
    assets: &GameAssets<crate::source::DiscSource>,
    character: i16,
    source: &Imported,
) -> Game {
    let mut game = crate::session::Options {
        character,
        ..Default::default()
    }
    .load(assets)
    .unwrap();
    game.events = Default::default();
    for _ in 0..30 {
        game.step(0).unwrap();
    }
    game.set_imported_player_moveset(source, Default::default())
        .unwrap();
    if game.player().attribute & ATTR_WEAPON_DRAWN == 0 {
        game.step(SQUARE).unwrap();
        for _ in 0..120 {
            game.step(0).unwrap();
        }
    }
    game
}

#[test]
#[ignore = "requires both discs; imported basic melee swings retain native active-contact duration on original T1 bodies"]
fn imported_t2_attack_windows_match_native() {
    use tenchu_core::tenchu2::{collision, input};
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let sources = load(&disc).unwrap();
    let assets = GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    for kind in 0..3 {
        let source = &sources[&kind];
        let mut native =
            crate::tenchu2::native::Session::load(&disc, [9, 119, 191][kind as usize], 17).unwrap();
        for _ in 0..30 {
            native.step(0).unwrap();
        }
        let player = native.world.player;
        if !native.world.actors[player].actor.weapon_drawn() {
            native.step(input::ATTACK).unwrap();
            for _ in 0..120 {
                native.step(0).unwrap();
            }
        }
        let mut expected = Vec::new();
        for tick in 0..90 {
            native
                .step(if tick == 0 { input::ATTACK } else { 0 })
                .unwrap();
            let actor = &native.world.actors[player].actor;
            let contacts: Vec<_> = native
                .world
                .collision
                .slots()
                .iter()
                .filter(|slot| slot.owner == Some(player) && slot.flags == collision::WEAPON)
                .map(|slot| (slot.offset.to_array(), slot.size.to_array()))
                .collect();
            if !contacts.is_empty() {
                expected.push((tick, actor.motion.frame, contacts));
            }
        }
        eprintln!("T2 hero {kind}: {expected:?}");
        assert!(!expected.is_empty());
        for character in 0..2 {
            let mut game = armed_player(&assets, character, source);
            let mut actual = Vec::new();
            for tick in 0..90 {
                game.step(if tick == 0 { SQUARE } else { 0 }).unwrap();
                let contacts: Vec<_> = game.collision.slots[..game.collision.len]
                    .iter()
                    .filter(|slot| {
                        slot.actor() == Some(game.player_id)
                            && slot.class & tenchu_core::collision::HIT != 0
                            && slot.model.is_some_and(|model| {
                                game.scene.models[model].attribute & tenchu_core::scene::COLLIDE
                                    != 0
                            })
                    })
                    .map(|slot| (slot.offset, slot.size))
                    .collect();
                if !contacts.is_empty() {
                    actual.push((tick, game.player().motion.count, contacts));
                }
            }
            eprintln!("T1 hero {character}, T2 moves {kind}: {actual:?}");
            assert_eq!(actual, expected, "T1 hero {character}, T2 moves {kind}");
        }
    }
}

fn rikimaru() -> Game {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let sources = load(&disc).unwrap();
    let assets = GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    armed_player(&assets, 0, &sources[&0])
}

#[test]
#[ignore = "requires both discs; Rikimaru's last sword pose lands even when the next swing starts on that tick"]
fn imported_rikimaru_final_contact_damages_a_late_guard() {
    let mut game = rikimaru();
    game.step(SQUARE).unwrap();
    for _ in 0..8 {
        game.step(0).unwrap();
    }
    let pose = crate::savestate::encode(&game).unwrap();
    for (input, distance, damage) in [(0, 2300, 9), (SQUARE, 2300, 9), (0, 3100, 0)] {
        let mut game: Game = crate::savestate::decode(&pose).unwrap();
        let yaw = game.player().rotation[1];
        let offset = game.math.velocity(yaw, distance, 0);
        let target = game
            .player()
            .position
            .wrapping_add(offset.map(i32::from).into());
        let definition = game
            .mission
            .characters
            .iter()
            .position(|c| c.kind == 0x10)
            .unwrap();
        let id = game
            .place_actor(
                tenchu_assets::stage::imports::Actor {
                    definition,
                    model: 0x10,
                },
                Default::default(),
                target,
                yaw,
                true,
            )
            .unwrap();
        let guard = game.roster.get_mut(id);
        guard.attribute |= ATTR_WEAPON_DRAWN;
        let before = guard.health;
        game.step(input).unwrap();
        assert_eq!(
            before - game.roster.get(id).health,
            damage,
            "input={input} distance={distance}"
        );
        assert_eq!(
            game.player().motion.action,
            if input == 0 {
                MOT_ATTACK
            } else {
                MOT_ATTACK_SLASH2
            }
        );
        assert!(
            game.player()
                .parts
                .iter()
                .skip(1)
                .all(|&i| game.scene.models[i].conflict.is_none())
        );
    }
}

#[test]
#[ignore = "requires both discs; T2 side combo momentum follows the new heading on the earliest follow-up"]
fn imported_rikimaru_side_combo_matches_native_turn() {
    let mut game = rikimaru();
    game.roster.get_mut(game.player_id).rotation[1] = 0;
    game.step(SQUARE | RIGHT).unwrap();
    for _ in 0..12 {
        game.step(0).unwrap();
    }
    game.step(SQUARE | LEFT).unwrap();
    let player = game.player();
    assert_eq!(player.motion.action, MOT_ATTACK_RIGHT2_LEFT);
    // JP sequence 009, weapon drawn, initial yaw 0, second press on update 13.
    assert_eq!(player.rotation[1], 313);
    assert_eq!([player.velocity[0], player.velocity[2]], [47, -31]);
}
