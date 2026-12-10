use super::*;
use crate::game::executions::{self, Settings};

fn ready(hero: i16, family: i16) -> (Game, usize) {
    let mut game = oracle::game(1, hero);
    let enemy = arena(&mut game, if family == 0 { 0x21 } else { 0x22 });
    let source = oracle::game(0, family);
    executions::install(&mut game.mission, &source.mission, family).unwrap();
    let player = game.player_id;
    with_actor(&mut game, player, |actor, ctx, _| {
        actor.rotation = [0; 3];
        actor.enter(ctx, MOT_NORMAL, true);
        actor.pad = Default::default();
        ctx.scene.update(actor.root_model, actor.root(ctx.math));
    });
    with_actor(&mut game, enemy, |actor, ctx, world| {
        actor.position = Position::new(0, 0, 800);
        actor.previous = actor.position;
        actor.rotation = [0; 3];
        actor.velocity = [0; 3];
        actor.map =
            terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0).unwrap();
        actor.enter(ctx, MOT_ENGAGE_STANCE, true);
        actor.equip(ctx, true);
        actor.target = Some(world.roster.get(player).root_model);
        ctx.scene.update(actor.root_model, actor.root(ctx.math));
    });
    game.events = Default::default();
    game.combat.executions.settings = Settings {
        chance: 100,
        variants: true,
    };
    (game, enemy)
}

#[test]
#[ignore = "requires TENCHU_DISC; all six source pairs execute either hero, settle, and survive checkpoint restoration"]
fn enemy_execution_pairs_finish_without_awarding_player_kills() {
    for hero in 0..=1 {
        for family in 0..=1 {
            for variant in 0..3 {
                let (mut game, enemy) = ready(hero, family);
                let seed = (0..1000)
                    .find(|&seed| crate::random::Random::new(seed).next15() % 3 == variant)
                    .unwrap();
                game.random = crate::random::Random::new(seed);
                let criticals = game.statistics.criticals;
                with_actor(&mut game, enemy, |actor, ctx, world| {
                    let action = actor
                        .attack_input(ctx, world, crate::input::SQUARE, None)
                        .unwrap()
                        .expect("eligible rear attack");
                    assert_eq!(
                        action.0,
                        MOT_ATTACK_STEALTH_BACK + family * 3 + variant as i16
                    );
                    assert!(actor.enter(ctx, action.0, action.1));
                });
                assert_eq!(
                    game.player().motion.action,
                    MOT_DEAD_STEALTH_BACK + family * 3 + variant as i16
                );
                assert_eq!(game.player().health, 0);
                let mut checkpoint = None;
                let mut finished = false;
                for tick in 0..240 {
                    game.step(0).unwrap();
                    if !finished {
                        assert_eq!(
                            game.player().motion.action,
                            MOT_DEAD_STEALTH_BACK + family * 3 + variant as i16
                        );
                        finished = game.player().motion.loops < 0;
                    }
                    if tick == 40
                        && let Some(path) = std::env::var_os("TENCHU_EXECUTION_REVIEW")
                    {
                        let path = std::path::PathBuf::from(path);
                        std::fs::create_dir_all(&path).unwrap();
                        std::fs::write(
                            path.join(format!("pair-{hero}-{family}-{variant}.json")),
                            serde_json::to_vec(&game).unwrap(),
                        )
                        .unwrap();
                    }
                    if tick == 20 {
                        checkpoint = Some(serde_json::to_vec(&game).unwrap());
                    }
                }
                assert_eq!(game.statistics.criticals, criticals);
                assert_eq!(game.combat.executions.attacker, None);
                assert_eq!(game.intelligence.action_halt, crate::ai::Halt::Running);
                assert!(game.player().motion.loops < 0);
                let mut restored: Game = serde_json::from_slice(&checkpoint.unwrap()).unwrap();
                for _ in 21..240 {
                    restored.step(0).unwrap();
                }
                assert_eq!(
                    serde_json::to_value(&game).unwrap(),
                    serde_json::to_value(&restored).unwrap()
                );
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; an interrupted enemy pair releases the action halt and finishes the player's death"]
fn enemy_execution_interruption_releases_the_pair() {
    for scenario in 0..3 {
        let (mut game, enemy) = ready(1, 0);
        with_actor(&mut game, enemy, |actor, ctx, world| {
            let (motion, reset) = actor
                .attack_input(ctx, world, crate::input::SQUARE, None)
                .unwrap()
                .unwrap();
            actor.enter(ctx, motion, reset);
        });
        for _ in 0..10 {
            game.step(0).unwrap();
        }
        let attacker = game.roster.get_mut(enemy);
        match scenario {
            0 => attacker.health = 0,
            1 => attacker.status = State::Damaged,
            2 => attacker.position.y -= 1,
            _ => unreachable!(),
        }
        let player = game.player_id;
        with_actor(&mut game, player, |actor, ctx, world| {
            assert_eq!(actor.dead(ctx, world).unwrap(), Some((MOT_DEAD, true)));
            actor.enter(ctx, MOT_DEAD, true);
        });
        assert_eq!(game.combat.executions.attacker, None);
        assert_eq!(game.intelligence.action_halt, crate::ai::Halt::Running);
        assert_eq!(game.player().target, None);
        for _ in 0..240 {
            game.step(0).unwrap();
        }
        assert!(game.player().motion.loops < 0);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; disabled, invulnerable, frontal, airborne and scripted attacks retain health and RNG"]
fn enemy_execution_eligibility_preserves_source_defaults() {
    for scenario in 0..9 {
        let (mut game, enemy) = ready(0, 0);
        let player = game.player_id;
        match scenario {
            0 => game.combat.executions.settings.chance = 0,
            1 => game.roster.get_mut(player).invulnerable = true,
            2 => game.roster.get_mut(player).rotation[1] = 2048,
            3 => game.roster.get_mut(enemy).rotation[1] = 2048,
            4 => game.roster.get_mut(player).map.height = 1,
            5 => game.roster.get_mut(enemy).map.angle_low = 1,
            6 => game.roster.get_mut(player).scripted = true,
            7 => game.roster.get_mut(enemy).kind = 0x20,
            8 => game.roster.get_mut(enemy).position.z = 6000,
            _ => unreachable!(),
        }
        let random = game.random;
        let health = game.player().health;
        with_actor(&mut game, enemy, |actor, ctx, world| {
            assert_eq!(
                actor.enemy_execution(ctx, world).unwrap(),
                None,
                "scenario {scenario}"
            );
        });
        assert_eq!(game.random, random);
        assert_eq!(game.player().health, health);
    }
}
