use super::*;
use crate::game::coop::Command;

#[test]
#[ignore = "requires TENCHU_DISC; simultaneous co-op actions in a shared world"]
fn four_players_finish_simultaneous_stealth_pairs() {
    for hero in 0..2 {
        let mut game = oracle::game(0, hero);
        let first = arena(&mut game, 0x10);
        game.enable_coop(4).unwrap();
        let mut victims = vec![first];
        let lead = game.player_id;
        with_actor(&mut game, lead, |_, ctx, world| {
            for _ in 1..4 {
                victims.push(world.roster.spawn(0x10, Position::ZERO, 0, ctx).unwrap());
            }
        });
        for (slot, &victim) in victims.iter().enumerate() {
            game.select_coop_player(slot).unwrap();
            let id = game.player_id;
            with_actor(&mut game, id, |actor, ctx, _| {
                actor.position = Position::new(slot as i32 * 6000, 0, 0);
                actor.rotation = [0; 3];
                actor.map =
                    terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0)
                        .unwrap();
                actor.enter(ctx, MOT_ENGAGE_STANCE, true);
                ctx.scene.update(actor.root_model, actor.root(ctx.math));
            });
            with_actor(&mut game, victim, |actor, ctx, world| {
                actor.position = Position::new(slot as i32 * 6000, 0, -700);
                actor.rotation = [0; 3];
                actor.attribute = 0;
                actor.inventory.fill(0);
                actor.target = Some(world.roster.get(world.roster.players[0]).root_model);
                actor.enter(ctx, MOT_NORMAL, true);
                ctx.scene.update(actor.root_model, actor.root(ctx.math));
            });
        }
        let attack = Command {
            buttons: crate::input::SQUARE,
            ..Command::default()
        };
        game.step_coop(&[attack; 4]).unwrap();
        for slot in 0..4 {
            assert_eq!(
                game.roster
                    .get(game.player_actor(slot).unwrap())
                    .motion
                    .action,
                MOT_ATTACK_STEALTH_BACK + hero * 3,
                "hero {hero}, player {slot}"
            );
        }
        for _ in 0..280 {
            game.step_coop(&[Command::default(); 4]).unwrap();
        }
        assert_eq!(game.statistics.criticals, 4);
        for (slot, &victim) in victims.iter().enumerate() {
            game.select_coop_player(slot).unwrap();
            assert!(game.player().health > 0);
            assert_eq!(game.intelligence.action_halt, crate::ai::Halt::Running);
            let victim = game.roster.get(victim);
            assert_eq!(victim.health, 0);
            assert_eq!(victim.status, ActorState::Dead);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; per-player aimed items share the item pool"]
fn four_players_aim_and_release_their_own_shuriken() {
    let mut game = oracle::game(0, 0);
    let _ = arena(&mut game, 0x10);
    game.enable_coop(4).unwrap();
    for slot in 0..4 {
        game.select_coop_player(slot).unwrap();
        game.roster.get_mut(game.player_id).inventory[1] = 3;
        game.hud.cursor = 1;
        let actor = game.roster.get_mut(game.player_id);
        actor.position.x = slot as i32 * 6000;
        game.scene.update(actor.root_model, actor.root(&game.math));
    }
    game.step_coop(&[Command::default(); 4]).unwrap();
    let aim = Command {
        buttons: crate::input::TRIANGLE,
        ..Command::default()
    };
    for _ in 0..22 {
        game.step_coop(&[aim; 4]).unwrap();
    }
    for slot in 0..4 {
        game.select_coop_player(slot).unwrap();
        assert_eq!(game.player().inventory[1], 2);
        assert!(game.player().aiming);
        assert_eq!(game.camera.mode, crate::camera::Mode::Direction);
        assert_eq!(game.items.sprites.len(), 1);
    }
    game.step_coop(&[Command::default(); 4]).unwrap();
    for slot in 0..4 {
        game.select_coop_player(slot).unwrap();
        assert!(!game.player().aiming);
        assert!(
            game.items
                .slots
                .iter()
                .any(|i| i.owner() == Some(game.player_id)
                    && i.processor() == Some(crate::items::Processor::Shuriken))
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; actual player damage with friendly melee enabled/disabled"]
fn friendly_melee_rules_preserve_enemy_damage_and_protect_teammates() {
    for enabled in [false, true] {
        let mut game = oracle::game(0, 0);
        let enemy = arena(&mut game, 0x10);
        game.enable_coop(2).unwrap();
        game.roster.coop_rules.as_mut().unwrap().melee = enabled;
        let victim = game.player_actor(1).unwrap();
        let lead = game.player_actor(0).unwrap();
        with_actor(&mut game, enemy, |actor, ctx, _| {
            actor.position = Position::new(25000, 0, 0);
            ctx.scene.update(actor.root_model, actor.root(ctx.math));
        });
        with_actor(&mut game, lead, |actor, ctx, _| {
            actor.position = Position::ZERO;
            actor.rotation = [0; 3];
            actor.enter(ctx, MOT_ENGAGE_STANCE, true);
            ctx.scene.update(actor.root_model, actor.root(ctx.math));
        });
        with_actor(&mut game, victim, |actor, ctx, _| {
            actor.position = Position::new(0, 0, -800);
            actor.rotation = [0; 3];
            actor.enter(ctx, MOT_ENGAGE_STANCE, true);
            actor.map =
                terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0).unwrap();
            ctx.scene.update(actor.root_model, actor.root(ctx.math));
        });
        let initial = game.roster.get(victim).health;
        for frame in 0..60 {
            game.step_coop(&[
                Command {
                    buttons: if frame == 0 { crate::input::SQUARE } else { 0 },
                    ..Default::default()
                },
                Command::default(),
            ])
            .unwrap();
        }
        assert_eq!(
            game.roster.get(victim).health < initial,
            enabled,
            "melee enabled={enabled}, health={}",
            game.roster.get(victim).health
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; actual PvP melee, team protection, spawn shield and kill attribution"]
fn arena_combat_scores_opponents_and_protects_teammates_and_spawns() {
    use crate::game::arena::{Mode, Settings};
    for (mode, blue_team, protection, damage) in [
        (Mode::Deathmatch, 0, 0, true),
        (Mode::TeamDeathmatch, 2, 0, true),
        (Mode::TeamDeathmatch, 0, 0, false),
        (Mode::Deathmatch, 0, 10, false),
        (Mode::Tag, 0, 0, false),
    ] {
        let mut game = oracle::game(0, 0);
        arena(&mut game, 0x10);
        game.enable_coop(2).unwrap();
        game.configure_arena(Settings {
            mode,
            blue_team,
            protection_seconds: protection,
            respawn_seconds: 30,
            score_limit: 50,
            ..Default::default()
        })
        .unwrap();
        for slot in 0..2 {
            let id = game.player_actor(slot).unwrap();
            with_actor(&mut game, id, |actor, ctx, _| {
                actor.position = Position::new(0, 0, -800 * slot as i32);
                actor.rotation = [0; 3];
                actor.health = 1;
                actor.inventory[10] = 0;
                actor.enter(ctx, MOT_ENGAGE_STANCE, true);
                actor.map =
                    terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0)
                        .unwrap();
                ctx.scene.update(actor.root_model, actor.root(ctx.math));
            });
        }
        let victim = game.player_actor(1).unwrap();
        for frame in 0..60 {
            game.step_coop(&[
                Command {
                    buttons: if frame == 0 { crate::input::SQUARE } else { 0 },
                    ..Default::default()
                },
                Command::default(),
            ])
            .unwrap();
        }
        let state = &game.roster.arena.as_ref().unwrap().summary;
        assert_eq!(
            game.roster.get(victim).health == 0,
            damage,
            "{mode:?} team mask {blue_team} shield {protection}"
        );
        assert_eq!(state.players[0].kills, u32::from(damage));
        assert_eq!(state.players[1].deaths, u32::from(damage));
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; sword and released shuriken must transfer It only under their selected rule"]
fn tag_hits_use_actual_sword_and_projectile_damage_without_harming_players() {
    use crate::game::arena::{Mode, Settings, TagRule};
    for projectile in [false, true] {
        for rule in [TagRule::Sword, TagRule::AnyDamage] {
            let mut game = oracle::game(0, 0);
            arena(&mut game, 0x10);
            game.enable_coop(2).unwrap();
            game.configure_arena(Settings {
                mode: Mode::Tag,
                tag_rule: rule,
                protection_seconds: 0,
                score_limit: 999,
                ..Default::default()
            })
            .unwrap();
            for _ in 0..65 {
                game.step_coop(&[Command::default(); 2]).unwrap();
            }
            game.roster.arena.as_mut().unwrap().summary.it = Some(0);
            for slot in 0..2 {
                game.select_coop_player(slot).unwrap();
                game.hud.cursor = 1;
                let id = game.player_id;
                with_actor(&mut game, id, |actor, ctx, _| {
                    actor.position =
                        Position::new(0, 0, -(if projectile { 5000 } else { 800 }) * slot as i32);
                    actor.rotation = [0; 3];
                    actor.health = 100;
                    actor.inventory[1] = 5;
                    actor.enter(ctx, MOT_ENGAGE_STANCE, true);
                    actor.map =
                        terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0)
                            .unwrap();
                    ctx.scene.update(actor.root_model, actor.root(ctx.math));
                });
            }
            game.step_coop(&[Command::default(); 2]).unwrap();
            for tick in 0..50 {
                let buttons = if projectile {
                    if tick == 0 { crate::input::TRIANGLE } else { 0 }
                } else if tick == 0 {
                    crate::input::SQUARE
                } else {
                    0
                };
                game.step_coop(&[
                    Command {
                        buttons,
                        ..Default::default()
                    },
                    Command::default(),
                ])
                .unwrap();
            }

            assert_eq!(
                game.roster.arena.as_ref().unwrap().summary.it,
                Some(if !projectile || rule == TagRule::AnyDamage {
                    1
                } else {
                    0
                }),
                "{rule:?} projectile={projectile}"
            );
            for slot in 0..2 {
                assert_eq!(
                    game.roster.get(game.player_actor(slot).unwrap()).health,
                    100
                );
            }
        }
    }
}
