use super::*;

#[test]
#[ignore = "requires TENCHU_DISC; HUMAN.C fatal-floor threshold, player/NPC cues and pre-fall listener"]
fn fatal_terrain_voice_preserves_source_gates_and_listener() {
    let mut game = oracle::game(0, 0);
    oracle::flat_terrain(&mut game, 0x200);
    let npc = game
        .roster
        .order
        .iter()
        .copied()
        .find(|&id| id != game.player_id && game.roster.get(id).health > 0)
        .unwrap();
    let saved = serde_json::to_vec(&game).unwrap();
    for player in [true, false] {
        for (height, health, invulnerable, floating, fatal) in [
            (24999, 100, false, false, true),
            (25000, 100, false, false, false),
            (25001, 100, false, false, false),
            (1, 100, false, false, true),
            (0, 100, false, false, false),
            (24000, 0, false, false, false),
            (24000, 100, true, false, false),
            (24000, 100, false, true, false),
        ] {
            let mut game: Game = serde_json::from_slice(&saved).unwrap();
            game.camera.mode = crate::camera::Mode::Direction;
            game.camera.direction[1] = 321;
            let id = if player { game.player_id } else { npc };
            with_actor(&mut game, id, |actor, ctx, world| {
                actor.position = Position::new(0, -height, 0);
                actor.rotation[1] = 4000;
                actor.velocity = [0; 3];
                actor.status = ActorState::Normal;
                actor.health = health;
                actor.invulnerable = invulnerable;
                actor.attribute = if floating { ATTR_FLOAT } else { 0 };
                actor.map =
                    terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0)
                        .unwrap();
                let other_player = (!player).then(|| world.roster.get(world.player));
                let expected = crate::audio::Voice::new(
                    actor,
                    other_player.unwrap_or(actor),
                    ctx.camera,
                    if player { 0x49 } else { 8 },
                );
                let voice = actor
                    .terrain_contact(ctx, actor.position, other_player)
                    .unwrap();
                assert_eq!(
                    voice,
                    fatal.then_some(expected),
                    "player={player} height={height} health={health} invulnerable={invulnerable} floating={floating}"
                );
                assert_eq!(actor.health, if fatal { 0 } else { health });
                assert_eq!(
                    ctx.camera.mode,
                    if fatal && player {
                        crate::camera::Mode::Fall
                    } else {
                        crate::camera::Mode::Direction
                    }
                );
                assert!(
                    actor
                        .terrain_contact(ctx, actor.position, other_player)
                        .unwrap()
                        .is_none()
                );
            });
        }
    }
}
