use super::*;
use crate::{input, oracle};

fn arena(count: usize) -> Game {
    let mut game = oracle::game(0, 0);
    oracle::flat_ground(&mut game);
    let mut ctx = Context {
        mission: &mut game.mission,
        math: &game.math,
        body: &game.body,
        cursor: &mut game.cursor,
        random: &mut game.random,
        effects: &mut game.effects,
        scene: &mut game.scene,
        collision: &mut game.collision,
        camera: &mut game.camera,
        drawing: &mut game.drawing,
    };
    for id in game.roster.order.clone() {
        if id != game.player_id {
            game.roster.remove(id, &mut ctx);
        }
    }
    for item in &mut game.items.slots {
        ctx.collision.remove(ctx.scene, item.model);
        item.behavior = crate::items::Behavior::Inactive;
    }
    let enemy = game
        .roster
        .spawn(0x10, Position::new(25000, 0, 0), 0, &mut ctx)
        .unwrap();
    game.roster.get_mut(enemy).setup_think(0x2222).unwrap();
    game.roster.get_mut(enemy).target = Some(game.roster.get(game.player_id).root_model);
    let player = game.roster.get_mut(game.player_id);
    player.position = Position::ZERO;
    player.rotation = [0; 3];
    player.map = crate::terrain::vector(
        &game.mission.terrain,
        &mut game.cursor,
        player.position,
        500,
        0,
    )
    .unwrap();
    game.scene
        .update(player.root_model, player.root(&game.math));
    game.enable_coop(count).unwrap();
    for slot in 0..count {
        let actor = game.roster.get_mut(game.player_actor(slot).unwrap());
        actor.position.x = slot as i32 * 4000;
        game.scene.update(actor.root_model, actor.root(&game.math));
    }
    game
}

#[test]
#[ignore = "requires TENCHU_DISC; shared mission optional-mode fixture"]
fn four_and_eight_players_have_independent_controls_and_views() {
    for count in [4, 8] {
        let mut game = arena(count);
        let mut commands = vec![Command::default(); count];
        commands[count - 1].buttons = input::UP;
        let start: Vec<_> = game
            .roster
            .players
            .iter()
            .map(|&id| game.roster.get(id).position)
            .collect();
        for _ in 0..90 {
            game.step_coop(&commands).unwrap();
        }
        for (slot, position) in start.iter().enumerate() {
            let actor = game.roster.get(game.player_actor(slot).unwrap());
            if slot == count - 1 {
                assert_ne!(actor.position.z, position.z, "player {slot} did not move");
            } else {
                assert_eq!(
                    actor.position.z, position.z,
                    "input leaked to player {slot}"
                );
            }
        }
        let canonical = serde_json::to_vec(&game).unwrap();
        let camera = game.camera.view;
        game.select_coop_player(count - 1).unwrap();
        assert_ne!(game.camera.view, camera);
        assert_eq!(game.player_id, game.roster.players[count - 1]);
        game.select_coop_player(0).unwrap();
        assert_eq!(serde_json::to_vec(&game).unwrap(), canonical);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; shared mission optional-mode fixture"]
fn target_handoff_is_sticky_and_activation_uses_all_players() {
    let mut game = arena(4);
    let enemy = game
        .roster
        .order
        .iter()
        .copied()
        .find(|&id| {
            let a = game.roster.get(id);
            a.kind & 0xf0 == 0x10 && a.health > 0
        })
        .unwrap();
    let set = |game: &mut Game, id, x| {
        let a = game.roster.get_mut(id);
        a.position = Position::new(x, 0, 0);
        game.scene.update(a.root_model, a.root(&game.math));
    };
    set(&mut game, enemy, 12000);
    assert_eq!(game.coop_owner(enemy).unwrap(), 3);
    let p3 = game.player_actor(3).unwrap();
    set(&mut game, p3, 17000);
    assert_eq!(
        game.coop_owner(enemy).unwrap(),
        3,
        "nearer players must not cause target flicker"
    );
    set(&mut game, p3, 40000);
    assert_eq!(game.coop_owner(enemy).unwrap(), 2);
    let p2 = game.player_actor(2).unwrap();
    assert_eq!(
        game.roster.get(enemy).target,
        Some(game.roster.get(p2).root_model)
    );
    for slot in 0..3 {
        let id = game.player_actor(slot).unwrap();
        set(&mut game, id, -40000);
    }
    game.activate_coop().unwrap();
    assert_ne!(game.roster.get(enemy).attribute & ATTR_SUSPEND, 0);
    set(&mut game, p3, 12000);
    game.activate_coop().unwrap();
    assert_eq!(game.roster.get(enemy).attribute & ATTR_SUSPEND, 0);
}

#[test]
#[ignore = "requires TENCHU_DISC; shared mission optional-mode fixture"]
fn local_view_changes_and_save_restore_do_not_change_simulation() {
    let mut reference = arena(4);
    let initial = serde_json::to_vec(&reference).unwrap();
    let mut viewed: Game = serde_json::from_slice(&initial).unwrap();
    for tick in 0..120 {
        let commands: Vec<_> = (0..4)
            .map(|slot| Command {
                buttons: if (tick / 20 + slot) % 2 == 0 {
                    input::UP
                } else {
                    input::RIGHT
                },
                ..Command::default()
            })
            .collect();
        reference.step_coop(&commands).unwrap();
        viewed.select_coop_player(tick % 4).unwrap();
        viewed.step_coop(&commands).unwrap();
        if tick == 60 {
            viewed = serde_json::from_slice(&serde_json::to_vec(&viewed).unwrap()).unwrap();
        }
    }
    assert_eq!(
        serde_json::to_vec(&reference).unwrap(),
        serde_json::to_vec(&viewed).unwrap()
    );
}

#[test]
#[ignore = "requires TENCHU_DISC; retail mission loading with optional co-op"]
fn every_mission_loads_and_runs_with_four_players() {
    for character in 0..2 {
        for stage in 0..11 {
            let mut game = oracle::game(stage, character);
            game.enable_coop(4).unwrap();
            for tick in 0..150 {
                game.step_coop(&[Command::default(); 4])
                    .unwrap_or_else(|e| {
                        panic!("stage {stage}, hero {character}, tick {tick}: {e}")
                    });
            }
            assert_eq!(game.player_count(), 4);
            assert_eq!(game.tick, 150);
        }
    }
}
