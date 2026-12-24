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
#[ignore = "requires TENCHU_DISC; body collision is independent of teams and objective rules"]
fn player_body_collision_switch_covers_every_mode_and_team() {
    use crate::game::arena::{Mode, Settings};
    for mode in Mode::ALL {
        for enabled in [false, true] {
            let mut game = arena(3);
            game.configure_arena(Settings {
                mode,
                protection_seconds: 0,
                ..Default::default()
            })
            .unwrap();
            game.roster.coop_rules.as_mut().unwrap().player_collision = enabled;
            let bodies: Vec<_> = (0..3)
                .map(|slot| {
                    let id = game.player_actor(slot).unwrap();
                    game.select_coop_player(slot).unwrap();
                    game.teleport_player(Position::ZERO, true).unwrap();
                    game.scene.models[game.roster.get(id).parts[0]]
                        .conflict
                        .unwrap()
                })
                .collect();
            game.collision.compute(&mut game.scene).unwrap();
            for &other in &bodies[1..] {
                assert_ne!(game.collision.slots[bodies[0]].results[other], 0);
            }
            game.filter_coop_contacts();
            for &other in &bodies[1..] {
                for (a, b) in [(bodies[0], other), (other, bodies[0])] {
                    assert_eq!(game.collision.slots[a].results[b] != 0, enabled, "{mode:?}");
                }
            }
            if mode == Mode::CaptureTheFlag {
                let state = &mut game.roster.arena.as_mut().unwrap().summary;
                state.flags[1].position = Position::ZERO;
                for _ in 0..12 {
                    game.step_coop(&[Command::default(); 3]).unwrap();
                }
                assert!(
                    game.roster.arena.as_ref().unwrap().summary.flags[1]
                        .carrier
                        .is_some(),
                    "body collision must not disable flag pickup"
                );
            }
        }
    }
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

#[test]
#[ignore = "requires TENCHU_DISC; source mission triggers with any living co-op player, plus shared failure"]
fn mission_objectives_and_team_deaths_are_shared() {
    use crate::game::events::Outcome;
    for hero in 0..2 {
        for stage in 0..11 {
            let mut game = oracle::game(stage, hero);
            game.enable_coop(3).unwrap();
            // Exercise the disc's event graph, satisfying each original trigger
            // with player 3 (player 1 is dead). No cinematic or campaign save.
            game.roster.get_mut(game.player_actor(0).unwrap()).health = 0;
            for _ in 0..32 {
                game.stage_sequence().unwrap();
                if game.events.outcome == Outcome::Complete {
                    break;
                }
                let active: Vec<_> = game.events.active().collect();
                for (index, target) in active {
                    let event = game.mission.scripts.events[index].clone();
                    if (2..=3).contains(&event.id) {
                        continue;
                    }
                    let player = game.player_actor(2).unwrap();
                    let target = if event.target == 255 { player } else { target };
                    match event.mode {
                        1 => {
                            let actor = game.roster.get_mut(target);
                            actor.position =
                                Position::from_fn(|i| i32::from(event.bounds[i][0]) * 1000);
                        }
                        2 => game.roster.get_mut(target).attribute |= event.value as u16,
                        3 => {
                            game.roster.get_mut(target).status = State::from_source_id(event.value)
                        }
                        4 => game.roster.get_mut(target).motion.action = event.value,
                        5 => game.roster.get_mut(target).health = event.value,
                        6 => {
                            game.roster.get_mut(player).position = game.roster.get(target).position
                        }
                        7 => game.events.time = i32::from(event.value),
                        _ => {}
                    }
                }
            }
            assert_eq!(
                game.events.outcome,
                Outcome::Complete,
                "hero {hero} stage {stage}: {:?}",
                game.events
            );
            assert!(!game.cinematic.active);
        }
    }
    let mut game = arena(3);
    let ids = game.roster.players.clone();
    for &id in &ids[..2] {
        let actor = game.roster.get_mut(id);
        actor.health = 0;
        actor.status = State::Dead;
        actor.motion.loops = -1;
        actor.velocity = [0; 3];
    }
    game.stage_sequence().unwrap();
    assert_eq!(game.events.outcome, Outcome::Running);
    game.coop.as_mut().unwrap().players[2].connected = false;
    game.stage_sequence().unwrap();
    assert_eq!(
        game.events.outcome,
        Outcome::GameOver,
        "departed players do not keep a wiped team alive"
    );
}

#[test]
#[ignore = "requires TENCHU_DISC; projectile/explosion contacts, status effects and self damage"]
fn friendly_item_contacts_follow_their_category_and_owner() {
    use crate::{
        collision::{HIT, SOFT},
        items::{Behavior, Kind, Used, state},
    };
    for (kind, behavior) in [
        (Kind::Shuriken, 0),
        (Kind::Grenade, 1),
        (Kind::Caltrops, 2),
        (Kind::SleepingGas, 3),
    ] {
        for enabled in [false, true] {
            let mut game = arena(3);
            let owner = game.player_actor(0).unwrap();
            let victim = game.player_actor(1).unwrap();
            let mut rules = Rules::default();
            match kind {
                Kind::Shuriken => rules.projectiles = enabled,
                Kind::Grenade => rules.explosives = enabled,
                _ => rules.effects = enabled,
            }
            game.roster.coop_rules = Some(rules);
            let model = game.items.slots[0].model;
            game.scene.set_translation(model, Position::ZERO);
            let item = &mut game.items.slots[0];
            item.kind = kind;
            item.behavior = match behavior {
                0 => Behavior::Shuriken { owner },
                1 => Behavior::Fire(Used::new(owner, state::Fire::Burning)),
                2 => Behavior::Caltrops(Used::new(owner, state::Caltrops::Armed)),
                _ => Behavior::Sleep(Used::new(owner, state::Sleep::Flying)),
            };
            let hit = game.collision.insert(&mut game.scene, model).unwrap();
            game.collision.slots[hit].class = if behavior == 3 { SOFT } else { HIT };
            game.collision.slots[hit].size = [30000; 3];
            for &id in &game.roster.order {
                game.scene.models[game.roster.get(id).parts[0]].attribute |= crate::scene::COLLIDE;
            }
            game.collision.compute(&mut game.scene).unwrap();
            game.filter_coop_contacts();
            let body = game.scene.models[game.roster.get(victim).parts[0]]
                .conflict
                .unwrap();
            assert_eq!(
                game.collision.slots[body].results[hit] != 0,
                enabled,
                "{kind:?}"
            );
            let own_body = game.scene.models[game.roster.get(owner).parts[0]]
                .conflict
                .unwrap();
            assert_ne!(
                game.collision.slots[own_body].results[hit], 0,
                "own items still hurt"
            );
            game.roster.coop_rules.as_mut().unwrap().self_damage = false;
            game.filter_coop_contacts();
            assert_eq!(game.collision.slots[own_body].results[hit], 0);
            let enemy = game
                .roster
                .order
                .iter()
                .copied()
                .find(|id| !game.roster.players.contains(id))
                .unwrap();
            let enemy_body = game.scene.models[game.roster.get(enemy).parts[0]]
                .conflict
                .unwrap();
            assert_ne!(
                game.collision.slots[enemy_body].results[hit], 0,
                "enemy damage is unchanged"
            );
        }
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; smoke uses a radius query rather than damage contacts"]
fn friendly_smoke_respects_status_rules() {
    use crate::items::{Behavior, Kind, Used, state};
    for enabled in [false, true] {
        let mut game = arena(2);
        game.roster.coop_rules.as_mut().unwrap().effects = enabled;
        let owner = game.player_actor(0).unwrap();
        let victim = game.player_actor(1).unwrap();
        let position = game.roster.get(victim).position;
        let item = &mut game.items.slots[0];
        item.kind = Kind::SmokeBomb;
        item.behavior = Behavior::Smoke(Used::new(owner, state::Smoke::Emitting));
        item.count = 120;
        game.scene.set_translation(item.model, position);
        game.clock = 15;
        game.step_coop(&[Command::default(); 2]).unwrap();
        assert_eq!(
            game.roster.get(victim).motion.action == crate::ids::MOT_DAMAGE_CHOKE,
            enabled
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC"]
fn separated_partner_keeps_door_and_pitfall_contacts_active() {
    use tenchu_assets::misc::{Kind, Spawn};
    let mut game = arena(6);
    let actor = game.player_actor(5).unwrap();
    let position = game.roster.get(actor).position;
    let first = game.misc.objects.len();
    for kind in [
        Kind::Door {
            kind: 0,
            rotation: 0,
        },
        Kind::Pitfall {
            kind: 2,
            rotation: 0,
        },
    ] {
        game.misc.spawn(
            Spawn {
                record: 0,
                position: position.into(),
                kind,
            },
            &mut Context {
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
            },
        );
    }
    assert_eq!(game.misc.objects.len(), first + 2);
    let mut commands = [Command::default(); 6];
    game.clock = 9;
    game.step_coop(&commands).unwrap();
    assert!((game.camera.reference.x - position.x).abs() >= 15000);
    for object in &game.misc.objects[first..] {
        assert!(!object.paused);
        assert!(game.scene.models[object.model.unwrap()].conflict.is_some());
    }
    for command in &mut commands[1..] {
        command.disconnected = true;
    }
    game.clock = 19;
    game.step_coop(&commands).unwrap();
    for object in &game.misc.objects[first..] {
        assert!(object.paused);
        assert!(game.scene.models[object.model.unwrap()].conflict.is_none());
    }
}

#[test]
#[ignore = "requires TENCHU_DISC"]
fn bait_respects_the_status_effects_switch_and_still_reaches_guards() {
    use crate::items::{Behavior, Kind, RollingStatus, Used, state};
    for enabled in [false, true] {
        let mut game = arena(2);
        game.roster.coop_rules.as_mut().unwrap().effects = enabled;
        let owner = game.player_actor(0).unwrap();
        let partner = game.player_actor(1).unwrap();
        let guard = *game
            .roster
            .order
            .iter()
            .find(|id| !game.roster.players.contains(id))
            .unwrap();
        let p = game.roster.get(partner).position;
        game.roster.get_mut(guard).position = p.wrapping_add(Position::new(350, 0, 0));
        game.activate_coop().unwrap();
        let item = &mut game.items.slots[0];
        item.kind = Kind::PoisonedFood;
        item.behavior = Behavior::Poison(Used::new(owner, state::Poison::Bait));
        item.rolling.status = RollingStatus::Settled;
        game.scene.set_translation(item.model, p);
        game.clock = 2;
        game.step_coop_items(&[]).unwrap();
        assert_eq!(
            game.items.slots[0].poison.eater,
            Some(if enabled { partner } else { guard })
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC"]
fn targeting_ignores_only_teammates_protected_from_that_item() {
    use crate::items::{Behavior, Kind, Used, state};
    for (kind, enabled) in [
        (Kind::Gun, false),
        (Kind::Gun, true),
        (Kind::Lightning, false),
        (Kind::Lightning, true),
    ] {
        let mut game = arena(2);
        let rules = game.roster.coop_rules.as_mut().unwrap();
        rules.projectiles = enabled == (kind == Kind::Gun);
        rules.explosives = !rules.projectiles;
        let owner = game.player_actor(0).unwrap();
        let partner = game.player_actor(1).unwrap();
        let guard = *game
            .roster
            .order
            .iter()
            .find(|id| !game.roster.players.contains(id))
            .unwrap();
        for (actor, z) in [(partner, -2000), (guard, -4000)] {
            let a = game.roster.get_mut(actor);
            a.position = Position::new(0, 0, z);
            game.scene.update(a.root_model, a.root(&game.math));
        }
        game.activate_coop().unwrap();
        let expected = if enabled { partner } else { guard };
        let hit = game
            .scene
            .world(game.roster.get(expected).parts[0])
            .unwrap()
            .translation;
        let start = Position::new(0, -500, 0);
        let item = &mut game.items.slots[0];
        let model = item.model;
        item.kind = kind;
        item.lightning.start = start;
        item.count = 5;
        item.behavior = if kind == Kind::Gun {
            Behavior::Gun(Used::new(
                owner,
                state::Gun::Impact {
                    target: Position::new(0, -500, -12000),
                },
            ))
        } else {
            Behavior::Lightning(Used::new(owner, state::Lightning::Target))
        };
        game.scene.set_translation(model, start);
        game.step_coop_items(&[]).unwrap();
        assert_eq!(
            game.scene.models[model].local.translation, hit,
            "{kind:?} {enabled}"
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC"]
fn departure_stops_player_contacts_in_shared_missions() {
    let mut game = arena(3);
    let other = game.player_actor(1).unwrap();
    game.select_coop_player(1).unwrap();
    game.teleport_player(Position::ZERO, true).unwrap();
    let body = game.scene.models[game.roster.get(other).parts[0]]
        .conflict
        .unwrap();
    let lead = game.scene.models[game.roster.get(game.player_actor(0).unwrap()).parts[0]]
        .conflict
        .unwrap();
    let weapon = game.roster.get(other).parts[1];
    let hit = game.collision.insert(&mut game.scene, weapon).unwrap();
    let slot = &mut game.collision.slots[hit];
    slot.owner = Some(crate::collision::Owner::Actor(other));
    slot.class = crate::collision::HIT;
    slot.size = [3000; 3];
    game.roster.coop_rules.as_mut().unwrap().melee = true;
    game.collision.compute(&mut game.scene).unwrap();
    assert_ne!(game.collision.slots[lead].results[body], 0);
    assert_ne!(game.collision.slots[lead].results[hit], 0);
    let mut pads = [Command::default(); 3];
    pads[1].disconnected = true;
    game.step_coop(&pads).unwrap();
    assert_eq!(game.collision.slots[lead].results[body], 0);
    assert_eq!(game.collision.slots[body].results[lead], 0);
    assert_eq!(game.collision.slots[lead].results[hit], 0);
    assert_eq!(game.collision.slots[hit].count, 0);
    assert!(!game.visible.contains(&other));
}

#[test]
#[ignore = "requires TENCHU_DISC"]
fn departure_during_pickup_leaves_the_item_for_a_teammate() {
    use crate::items::{Behavior, Kind, state::Pickup};
    let mut game = arena(2);
    let partner = game.player_actor(1).unwrap();
    let position = game.roster.get(partner).position;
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
    game.items
        .stay(
            Kind::Medicine,
            position,
            &mut Actors::new(&mut game.roster),
            &mut ctx,
        )
        .unwrap();
    let mut pads = [Command::default(); 2];
    pads[1].buttons = input::UP;
    let collecting = |game: &Game| {
        game.items.slots.iter().any(|item| {
            matches!(item.behavior, Behavior::Pickup {
                phase: Pickup::Transfer { actor }, ..
            } if actor == partner)
        })
    };
    for _ in 0..60 {
        game.step_coop(&pads).unwrap();
        if collecting(&game) {
            break;
        }
    }
    assert!(collecting(&game));
    pads[1].disconnected = true;
    for _ in 0..12 {
        game.step_coop(&pads).unwrap();
    }
    let medicine = Kind::Medicine.index();
    assert_eq!(game.roster.get(partner).inventory[medicine], 0);
    game.select_coop_player(0).unwrap();
    game.teleport_player(position, true).unwrap();
    pads[0].buttons = input::UP;
    for _ in 0..60 {
        game.step_coop(&pads).unwrap();
        if game.player().inventory[medicine] != 0 {
            break;
        }
    }
    assert_eq!(game.player().inventory[medicine], 1);
}
