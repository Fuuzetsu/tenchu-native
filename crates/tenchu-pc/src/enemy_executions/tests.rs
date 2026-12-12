use super::*;
use tenchu_core::{
    actor::State, ai::programs::Idle, game::executions, input::SQUARE, math::Position,
};

fn slots(game: &Game, actor: usize) -> Vec<Option<(i16, usize)>> {
    game.roster
        .get(actor)
        .weapons
        .iter()
        .map(|slot| slot.as_ref().map(|w| (w.kind, w.model)))
        .collect()
}

fn ready(assets: &GameAssets<DiscSource>, hero: i16, kind: i16) -> (Game, usize) {
    let mut game = crate::session::Options {
        mission: if kind >= 0x60 { 9 } else { 2 },
        character: hero,
        ..Default::default()
    }
    .load(assets)
    .unwrap();
    // Reuse the isolated ACM floor from core oracle::flat_terrain.
    let mut bytes = vec![0u8; 48];
    bytes[2..4].copy_from_slice(&1i16.to_le_bytes());
    bytes[4..8].copy_from_slice(&32u32.to_le_bytes());
    for base in [8, 36] {
        for (i, value) in [-3000i16, -3000, 3000, 3000].into_iter().enumerate() {
            bytes[base + i * 2..base + i * 2 + 2].copy_from_slice(&value.to_le_bytes());
        }
    }
    bytes[44..46].copy_from_slice(&0x2000u16.to_le_bytes());
    bytes[46..48].copy_from_slice(&u16::MAX.to_le_bytes());
    game.mission.terrain = tenchu_assets::terrain::AreaMap::parse(bytes).unwrap();
    game = Game::new(
        game.mission,
        &tenchu_assets::executable::Executable::new(&assets.executable).unwrap(),
        hero,
        17,
    )
    .unwrap();
    game.events = Default::default();
    let enemy = *game
        .roster
        .order
        .iter()
        .find(|&&id| game.roster.get(id).kind == kind)
        .unwrap();
    for actor in game
        .roster
        .actors
        .iter_mut()
        .flatten()
        .filter(|a| a.id != game.player_id)
    {
        actor.attribute |= ATTR_SUSPEND;
    }
    for actor in game
        .roster
        .actors
        .iter()
        .flatten()
        .filter(|a| a.id != game.player_id && a.id != enemy)
    {
        for &part in &actor.parts {
            game.collision.remove(&mut game.scene, part);
        }
    }
    for item in &mut game.items.slots {
        game.collision.remove(&mut game.scene, item.model);
        item.behavior = tenchu_core::items::Behavior::Inactive;
    }
    game.teleport_player(Position::ZERO, true).unwrap();
    game.move_actor(enemy, Position::new(0, 0, 3000), 0, true)
        .unwrap();
    let actor = game.roster.get_mut(enemy);
    actor.attribute &= !(ATTR_SUSPEND | ATTR_CUSTOMAI);
    actor.setup_think(0).unwrap();
    actor.motion.change(
        MOT_STATE_DRAW,
        &game.mission.characters[actor.definition].motions,
        &game.mission.common_motions,
        &game.mission.clips,
    );
    actor.status = State::Transition;
    for _ in 0..90 {
        game.step(0).unwrap();
    }
    assert_ne!(game.roster.get(enemy).attribute & ATTR_WEAPON_DRAWN, 0);
    game.teleport_player(Position::ZERO, true).unwrap();
    let player = game.roster.get_mut(game.player_id);
    player.rotation = [0; 3];
    player.target = None;
    player.pad = Default::default();
    let root = player.root_model;
    game.move_actor(enemy, Position::new(0, 0, 3000), 0, true)
        .unwrap();
    let actor = game.roster.get_mut(enemy);
    actor.think.idle = Idle::Player;
    actor.attribute |= ATTR_SEARCH | 2;
    game.intelligence.alert = 300;
    game.intelligence.strain = 0;
    actor.target = Some(root);
    actor.pad = Default::default();
    (game, enemy)
}

#[test]
#[ignore = "requires TENCHU_DISC and TENCHU2_DISC; stowed victims keep their weapon slots and rendered grips through ordinary and all imported execution deaths"]
fn death_and_imported_executions_keep_sheathed_weapons() {
    use crate::visuals::{
        death::Deaths,
        interpolation::{Frame, Part},
    };
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let sources = crate::visuals::appearance::library::load_execution_sources(&disc).unwrap();
    let geometry = |game: &Game| {
        let player = game.player();
        let mut parts = std::collections::BTreeMap::new();
        crate::render_mesh::visit_character_parts(game, true, |key, geometry, _| {
            if let Part::Actor { root, model, .. } = key
                && root == player.root_model
                && player.weapons.iter().flatten().any(|w| w.model == model)
            {
                parts.insert(model, geometry.as_ptr() as usize);
            }
        });
        parts
    };
    for hero in 0..2 {
        for (&source_hero, source) in &sources {
            let (mut game, enemy) =
                ready(&assets, hero, if source_hero == 1 { 0x22 } else { 0x21 });
            crate::sheathing::configure(
                &mut game,
                &assets,
                tenchu_core::game::sheathing::Settings {
                    enabled: true,
                    ..Default::default()
                },
            )
            .unwrap();
            let player = game.player_id;
            game.roster
                .get_mut(player)
                .sheathing
                .as_mut()
                .unwrap()
                .input(true);
            for _ in 0..90 {
                game.step(0).unwrap();
            }
            game.roster
                .get_mut(player)
                .sheathing
                .as_mut()
                .unwrap()
                .input(false);
            // Only the fixture's attacker consumes Square; the victim receives no draw input.
            game.roster.get_mut(player).think.idle = Idle::None;
            assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN, 0);
            game.teleport_player(Position::ZERO, true).unwrap();
            game.roster.get_mut(player).rotation = [0; 3];
            game.move_actor(enemy, Position::new(0, 0, 800), 0, true)
                .unwrap();
            executions::install_imported(&mut game.mission, source, source_hero).unwrap();
            game.combat.executions.settings = Settings {
                chance: 100,
                variants: true,
                decapitation: 0,
                animations: if source_hero == 2 {
                    executions::Animations::Tenchu2Tatsumaru
                } else {
                    executions::Animations::Tenchu2Rikimaru
                },
                ..Default::default()
            };
            let ready = serde_json::to_vec(&game).unwrap();
            for style in 0..if source_hero == 0 { 8 } else { 7 } {
                let mut game: Game = serde_json::from_slice(&ready).unwrap();
                let weapons = slots(&game, player);
                let grips = geometry(&game);
                assert_eq!(grips.len(), if hero == 0 { 1 } else { 2 });
                if style == 7 {
                    let actor = game.roster.get_mut(player);
                    actor.health = 0;
                    actor.status = State::Dead;
                    actor.motion.change(
                        MOT_DEAD,
                        &game.mission.characters[actor.definition].motions,
                        &game.mission.common_motions,
                        &game.mission.clips,
                    );
                } else {
                    let seed = (0..1000)
                        .find(|&seed| tenchu_core::random::Random::new(seed).next15() % 7 == style)
                        .unwrap();
                    game.random = tenchu_core::random::Random::new(seed);
                    game.step(SQUARE).unwrap();
                    assert_eq!(
                        game.combat.executions.attacker,
                        Some(enemy),
                        "hero {hero}, source {source_hero}, style {style}: victim {:?}/{:x}, attacker {:?}/{:x}",
                        game.player().status,
                        game.player().motion.action,
                        game.roster.get(enemy).status,
                        game.roster.get(enemy).motion.action
                    );
                    assert_eq!(
                        game.player().motion.action,
                        MOT_DEAD_ENEMY_T2
                            + tenchu_core::game::moveset::stealth::enemy_offset(
                                source_hero,
                                style as i16
                            )
                    );
                }
                game.roster.get_mut(enemy).think.idle = Idle::None;
                let mut deaths = Deaths::load(&assets).unwrap();
                for tick in 0..400 {
                    game.step(0).unwrap();
                    deaths.tick(&game, 100).unwrap();
                    assert_eq!(
                        game.player().attribute & ATTR_WEAPON_DRAWN,
                        0,
                        "{hero}/{source_hero}/{style}/{tick}"
                    );
                    assert_eq!(slots(&game, player), weapons);
                    assert_eq!(geometry(&game), grips);
                    let actor = game.player();
                    for slot in 2..4 {
                        let Some((bone, mount)) = crate::sheathing::stowed_mount(actor, slot)
                        else {
                            continue;
                        };
                        let weapon = actor.weapons[slot].as_ref().unwrap();
                        let part = |model, kind| Part::Actor {
                            root: actor.root_model,
                            model,
                            kind,
                            inspection: true,
                        };
                        let body = Frame::transform(
                            deaths.frame.as_ref(),
                            part(actor.parts[bone], actor.mesh_kind),
                            actor.rendered[bone],
                        );
                        let grip = Frame::transform(
                            deaths.frame.as_ref(),
                            part(weapon.model, weapon.kind),
                            actor.rendered[bone].compose(&mount),
                        );
                        assert_eq!(grip, body.compose(&mount));
                    }
                }
                assert_eq!(game.player().health, 0);
                assert!(game.player().motion.loops < 0);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC and TENCHU2_DISC; all imported enemy pairs on both T1 heroes and ninja/demon bodies, independent player tables, audio, decapitation and saves"]
fn imported_enemy_execution_pairs() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let sources = crate::visuals::appearance::library::load_execution_sources(&disc).unwrap();
    for hero in 0..2 {
        for (&source_hero, source) in &sources {
            for &kind in if source_hero == 1 {
                &[0x22, 0x62][..]
            } else {
                &[0x21, 0x60, 0x61][..]
            } {
                let (game, enemy) = ready(&assets, hero, kind);
                let ready = serde_json::to_vec(&game).unwrap();
                for style in 0..7 {
                    let mut game: Game = serde_json::from_slice(&ready).unwrap();
                    executions::install_imported(&mut game.mission, source, source_hero).unwrap();
                    // Installing the player's other source must not replace the enemy's events/audio.
                    let player_source = &sources[&((source_hero + 1) % 3)];
                    game.set_imported_player_kills(Some(player_source)).unwrap();
                    let animations = if source_hero == 2 {
                        executions::Animations::Tenchu2Tatsumaru
                    } else {
                        executions::Animations::Tenchu2Rikimaru
                    };
                    game.combat.executions.settings = Settings {
                        chance: 100,
                        variants: true,
                        polearm_demon: kind == 0x61,
                        decapitation: if hero == 0 { 0 } else { 100 },
                        animations,
                        ..Default::default()
                    };
                    let seed = (0..1000)
                        .find(|&seed| tenchu_core::random::Random::new(seed).next15() % 7 == style)
                        .unwrap();
                    game.random = tenchu_core::random::Random::new(seed);
                    let kills = game.statistics.criticals;
                    let slots = game
                        .roster
                        .get(enemy)
                        .weapons
                        .iter()
                        .map(|slot| slot.as_ref().map(|w| (w.kind, w.model)))
                        .collect::<Vec<_>>();
                    game.step(SQUARE).unwrap();
                    game.roster.get_mut(enemy).think.idle = Idle::None;
                    assert_eq!(game.combat.executions.attacker, Some(enemy));
                    assert_eq!(
                        game.roster.get(enemy).motion.action,
                        MOT_ATTACK_ENEMY_T2
                            + tenchu_core::game::moveset::stealth::enemy_offset(
                                source_hero,
                                style as i16
                            )
                    );
                    assert_eq!(
                        game.player().motion.action,
                        MOT_DEAD_ENEMY_T2
                            + tenchu_core::game::moveset::stealth::enemy_offset(
                                source_hero,
                                style as i16
                            )
                    );
                    assert_eq!(game.player().health, 0);
                    let mut screams = 0;
                    let mut checkpoint = None;
                    let mut heard_imported = false;
                    for tick in 0..400 {
                        let attacker = game.roster.get(enemy);
                        let attack = attacker.motion.action;
                        let playing = game.combat.executions.attacker.is_some()
                            || (MOT_ATTACK_ENEMY_T2..=MOT_ATTACK_ENEMY_T2_LAST).contains(&attack);
                        let animating = playing
                            && attacker.status == State::Attack
                            && attacker.motion.loops == 0;
                        game.step(0).unwrap();
                        if animating {
                            assert_eq!(
                                game.roster.get(enemy).motion.action,
                                attack,
                                "execution interrupted: {hero}/{source_hero}/{style}/{tick}"
                            );
                        }
                        if !playing {
                            assert_eq!(game.intelligence.alert, 0);
                            assert!(
                                game.intelligence.strain > 0,
                                "KI must remain calm: {hero}/{source_hero}/{style}/{tick}"
                            );
                            assert!(game.hud.sprites.iter().any(|sprite| sprite.xy == [-134, 92]
                                && sprite.image == game.mission.images[46]));
                            assert_eq!(
                                game.roster.get(enemy).attribute & (ATTR_PHASE | ATTR_SEARCH),
                                0
                            );
                        }
                        assert_eq!(game.roster.get(enemy).pad.held, 0);
                        let sounds = game.audio_with_burning([], None).unwrap();
                        screams += sounds.iter().filter(|s| s.player_death.is_some()).count();
                        for sound in sounds
                            .iter()
                            .filter(|s| s.bank.is_some() && s.player_death.is_none())
                        {
                            let bank = sound.bank.as_ref().unwrap();
                            assert!(
                                std::sync::Arc::ptr_eq(bank, &source.sound.bank),
                                "enemy source bank must survive the player's different import"
                            );
                            heard_imported = true;
                        }
                        if tick == 45 {
                            checkpoint = Some(serde_json::to_vec(&game).unwrap());
                        }
                        if (hero == 0 || style == 1)
                            && kind < 0x60
                            && [0, 25, 80, 200].contains(&tick)
                            && let Some(path) = std::env::var_os("TENCHU_EXECUTION_REVIEW")
                        {
                            let path = std::path::PathBuf::from(path);
                            std::fs::create_dir_all(&path).unwrap();
                            std::fs::write(
                                path.join(format!("t2-{hero}-{source_hero}-{style}-{tick}.json")),
                                serde_json::to_vec(&game).unwrap(),
                            )
                            .unwrap();
                        }
                    }
                    assert!(
                        heard_imported,
                        "{hero}/{source_hero}/{style}/{kind:x}: action {:#x}, frame {}, loops {}, pair {:?}",
                        game.player().motion.action,
                        game.player().motion.count,
                        game.player().motion.loops,
                        game.combat.executions.attacker
                    );
                    assert_eq!(screams, 1, "{hero}/{source_hero}/{style}/{kind:x}");
                    assert_eq!(game.statistics.criticals, kills);
                    assert_eq!(game.combat.executions.attacker, None);
                    assert_eq!(
                        game.intelligence.action_halt,
                        tenchu_core::ai::Halt::StageEnd
                    );
                    assert!(game.player().motion.loops < 0);
                    let mut expected_slots: [_; 5] = slots.clone().try_into().unwrap();
                    if game.roster.get(enemy).attribute & ATTR_WEAPON_DRAWN == 0 {
                        tenchu_assets::weapon::Draw::gaisen(
                            game.mission.characters[game.roster.get(enemy).definition].weapon,
                        )
                        .swap(&mut expected_slots);
                    }
                    assert_eq!(
                        game.roster
                            .get(enemy)
                            .weapons
                            .iter()
                            .map(|slot| slot.as_ref().map(|w| (w.kind, w.model)))
                            .collect::<Vec<_>>(),
                        expected_slots,
                        "{hero}/{source_hero}/{style}/{kind:x}"
                    );
                    let attacker = game.roster.get(enemy);
                    assert!(
                        !(MOT_ATTACK_ENEMY_T2..=MOT_ATTACK_ENEMY_T2_LAST)
                            .contains(&attacker.motion.action),
                        "{hero}/{source_hero}/{style}/{kind:x}: attacker action {:#x}, frame {}, loops {}",
                        attacker.motion.action,
                        attacker.motion.count,
                        attacker.motion.loops
                    );
                    assert_eq!(
                        game.player().severed.as_ref().map(|s| s.index),
                        (hero == 1 && style == 1).then_some(2)
                    );
                    let mut restored: Game = serde_json::from_slice(&checkpoint.unwrap()).unwrap();
                    for _ in 46..400 {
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
}

#[test]
#[ignore = "requires both discs; interrupted T2 weapon hold/frozen root releases both actors"]
fn imported_enemy_execution_interrupts_frozen_root() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let sources = crate::visuals::appearance::library::load_execution_sources(&disc).unwrap();
    let (mut game, enemy) = ready(&assets, 0, 0x21);
    executions::install_imported(&mut game.mission, &sources[&2], 2).unwrap();
    game.combat.executions.settings = Settings {
        chance: 100,
        variants: true,
        animations: executions::Animations::Tenchu2Tatsumaru,
        ..Default::default()
    };
    let seed = (0..1000)
        .find(|&seed| tenchu_core::random::Random::new(seed).next15() % 7 == 2)
        .unwrap();
    game.random = tenchu_core::random::Random::new(seed);
    let weapons = slots(&game, enemy);
    game.step(SQUARE).unwrap();
    assert_ne!(slots(&game, enemy), weapons);
    game.roster.get_mut(enemy).think.idle = Idle::None;
    for _ in 0..200 {
        if game.player().motion.mask & 1 == 0 {
            break;
        }
        game.step(0).unwrap();
    }
    assert_eq!(game.player().motion.mask & 1, 0);
    assert_eq!(slots(&game, enemy), weapons);
    game.roster.get_mut(enemy).health = 0;
    game.step(0).unwrap();
    assert_eq!(game.combat.executions.attacker, None);
    assert_eq!(game.player().motion.action, MOT_DEAD);
    assert_ne!(game.player().motion.mask & 1, 0);
    assert_eq!(
        game.intelligence.action_halt,
        tenchu_core::ai::Halt::StageEnd
    );
    for _ in 0..240 {
        game.step(0).unwrap();
    }
    assert!(game.player().motion.loops < 0);
    assert_eq!(slots(&game, enemy), weapons);
}

#[test]
#[ignore = "requires both discs and an empty isolated TENCHU_T2_CONFIG; missing-disc fallback, import selection and self-contained saved pairs"]
fn imported_enemy_execution_configuration() {
    let config = std::path::PathBuf::from(
        std::env::var_os("TENCHU_T2_CONFIG").expect("use an isolated empty T2 config"),
    );
    assert!(crate::tenchu2::menu::known_discs().is_empty());
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let (mut game, _) = ready(&assets, 0, 0x21);
    let settings = Settings {
        chance: 100,
        animations: executions::Animations::Tenchu2Rikimaru,
        ..Default::default()
    };
    assert!(configure(&mut game, &assets, settings).is_err());
    restore(&mut game, &assets, settings).unwrap();
    assert_eq!(
        game.combat.executions.settings.animations,
        executions::Animations::Tenchu1
    );
    assert_eq!(game.combat.executions.settings.chance, 100);
    let disc = std::path::PathBuf::from(std::env::var_os("TENCHU2_DISC").unwrap());
    crate::tenchu2::menu::remember(&disc).unwrap();
    configure(&mut game, &assets, settings).unwrap();
    assert_eq!(game.combat.executions.settings, settings);
    std::fs::remove_file(config).unwrap();
    let saved = serde_json::to_vec(&game).unwrap();
    let mut game: Game = serde_json::from_slice(&saved).unwrap();
    for animations in [
        executions::Animations::Tenchu2Rikimaru,
        executions::Animations::Tenchu2Tatsumaru,
    ] {
        configure(
            &mut game,
            &assets,
            Settings {
                animations,
                ..settings
            },
        )
        .unwrap();
        assert_eq!(game.combat.executions.settings.animations, animations);
    }
}

#[test]
#[ignore = "requires both discs; imported enemy executions retain the death halt through game over"]
fn imported_enemy_execution_game_over() {
    use tenchu_core::{ai::Halt, game::events::Outcome};
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let sources = crate::visuals::appearance::library::load_execution_sources(&disc).unwrap();
    for (&hero, source) in &sources {
        let (game, enemy) = ready(&assets, 0, if hero == 1 { 0x22 } else { 0x21 });
        let ready = serde_json::to_vec(&game).unwrap();
        for style in 0..7 {
            let mut game: Game = serde_json::from_slice(&ready).unwrap();
            executions::install_imported(&mut game.mission, source, hero).unwrap();
            game.combat.executions.settings = Settings {
                chance: 100,
                variants: true,
                animations: if hero == 2 {
                    executions::Animations::Tenchu2Tatsumaru
                } else {
                    executions::Animations::Tenchu2Rikimaru
                },
                ..Default::default()
            };
            let seed = (0..1000)
                .find(|&seed| tenchu_core::random::Random::new(seed).next15() % 7 == style)
                .unwrap();
            game.random = tenchu_core::random::Random::new(seed);
            game.step(SQUARE).unwrap();
            assert_eq!(game.combat.executions.attacker, Some(enemy));
            game.roster.get_mut(enemy).think.idle = Idle::None;
            game.events = serde_json::from_value(serde_json::json!({
                "time":0, "outcome":"Running", "slots":[{"event":0,"target":game.player_id},null],
                "pending":null,"dying":false,"enabled":true
            }))
            .unwrap();
            assert_eq!(game.intelligence.action_halt, Halt::StageEnd);
            let mut halted = false;
            for tick in 0..600 {
                game.step(0).unwrap();
                if game.intelligence.action_halt == Halt::StageEnd {
                    halted = true;
                }
                if halted {
                    assert_eq!(
                        game.intelligence.action_halt,
                        Halt::StageEnd,
                        "hero {hero} style {style} tick {tick} player {:?} attacker {:?}",
                        game.player().motion,
                        game.roster.get(enemy).motion
                    );
                }
                if game.combat.executions.attacker.is_none()
                    && !(MOT_ATTACK_ENEMY_T2..=MOT_ATTACK_ENEMY_T2_LAST)
                        .contains(&game.roster.get(enemy).motion.action)
                {
                    assert_eq!(game.intelligence.alert, 0);
                    assert!(game.intelligence.strain > 0);
                }
                if game.events.outcome == Outcome::GameOver {
                    break;
                }
            }
            assert_eq!(
                game.events.outcome,
                Outcome::GameOver,
                "hero {hero} style {style}"
            );
            assert!(halted);
        }
    }
}
