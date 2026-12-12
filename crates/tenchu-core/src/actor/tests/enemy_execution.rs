use super::*;
use crate::game::executions::{self, Settings};

fn ready(hero: i16, family: i16) -> (Game, usize) {
    ready_kind(hero, if family == 0 { 0x21 } else { 0x22 })
}

fn ready_kind(hero: i16, kind: i16) -> (Game, usize) {
    let family = executions::family(kind).unwrap();
    let mut game = oracle::game(if kind >= 0x60 { 6 } else { 1 }, hero);
    let think = game
        .roster
        .order
        .iter()
        .map(|&id| game.roster.get(id))
        .find(|a| a.kind == kind)
        .unwrap()
        .think;
    let enemy = arena(&mut game, kind);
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
        actor.think = think;
        actor.enter(ctx, MOT_ENGAGE_STANCE, true);
        actor.equip(ctx, true);
        actor.attribute |= ATTR_SEARCH | 2;
        actor.target = Some(world.roster.get(player).root_model);
        ctx.scene.update(actor.root_model, actor.root(ctx.math));
    });
    game.intelligence.alert = 300;
    game.intelligence.strain = 0;
    game.events = Default::default();
    game.combat.executions.settings = Settings {
        chance: 100,
        variants: true,
        ..Default::default()
    };
    (game, enemy)
}

#[test]
#[ignore = "requires TENCHU_DISC; solo and witnessed executions must finish both motions before calming guards"]
fn enemy_execution_keeps_the_attacker_committed_until_both_motions_finish() {
    for family in 0..2 {
        for variant in 0..3 {
            for witnessed in [false, true] {
                let (mut game, enemy) = ready(0, family);
                if witnessed {
                    with_actor(&mut game, enemy, |_, ctx, world| {
                        let id = world
                            .roster
                            .spawn(0x21, Position::new(6000, 0, 0), 0, ctx)
                            .unwrap();
                        let target = world.roster.get(world.player).root_model;
                        let witness = world.roster.get_mut(id);
                        witness.target = Some(target);
                        witness.attribute |= ATTR_CUSTOMAI | ATTR_SEARCH | 2;
                    });
                }
                let seed = (0..1000)
                    .find(|&seed| crate::random::Random::new(seed).next15() % 3 == variant)
                    .unwrap();
                game.random = crate::random::Random::new(seed);
                let action = with_actor(&mut game, enemy, |actor, ctx, world| {
                    let (action, movement) = actor.enemy_execution(ctx, world).unwrap().unwrap();
                    actor.enter(ctx, action, movement);
                    action
                });
                let mut completed = false;
                for tick in 0..480 {
                    let actor = game.roster.get(enemy);
                    let animating = actor.motion.action == action && actor.motion.loops == 0;
                    game.step(0).unwrap();
                    let actor = game.roster.get(enemy);
                    if animating {
                        assert_eq!(
                            actor.motion.action, action,
                            "attacker interrupted: {family}/{variant}/{witnessed}/{tick}"
                        );
                        assert_eq!(
                            actor.attribute & ATTR_PHASE,
                            2,
                            "attacker became unaware before finishing: {family}/{variant}/{witnessed}/{tick}"
                        );
                    }
                    completed |= actor.motion.action != action;
                }
                assert!(completed);
                assert_eq!(
                    game.roster.get(enemy).attribute
                        & (ATTR_PHASE | ATTR_SEARCH | ATTR_WEAPON_DRAWN),
                    0,
                    "final state {family}/{variant}/{witnessed}: {:?} {:x} {} {}",
                    game.roster.get(enemy).status,
                    game.roster.get(enemy).motion.action,
                    game.roster.get(enemy).motion.count,
                    game.roster.get(enemy).motion.loops
                );
                assert_eq!(game.intelligence.alert, 0);
                assert!(game.intelligence.strain > 0);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; all six source pairs execute either hero, settle, and survive checkpoint restoration"]
fn enemy_execution_pairs_finish_without_awarding_player_kills() {
    for hero in 0..=1 {
        for family in 0..=1 {
            for variant in 0..3 {
                let (mut game, enemy) = ready(hero, family);
                let player = game.player_id;
                let weapons = with_actor(&mut game, player, |actor, ctx, _| {
                    actor.equip(ctx, false);
                    actor
                        .weapons
                        .each_ref()
                        .map(|w| w.as_ref().map(|w| w.model))
                });
                let seed = (0..1000)
                    .find(|&seed| crate::random::Random::new(seed).next15() % 3 == variant)
                    .unwrap();
                game.random = crate::random::Random::new(seed);
                game.combat.executions.settings.decapitation = 100;
                // Ordinary death severing must not leak into non-rear execution variants.
                game.combat.dismemberment.player = true;
                game.combat.dismemberment.player_head = 100;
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
                let witness = with_actor(&mut game, enemy, |_, ctx, world| {
                    let id = world
                        .roster
                        .spawn(0x21, Position::new(6000, 0, 0), 1024, ctx)
                        .unwrap();
                    let target = world.roster.get(world.player).root_model;
                    let guard = world.roster.get_mut(id);
                    guard.target = Some(target);
                    guard.attribute |= ATTR_CUSTOMAI | ATTR_SEARCH | 2;
                    guard.equip(ctx, true);
                    guard.enter(ctx, MOT_CHASE, true);
                    guard.pad.held = crate::input::UP;
                    guard.pad.stream = [crate::input::SQUARE; 4];
                    guard.pad.hold_counter = (u32::from(crate::input::SQUARE) << 16) | 90;
                    guard.heard_alert = true;
                    id
                });
                let mut checkpoint = None;
                let mut screams = 0;
                let mut finished = false;
                for tick in 0..240 {
                    let playing = game
                        .combat
                        .executions
                        .playing(&game.roster, game.player().root_model);
                    game.step(0).unwrap();
                    assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN, 0);
                    assert_eq!(
                        game.player()
                            .weapons
                            .each_ref()
                            .map(|w| w.as_ref().map(|w| w.model)),
                        weapons
                    );
                    if !playing {
                        assert_eq!(game.intelligence.alert, 0);
                        assert!(
                            game.intelligence.strain > 0,
                            "KI must leave combat after execution"
                        );
                        assert_eq!(
                            game.hud.sprites.iter().any(|sprite| sprite.xy == [-134, 92]
                                && sprite.image == game.mission.images[46]),
                            game.intelligence.strain <= 20000,
                            "hero {hero}, family {family}, variant {variant}, tick {tick}"
                        );
                    }
                    for id in [enemy, witness] {
                        let guard = game.roster.get(id);
                        if !playing {
                            assert_eq!(guard.attribute & (ATTR_PHASE | ATTR_SEARCH), 0);
                            assert!(!guard.heard_alert);
                        }
                        assert_eq!(guard.pad.held, 0);
                        assert_eq!(guard.pad.hold_counter, 0);
                    }
                    screams += game
                        .audio_with_burning([], None)
                        .unwrap()
                        .iter()
                        .filter(|s| s.player_death.is_some())
                        .count();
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
                assert_eq!(screams, 1, "one death scream for {hero}/{family}/{variant}");
                assert_eq!(game.statistics.criticals, criticals);
                assert_eq!(game.combat.executions.attacker, None);
                assert_eq!(game.intelligence.action_halt, crate::ai::Halt::StageEnd);
                assert!(game.player().motion.loops < 0);
                assert_eq!(game.roster.get(witness).attribute & ATTR_WEAPON_DRAWN, 0);
                assert_eq!(game.roster.get(witness).status, State::Normal);
                assert_eq!(
                    game.player().severed.as_ref().map(|s| s.index),
                    (variant == 0).then_some(2)
                );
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
        assert_eq!(game.intelligence.action_halt, crate::ai::Halt::StageEnd);
        assert_eq!(game.player().target, None);
        for _ in 0..240 {
            game.step(0).unwrap();
        }
        assert!(game.player().motion.loops < 0);
        assert_eq!(game.intelligence.alert, 0);
        assert!(game.intelligence.strain > 0);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; disabled, invulnerable, frontal, airborne and scripted attacks retain health and RNG"]
fn enemy_execution_eligibility_preserves_source_defaults() {
    for scenario in 0..11 {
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
            9 => {
                use tenchu_assets::terrain::{AreaMap, Node};
                game.roster.get_mut(enemy).position.z = 3000;
                game.mission.terrain = AreaMap::from_nodes(vec![(
                    0,
                    vec![
                        Node {
                            y: -200,
                            dy: 0,
                            bounds: [-100, 100, 100, 200],
                            attributes: 0x2000,
                            division: u16::MAX,
                        },
                        Node {
                            y: 0,
                            dy: 0,
                            bounds: [-3000, -3000, 3000, 3000],
                            attributes: 0x2000,
                            division: u16::MAX,
                        },
                    ],
                )])
                .unwrap();
                game.cursor = terrain::Cursor::new(&game.mission.terrain);
            }
            10 => game.roster.get_mut(enemy).kind = 0x61,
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

#[test]
#[ignore = "requires TENCHU_DISC; execution reach has an exclusive boundary and preserves RNG on rejected attempts"]
fn enemy_execution_range_boundaries() {
    for percent in [25, 100, 300, 500] {
        for offset in [-1, 0, 1] {
            let (mut game, enemy) = ready(0, 0);
            game.combat.executions.settings.range_percent = percent;
            game.combat.executions.settings.variants = false;
            let width = game.mission.characters[game.roster.get(enemy).definition].width;
            let limit = (i32::from(width) + 1000) * i32::from(percent) / 100;
            // The original square-root lookup quantizes distance, even on one axis.
            let boundary = (0..limit * 2)
                .find(|&z| game.math.length(Position::new(0, 0, z)) >= limit)
                .unwrap();
            game.roster.get_mut(enemy).position.z = boundary + offset;
            let random = game.random;
            with_actor(&mut game, enemy, |actor, ctx, world| {
                assert_eq!(
                    actor.enemy_execution(ctx, world).unwrap().is_some(),
                    offset < 0,
                    "range {percent}%, offset {offset}"
                );
            });
            assert_eq!(game.random, random);
            assert_eq!(game.player().health == 0, offset < 0);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; real enemy attack decisions at melee range, immediate pose, death audio, decapitation and stage-end recovery"]
fn enemy_execution_normal_ai_reaches_game_over() {
    use crate::game::events::Outcome;
    for hero in 0..2 {
        for kind in [0x21, 0x22, 0x60, 0x61, 0x62] {
            for decapitation in [0, 100] {
                let (mut game, enemy) = ready_kind(hero, kind);
                game.combat.executions.settings.variants = false;
                game.combat.executions.settings.polearm_demon = kind == 0x61;
                game.combat.executions.settings.decapitation = decapitation;
                with_actor(&mut game, enemy, |actor, ctx, _| {
                    actor.position.z = 3000;
                    actor.previous = actor.position;
                    actor.attribute = ATTR_CUSTOMAI | ATTR_WEAPON_DRAWN | ATTR_SEARCH | 2;
                    ctx.scene.update(actor.root_model, actor.root(ctx.math));
                });
                let statistics = game.statistics.clone();
                let mut screams = 0;
                let mut started = None;
                let mut observed_death = false;
                let mut frames = 0;
                for tick in 0..600 {
                    let distance = game
                        .roster
                        .get(enemy)
                        .position
                        .wrapping_sub(game.player().position);
                    if game.death_wait_ticks() == Some(1)
                        && hero == 0
                        && kind == 0x60
                        && decapitation == 0
                    {
                        observed_death = true;
                        let mut observed: Game =
                            serde_json::from_value(serde_json::to_value(&game).unwrap()).unwrap();
                        observed.roster.get_mut(enemy).think.idle =
                            crate::ai::programs::Idle::Wander;
                        let start = observed.roster.get(enemy).position;
                        let mut moved = false;
                        for _ in 0..240 {
                            observed.observe_death().unwrap();
                            moved |= observed.roster.get(enemy).position != start;
                            assert_eq!(observed.intelligence.alert, 0);
                            assert!(observed.intelligence.strain > 0);
                            assert_eq!(observed.roster.get(enemy).attribute & ATTR_PHASE, 0);
                            assert_eq!(observed.death_wait_ticks(), Some(1));
                        }
                        assert!(
                            moved,
                            "Live death scene must still let the calm guard patrol"
                        );
                    }
                    let victim_frame = game.player().motion.count;
                    let severed = game.player().severed.is_some();
                    game.step(0).unwrap();
                    if !severed && game.player().severed.is_some() {
                        assert_eq!(
                            victim_frame,
                            if executions::family(kind) == Some(0) {
                                68
                            } else {
                                36
                            }
                        );
                    }
                    screams += game
                        .audio_with_burning([], None)
                        .unwrap()
                        .iter()
                        .filter(|s| s.player_death.is_some())
                        .count();
                    if started.is_none() && game.combat.executions.attacker == Some(enemy) {
                        game.events = serde_json::from_value(serde_json::json!({
                    "time": 0, "outcome": "Running", "slots": [{"event": 0, "target":game.player_id},null], "pending":null, "dying":false, "enabled":true
                })).unwrap();
                        started = Some(tick);
                        assert!(
                            game.math.length(distance) > 1400,
                            "execution must trigger beyond the old point-blank limit"
                        );
                        assert!(
                            game.player().motion.count > 0,
                            "publish the victim pose in the initiating tick"
                        );
                        assert!(
                            game.player()
                                .motion
                                .pose
                                .rotation
                                .iter()
                                .any(|r| *r != [0; 3])
                        );
                    }
                    if started.is_some() {
                        if [0, 1, 5, 20, 40, 80, 160].contains(&frames)
                            && decapitation == 0
                            && let Some(path) = std::env::var_os("TENCHU_EXECUTION_REVIEW")
                        {
                            let path = std::path::PathBuf::from(path);
                            std::fs::create_dir_all(&path).unwrap();
                            std::fs::write(
                                path.join(format!("startup-{hero}-{kind:x}-{frames}.json")),
                                serde_json::to_vec(&game).unwrap(),
                            )
                            .unwrap();
                        }
                        frames += 1;
                    }
                    if game.events.outcome == Outcome::GameOver {
                        break;
                    }
                }
                if hero == 0 && kind == 0x60 && decapitation == 0 {
                    assert!(
                        observed_death,
                        "Exercise live death observation before game over"
                    );
                }
                assert!(started.is_some(), "AI must initiate {hero}/{kind:x}");
                assert_eq!(game.events.outcome, Outcome::GameOver);
                assert_eq!(game.intelligence.action_halt, crate::ai::Halt::StageEnd);
                assert_eq!(game.combat.executions.attacker, None);
                assert_eq!(
                    game.player().severed.as_ref().map(|s| s.index),
                    (decapitation == 100).then_some(2)
                );
                assert_eq!(screams, 1);
                assert_eq!(
                    serde_json::to_value(&game.statistics).unwrap(),
                    serde_json::to_value(&statistics).unwrap()
                );
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; Mission 9 sword demon is eligible, polearm demon requires explicit opt-in"]
fn enemy_execution_mission_nine_uses_sword_demon() {
    let mut game = oracle::game(6, 0);
    let source = oracle::game(0, 0);
    executions::install(&mut game.mission, &source.mission, 0).unwrap();
    for (kind, weapon, eligible) in [(0x60, 0x1c, true), (0x61, 0x27, false), (0x61, 0x27, true)] {
        let character = game
            .mission
            .characters
            .iter()
            .find(|c| c.kind == kind)
            .unwrap();
        assert_eq!(character.weapon, weapon);
        assert!(
            character
                .motions
                .iter()
                .any(|m| m.action == MOT_ATTACK_STEALTH_BACK && m.clip >= 0)
        );
        let enemy = arena(&mut game, kind);
        game.combat.executions.settings = Settings {
            chance: 100,
            polearm_demon: kind == 0x61 && eligible,
            ..Default::default()
        };
        let player = game.player_id;
        with_actor(&mut game, player, |actor, ctx, _| {
            actor.rotation = [0; 3];
            ctx.scene.update(actor.root_model, actor.root(ctx.math));
        });
        with_actor(&mut game, enemy, |actor, ctx, _| {
            actor.position.z = 800;
            actor.map =
                terrain::vector(&ctx.mission.terrain, ctx.cursor, actor.position, 500, 0).unwrap();
            actor.equip(ctx, true);
            actor.enter(ctx, MOT_ENGAGE_STANCE, true);
        });
        let random = game.random;
        with_actor(&mut game, enemy, |actor, ctx, world| {
            assert_eq!(
                actor.enemy_execution(ctx, world).unwrap().is_some(),
                eligible
            );
        });
        assert_eq!(game.random, random);
        // Use a fresh live mission for the other enemy.
        game = oracle::game(6, 0);
        executions::install(&mut game.mission, &source.mission, 0).unwrap();
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; a guard can reuse the initial dog slot, while a live summoned dog stays protected"]
fn actor_editor_protects_live_dog_not_reused_slot() {
    let mut game = oracle::game(6, 0);
    let reused = game.items.dog_actor.unwrap();
    assert_eq!(game.roster.get(reused).kind, 0x60);
    game.editable_actor(reused).unwrap();
    game.kill_actor(reused).unwrap();
    assert_eq!(game.roster.get(reused).health, 0);
    let player = game.player_id;
    let dog = with_actor(&mut game, player, |_, ctx, world| {
        let id = world
            .roster
            .spawn(0xa9, Position::new(4000, 0, 0), 0, ctx)
            .unwrap();
        world.items.dog_actor = Some(id);
        id
    });
    assert!(game.editable_actor(dog).is_err());
    assert!(game.kill_actor(dog).is_err());
    assert!(game.roster.get(dog).health > 0);
}
