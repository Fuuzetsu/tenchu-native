use super::*;
use crate::input::*;

fn ready(character: i16) -> (Game, usize) {
    let mut game = dismemberment::prepared(character);
    let victim = *game.roster.order.last().unwrap();
    game.step(SQUARE).unwrap();
    for _ in 0..240 {
        game.step(0).unwrap();
    }
    let dead = game.roster.get(victim);
    assert_eq!(dead.status, ActorState::Dead);
    assert!(dead.motion.loops < 0);
    let position = dead.motion.pose.matrices(&game.math, dead.root(&game.math))[0].translation;
    let player = game.player_id;
    with_actor(&mut game, player, |actor, ctx, _| {
        actor.position = Position::new(position.x, 0, position.z + 700);
        actor.rotation = [0; 3];
        actor.velocity = [0; 3];
        actor.map =
            terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 400, 0).unwrap();
        actor.enter(ctx, MOT_NORMAL, true);
        actor.pad = Default::default();
        ctx.scene.update(actor.root_model, actor.root(ctx.math));
    });
    game.events = Default::default();
    (game, victim)
}

#[test]
#[ignore = "requires TENCHU_DISC; both authored T1 heroes drag settled corpses, release and restore a held body"]
fn t1_dragging_moves_the_corpse_and_restores_held_state() {
    for character in 0..2 {
        for circle in [CircleAction::Crouch, CircleAction::Guard] {
            let (mut game, victim) = ready(character);
            game.intelligence.circle_action = circle;
            game.combat.dragging.configure(true);
            let body = game.roster.get(victim).position;
            for _ in 0..20 {
                game.step(R1 | CIRCLE).unwrap();
            }
            assert_eq!(
                game.combat.dragging.actor(),
                Some(victim),
                "failed pickup hero {character}"
            );
            let motion = game.roster.get(victim).motion.action;
            for _ in 0..60 {
                game.step(R1 | CIRCLE | DOWN).unwrap();
            }
            assert_eq!(game.combat.dragging.actor(), Some(victim));
            assert_ne!(
                game.roster.get(victim).position,
                body,
                "body did not move hero {character}"
            );
            assert_eq!(game.roster.get(victim).motion.action, motion);
            assert_eq!(game.player().status, ActorState::Crouch);
            for direction in [LEFT, 0, LEFT, RIGHT, 0, RIGHT] {
                game.step(R1 | CIRCLE | direction).unwrap();
                assert_eq!(game.combat.dragging.actor(), Some(victim));
                assert_eq!(game.player().status, ActorState::Crouch);
            }
            let saved = serde_json::to_vec(&game).unwrap();
            let mut restored: Game = serde_json::from_slice(&saved).unwrap();
            for input in
                std::iter::repeat_n(R1 | CIRCLE | LEFT, 30).chain(std::iter::repeat_n(0, 20))
            {
                game.step(input).unwrap();
                restored.step(input).unwrap();
            }
            assert_eq!(
                serde_json::to_vec(&game).unwrap(),
                serde_json::to_vec(&restored).unwrap()
            );
            assert_eq!(game.combat.dragging.actor(), None);
            let body = game.roster.get(victim).position;
            for _ in 0..30 {
                game.step(UP).unwrap();
            }
            assert_eq!(
                game.roster.get(victim).position,
                body,
                "released corpse followed player"
            );
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; disabled behavior and an unused enabled option preserve source state, and unsafe pickups stay rejected"]
fn t1_dragging_is_opt_in_and_rejects_unsafe_contacts() {
    let (mut game, victim) = ready(0);
    let saved = serde_json::to_vec(&game).unwrap();
    let mut enabled: Game = serde_json::from_slice(&saved).unwrap();
    enabled.combat.dragging.configure(true);
    for input in std::iter::repeat_n(CIRCLE, 20).chain(std::iter::repeat_n(CIRCLE | DOWN, 20)) {
        game.step(input).unwrap();
        enabled.step(input).unwrap();
        enabled.combat.dragging.configure(false);
        assert_eq!(
            serde_json::to_vec(&game).unwrap(),
            serde_json::to_vec(&enabled).unwrap()
        );
        enabled.combat.dragging.configure(true);
    }
    let before = game.roster.get(victim).position;
    for _ in 0..60 {
        game.step(R1 | CIRCLE | DOWN).unwrap();
    }
    assert_eq!(game.roster.get(victim).position, before);
    for condition in 0..7 {
        let (mut game, victim) = ready(0);
        game.combat.dragging.configure(true);
        match condition {
            0 => game.roster.get_mut(victim).health = 1,
            1 => game.roster.get_mut(victim).motion.loops = 0,
            2 => game.roster.get_mut(victim).map.attribute |= 4,
            3 => game.roster.get_mut(victim).position.x += 10000,
            4 => game.roster.get_mut(victim).scripted = true,
            5 => game.roster.get_mut(game.player_id).scripted = true,
            _ => game.cinematic.active = true,
        }
        game.drag_input(R1 | CIRCLE).unwrap();
        assert_eq!(
            game.combat.dragging.actor(),
            None,
            "unsafe condition {condition}"
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; terrain edges and water break a held drag instead of carrying corpses out of bounds"]
fn t1_dragging_stops_at_source_terrain_boundaries() {
    for attribute in [0x2000, 0x2004] {
        let (mut game, victim) = ready(0);
        game.combat.dragging.configure(true);
        game.drag_input(R1 | CIRCLE).unwrap();
        assert_eq!(game.combat.dragging.actor(), Some(victim));
        if attribute == 0x2004 {
            oracle::flat_terrain(&mut game, attribute);
        } else {
            let actor = game.roster.get_mut(victim);
            actor.position.x = 29800;
        }
        let body = game.roster.get(victim).position;
        game.roster.get_mut(game.player_id).position.x += 400;
        game.drag_body().unwrap();
        assert_eq!(game.combat.dragging.actor(), None);
        assert_eq!(game.roster.get(victim).position, body);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC"]
fn coop_only_one_player_can_drag_a_body_and_the_others_can_take_over() {
    use crate::game::coop::Command;
    let (mut game, victim) = ready(0);
    game.combat.dragging.configure(true);
    game.enable_coop(2).unwrap();
    let hold = Command {
        buttons: R1 | CIRCLE,
        ..Default::default()
    };
    let attack = Command {
        buttons: R1 | CIRCLE | SQUARE,
        ..Default::default()
    };
    game.step_coop(&[attack, hold]).unwrap();
    game.select_coop_player(0).unwrap();
    assert_eq!(game.combat.dragging.actor(), Some(victim));
    assert_eq!(game.player().pad.held & SQUARE, 0);
    game.select_coop_player(1).unwrap();
    assert_eq!(game.combat.dragging.actor(), None);
    game.step_coop(&[Command::default(), attack]).unwrap();
    game.select_coop_player(1).unwrap();
    assert_eq!(game.combat.dragging.actor(), Some(victim));
    assert_eq!(game.player().pad.held & SQUARE, 0);
}
