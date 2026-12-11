use super::*;

fn rules(mode: Mode, count: usize) -> Summary {
    Summary::new(
        Settings {
            mode,
            protection_seconds: 0,
            score_limit: 100,
            ..Default::default()
        },
        count,
        [Position::ZERO, Position::new(30000, 0, 0)],
        Position::new(15000, 0, 0),
    )
}
fn tick(state: &mut Summary, positions: &[Position], alive: &[bool]) -> Vec<usize> {
    state.update(positions, alive, &vec![true; positions.len()])
}

#[test]
fn deathmatch_credits_each_death_once_penalizes_team_kills_and_waits_for_respawn() {
    let mut state = rules(Mode::TeamDeathmatch, 3);
    state.settings.respawn_seconds = 1;
    state.players[1].last_hit = Some((0, 0));
    let positions = [Position::ZERO; 3];
    assert!(tick(&mut state, &positions, &[true, false, true]).is_empty());
    assert_eq!(state.players[0].kills, 1);
    assert_eq!(state.team_scores, [1, 0]);
    for _ in 0..29 {
        assert!(tick(&mut state, &positions, &[true, false, true]).is_empty());
    }
    assert_eq!(tick(&mut state, &positions, &[true, false, true]), [1]);
    assert_eq!(state.players[1].deaths, 1);
    state.players[2].last_hit = Some((0, state.elapsed));
    tick(&mut state, &positions, &[true, false, false]);
    assert_eq!(state.players[0].kills, 2);
    assert_eq!(state.team_scores, [0, 0]);
    state.players[0].last_hit = Some((0, state.elapsed));
    tick(&mut state, &positions, &[false, false, false]);
    assert_eq!(state.team_scores, [-1, 0]);
}

#[test]
fn elimination_uses_connected_survivors_and_score_time_limits_resolve_ties() {
    let positions = [Position::ZERO; 4];
    let mut state = rules(Mode::TeamDeathmatch, 4);
    state.settings.respawn = false;
    state.update(
        &positions,
        &[true, true, true, true],
        &[true, false, true, false],
    );
    assert_eq!(state.winner, Some(Winner::Team(0)));
    assert_eq!(state.players[1].deaths, 0);
    let mut state = rules(Mode::Deathmatch, 2);
    state.settings.respawn = false;
    tick(&mut state, &positions[..2], &[false, false]);
    assert_eq!(state.winner, Some(Winner::Draw));
    let mut state = rules(Mode::Deathmatch, 2);
    state.settings.score_limit = 1;
    state.players[1].last_hit = Some((0, 0));
    tick(&mut state, &positions[..2], &[true, false]);
    assert_eq!(state.winner, Some(Winner::Player(0)));
    let mut state = rules(Mode::Deathmatch, 2);
    state.settings.time_limit = 1;
    for _ in 0..30 {
        tick(&mut state, &positions[..2], &[true, true]);
    }
    assert_eq!(state.winner, Some(Winner::Draw));
}

#[test]
fn flags_require_home_flag_drop_on_departure_return_on_touch_and_timeout() {
    let mut state = rules(Mode::CaptureTheFlag, 2);
    let red = state.flags[0].base;
    let blue = state.flags[1].base;
    let middle = state.hill;
    state.flags[1].carrier = Some(0);
    state.flags[0].carrier = Some(1);
    tick(&mut state, &[blue, red], &[true, true]);
    assert_eq!(state.flags[1].carrier, Some(0));
    assert_eq!(state.flags[0].carrier, Some(1));
    tick(&mut state, &[red, middle], &[true, true]);
    assert_eq!(
        state.team_scores,
        [0, 0],
        "cannot capture while own flag is away"
    );
    state.update(&[red, middle], &[true, true], &[true, false]);
    assert!(state.flags[0].dropped > 0);
    state.update(&[middle, middle], &[true, true], &[true, false]);
    assert!(state.flags[0].home());
    state.update(&[red, middle], &[true, true], &[true, false]);
    assert_eq!(state.team_scores, [1, 0]);
    assert!(state.flags[1].home());
    state.flags[1].position = middle;
    state.flags[1].dropped = 2;
    state.update(&[red, red], &[true, true], &[true, false]);
    state.update(&[red, red], &[true, true], &[true, false]);
    assert_eq!(state.flags[1].position, blue);
    assert!(state.flags[1].home());
}

#[test]
fn tag_has_contact_cooldown_and_scores_runners_not_it() {
    let mut state = rules(Mode::Tag, 3);
    let positions = [
        Position::ZERO,
        Position::new(1000, 0, 0),
        Position::new(10000, 0, 0),
    ];
    for _ in 0..59 {
        tick(&mut state, &positions, &[true; 3]);
    }
    assert_eq!(state.it, Some(0));
    assert_eq!(
        state.players.iter().map(|p| p.score).collect::<Vec<_>>(),
        [0, 1, 1]
    );
    tick(&mut state, &positions, &[true; 3]);
    assert_eq!(state.it, Some(1));
    tick(&mut state, &positions, &[true; 3]);
    assert_eq!(state.it, Some(1), "no instant tag back");
    state.update(&positions, &[true; 3], &[true, false, true]);
    assert_eq!(state.it, Some(0));
}

#[test]
fn hill_scores_once_per_team_per_second_and_stops_when_contested() {
    let mut state = rules(Mode::TeamKingOfTheHill, 3);
    let hill = state.hill;
    for _ in 0..30 {
        tick(&mut state, &[hill, Position::ZERO, hill], &[true; 3]);
    }
    assert_eq!(state.team_scores, [1, 0]);
    for _ in 0..30 {
        tick(&mut state, &[hill, hill, hill], &[true; 3]);
    }
    assert_eq!(state.hill_owner, None);
    assert_eq!(state.team_scores, [1, 0]);
    state.settings.mode = Mode::KingOfTheHill;
    for _ in 0..30 {
        tick(&mut state, &[hill, Position::ZERO, hill], &[true; 3]);
    }
    assert_eq!(
        state.hill_owner, None,
        "free-for-all occupants contest each other"
    );
}

#[test]
#[ignore = "requires TENCHU_DISC; optional arena spawn/respawn and rollback fixture"]
fn arenas_load_all_stages_and_respawn_without_replacing_the_shared_world() {
    use crate::{game::coop::Command, oracle};
    for hero in 0..2 {
        for mission in 0..=10 {
            let mut game = oracle::game(mission, hero);
            game.enable_coop(4).unwrap();
            game.configure_arena(Settings {
                mode: Mode::CaptureTheFlag,
                respawn_seconds: 0,
                ..Default::default()
            })
            .unwrap();
            let state = game.roster.arena.as_ref().unwrap();
            assert!(
                distance(state.summary.flags[0].base, state.summary.flags[1].base) > 4_000_000,
                "distinct bases on mission {mission}"
            );
            assert_eq!(game.roster.order, game.roster.players);
            let player = game.player_actor(1).unwrap();
            game.roster.get_mut(player).health = 0;
            game.roster.get_mut(player).inventory[1] = 0;
            let bytes = serde_json::to_vec(&game).unwrap();
            let mut restored: crate::game::Game = serde_json::from_slice(&bytes).unwrap();
            for _ in 0..35 {
                game.step_coop(&[Command::default(); 4]).unwrap();
                restored.step_coop(&[Command::default(); 4]).unwrap();
            }
            assert!(
                game.roster.get(player).health > 0,
                "mission {mission} hero {hero}"
            );
            assert_eq!(
                game.roster.arena.as_ref().unwrap().summary.players[1].deaths,
                1
            );
            assert_eq!(
                game.collision.slots[..game.collision.len]
                    .iter()
                    .filter(|s| s.actor() == Some(player) && s.class & crate::collision::HIT == 0)
                    .count(),
                1
            );
            assert_eq!(
                serde_json::to_vec(&game).unwrap(),
                serde_json::to_vec(&restored).unwrap()
            );
        }
    }
}

#[test]
fn tag_variants_filter_real_damage_kinds_and_preserve_transfer_cooldown() {
    for rule in [TagRule::Touch, TagRule::Sword, TagRule::AnyDamage] {
        let mut state = rules(Mode::Tag, 3);
        state.settings.tag_rule = rule;
        state.tag_cooldown = 0;
        state.hit(
            1,
            0,
            Hit {
                sword: false,
                damaging: false,
            },
        );
        assert_eq!(state.it, Some(0), "status items never tag");
        state.hit(
            1,
            0,
            Hit {
                sword: false,
                damaging: true,
            },
        );
        assert_eq!(
            state.it,
            Some(if rule == TagRule::AnyDamage { 1 } else { 0 })
        );
        if rule != TagRule::AnyDamage {
            state.hit(
                1,
                0,
                Hit {
                    sword: true,
                    damaging: true,
                },
            );
            assert_eq!(state.it, Some(if rule == TagRule::Sword { 1 } else { 0 }));
        }
        state.hit(
            0,
            1,
            Hit {
                sword: true,
                damaging: true,
            },
        );
        assert_ne!(state.it, Some(2));
        if rule != TagRule::Touch {
            assert_eq!(state.it, Some(1), "no immediate tag-back");
        }
    }
}

#[test]
fn escort_contests_reverses_clamps_and_resolves_delivery_or_timeout() {
    let mut state = rules(Mode::Escort, 3);
    state.escort = Some(Escort::new(vec![
        Position::ZERO,
        Position::new(12000, 0, 0),
    ]));
    let far = Position::new(50000, 0, 0);
    for _ in 0..30 {
        tick(
            &mut state,
            &[Position::ZERO, far, Position::ZERO],
            &[true; 3],
        );
    }
    assert_eq!(
        state.escort.as_ref().unwrap().distance,
        1800,
        "extra escorts do not multiply speed"
    );
    tick(&mut state, &[Position::ZERO; 3], &[true; 3]);
    assert_eq!(
        state.escort.as_ref().unwrap().status,
        EscortStatus::Contested
    );
    assert_eq!(state.escort.as_ref().unwrap().distance, 1800);
    for _ in 0..30 {
        tick(&mut state, &[far, Position::ZERO, far], &[true; 3]);
    }
    assert_eq!(state.escort.as_ref().unwrap().distance, 1200);
    for _ in 0..80 {
        tick(&mut state, &[far, Position::ZERO, far], &[true; 3]);
    }
    assert_eq!(state.escort.as_ref().unwrap().distance, 0);
    for _ in 0..201 {
        let p = state.escort.as_ref().unwrap().position;
        tick(&mut state, &[p, far, far], &[true; 3]);
    }
    assert_eq!(state.winner, Some(Winner::Team(0)));
    let mut state = rules(Mode::Escort, 2);
    state.escort = Some(Escort::new(vec![Position::ZERO, far]));
    state.settings.time_limit = 1;
    for _ in 0..30 {
        tick(&mut state, &[far; 2], &[true; 2]);
    }
    assert_eq!(state.winner, Some(Winner::Team(1)));
}

#[test]
#[ignore = "requires TENCHU_DISC; real pickup pose, carrier damage, flag recovery and escort save/replay"]
fn objective_pickups_hits_hazards_and_escort_are_replayable() {
    use crate::{game::coop::Command, oracle};
    let mut game = oracle::game(1, 0);
    game.enable_coop(2).unwrap();
    game.configure_arena(Settings {
        mode: Mode::CaptureTheFlag,
        protection_seconds: 0,
        ..Default::default()
    })
    .unwrap();
    let base = game.roster.arena.as_ref().unwrap().summary.flags[1].base;
    game.select_coop_player(0).unwrap();
    game.teleport_player(base, false).unwrap();
    for _ in 0..16 {
        game.step_coop(&[Command::default(); 2]).unwrap();
    }
    assert_eq!(
        game.roster.arena.as_ref().unwrap().summary.flags[1].carrier,
        Some(0)
    );
    let victim = game.player_actor(0).unwrap();
    let attacker = game.player_actor(1).unwrap();
    game.roster.record_damage(
        victim,
        Some(attacker),
        100,
        90,
        Hit {
            sword: true,
            damaging: true,
        },
    );
    game.step_coop(&[Command::default(); 2]).unwrap();
    let flag = &game.roster.arena.as_ref().unwrap().summary.flags[1];
    assert!(flag.carrier.is_none() && flag.dropped > 0 && flag.rolling.is_some());
    let flag = &mut game.roster.arena.as_mut().unwrap().summary.flags[1];
    flag.position = Position::new(310000, 0, 310000);
    for _ in 0..3 {
        game.step_coop(&[Command::default(); 2]).unwrap();
    }
    let state = game.roster.arena.as_ref().unwrap();
    let flag = &state.summary.flags[1];
    assert!(!flag.home() && flag.carrier.is_none() && flag.rolling.is_none());
    assert_eq!(
        routes::ground(&game.mission.terrain, flag.position).unwrap(),
        Some(flag.position)
    );
    assert_ne!(flag.position, flag.base);
    let nearest = state
        .spawns
        .iter()
        .min_by_key(|&&p| distance(p, Position::new(310000, 0, 310000)))
        .unwrap();
    assert!(distance(flag.position, *nearest) < 4_000_000);

    // A carrier entering water drops immediately, without waiting for a hit.
    let shore = flag.position;
    game.select_coop_player(0).unwrap();
    game.teleport_player(shore, false).unwrap();
    game.roster.arena.as_mut().unwrap().summary.flags[1].carrier = Some(0);
    game.roster.get_mut(victim).map.attribute |= 4;
    game.step_arena().unwrap();
    let flag = &game.roster.arena.as_ref().unwrap().summary.flags[1];
    assert!(flag.carrier.is_none() && flag.dropped > 0);
    game.roster.get_mut(victim).map.attribute &= !4;

    // The flag is an inventory choice; using it drops once even if held.
    game.roster.arena.as_mut().unwrap().summary.flags[1].carrier = Some(0);
    game.step_coop(&[Command::default(); 2]).unwrap();
    game.hud.cursor = 0;
    game.step_coop(&[
        Command {
            buttons: crate::input::R2,
            ..Default::default()
        },
        Command::default(),
    ])
    .unwrap();
    assert!(game.hud.flag_selected());
    game.step_coop(&[
        Command {
            buttons: crate::input::TRIANGLE,
            ..Default::default()
        },
        Command::default(),
    ])
    .unwrap();
    assert!(
        game.roster.arena.as_ref().unwrap().summary.flags[1]
            .carrier
            .is_none()
    );
    game.roster.arena.as_mut().unwrap().summary.flags[1].carrier = Some(0);
    game.reset_arena_flags();
    assert!(
        game.roster
            .arena
            .as_ref()
            .unwrap()
            .summary
            .flags
            .iter()
            .all(|f| f.home() && f.position == f.base)
    );
    for mission in 0..=10 {
        for route in 0..2 {
            let mut game = oracle::game(mission, 0);
            game.enable_coop(2).unwrap();
            game.configure_arena(Settings {
                mode: Mode::Escort,
                escort_route: route,
                protection_seconds: 0,
                respawn_seconds: 0,
                ..Default::default()
            })
            .unwrap();
            let start = game
                .roster
                .arena
                .as_ref()
                .unwrap()
                .summary
                .escort
                .as_ref()
                .unwrap()
                .position;
            game.select_coop_player(0).unwrap();
            game.teleport_player(start, false).unwrap();
            let npc = game.roster.arena.as_ref().unwrap().escort_actor.unwrap();
            assert!(game.roster.protected(npc));
            assert!(
                game.roster
                    .get(npc)
                    .parts
                    .iter()
                    .all(|&part| game.scene.models[part].conflict.is_none())
            );
            let bytes = serde_json::to_vec(&game).unwrap();
            let mut replay: crate::game::Game = serde_json::from_slice(&bytes).unwrap();
            for _ in 0..35 {
                game.step_coop(&[Command::default(); 2]).unwrap();
                replay.step_coop(&[Command::default(); 2]).unwrap();
            }
            assert!(
                game.roster
                    .arena
                    .as_ref()
                    .unwrap()
                    .summary
                    .escort
                    .as_ref()
                    .unwrap()
                    .distance
                    > 0,
                "mission {mission} route {route}"
            );
            assert_eq!(
                serde_json::to_vec(&game).unwrap(),
                serde_json::to_vec(&replay).unwrap()
            );
            assert!(game.visible.contains(&npc));
        }
    }
}
