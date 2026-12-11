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
