//! Staged feature scenes, driven through the real shared-world controllers.
use super::Scene;
use glam::Vec3;
use tenchu_core::{
    Result,
    game::{
        Game,
        arena::{Mode, Settings},
        coop::Command,
    },
    input,
    math::Position,
};

#[derive(Clone, Copy, Debug, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Feature {
    Squad,
    Coop,
    Duel,
    Flag,
    Tag,
    Hill,
    SwordTag,
    Escort,
}

pub fn setup(game: &mut Game, scene: &mut Scene, feature: Feature) -> Result<()> {
    let origin = staging_area(game)?;
    let guard = game
        .roster
        .order
        .iter()
        .copied()
        .find(|&id| game.roster.get(id).kind == 0x10);
    game.enable_coop(4)?;
    game.events = Default::default();
    let mode = match feature {
        Feature::Coop => Mode::Coop,
        Feature::Squad | Feature::Duel => Mode::TeamDeathmatch,
        Feature::Flag => Mode::CaptureTheFlag,
        Feature::Tag | Feature::SwordTag => Mode::Tag,
        Feature::Escort => Mode::Escort,
        Feature::Hill => Mode::TeamKingOfTheHill,
    };
    game.configure_arena(Settings {
        mode,
        blue_team: 0b1100,
        score_limit: 10,
        protection_seconds: 0,
        tag_rule: if feature == Feature::SwordTag {
            tenchu_core::game::arena::TagRule::Sword
        } else {
            Default::default()
        },
        ..Default::default()
    })?;
    let offsets = match feature {
        Feature::Flag => [[-1800, 0], [-2200, -1900], [2200, -1900], [2200, 1900]],
        Feature::Escort => [[-2500, -1000], [-2500, 1000], [2500, -3000], [2500, 3000]],
        Feature::Duel => [[-1200, -1200], [-1200, 1200], [1200, -1200], [1200, 1200]],
        Feature::Hill => [[-1300, -1300], [1300, -1300], [2600, 2600], [-2600, 2600]],
        _ => [[-1300, 1300], [-1300, -1300], [1300, 1300], [1300, -1300]],
    };
    for (slot, [x, z]) in offsets.into_iter().enumerate() {
        game.select_coop_player(slot)?;
        game.teleport_player(origin.wrapping_add(Position::new(x, 0, z)), true)?;
    }
    game.select_coop_player(0)?;
    if mode == Mode::Coop {
        for id in game.roster.order.clone() {
            if !game.roster.players.contains(&id) {
                game.roster.get_mut(id).attribute |= tenchu_core::ids::ATTR_SUSPEND;
            }
        }
        if feature == Feature::Coop {
            let id = guard.ok_or("Co-op showcase needs a sword guard")?;
            game.move_actor(id, origin, 0, true)?;
            game.roster.get_mut(id).health = 180;
            game.roster.get_mut(id).max_health = 180;
            scene.actor = Some(id);
            game.roster.keep_all_active = true;
        }
    }
    if let Some(state) = &mut game.roster.arena {
        state.summary.hill = origin;
        for (index, flag) in state.summary.flags.iter_mut().enumerate() {
            flag.base =
                origin.wrapping_add(Position::new(if index == 0 { -2200 } else { 2200 }, 0, 0));
            flag.position = flag.base;
        }
        state.summary.it = Some(0);
        if let Some(escort) = &mut state.summary.escort {
            escort.route = vec![
                origin.wrapping_add(Position::new(-3000, 0, 0)),
                origin.wrapping_add(Position::new(3000, 0, 0)),
            ];
            escort.position = escort.route[0];
            escort.distance = 0;
            escort.length = 6000;
            scene.actor = state.escort_actor;
        }
    }
    scene.player_start = origin;
    scene.target = Vec3::from(origin.to_array().map(|n| n as f32)) - Vec3::Y * 800.0;
    scene.distance = if feature == Feature::Coop {
        8000.0
    } else {
        10500.0
    };
    scene.pitch = -0.65;
    scene.yaw = -0.5;
    scene.names = ["Kage", "Yuki", "Ren", "Sora"].map(str::to_owned).to_vec();
    Ok(())
}

fn staging_area(game: &Game) -> Result<Position> {
    for &id in &game.roster.order {
        let origin = game.roster.get(id).position;
        let mut clear = true;
        for x in [-3000, 0, 3000] {
            for z in [-3000, 0, 3000] {
                let position = origin.wrapping_add(Position::new(x, 0, z));
                let mut cursor = tenchu_core::terrain::Cursor::new(&game.mission.terrain);
                let floor = tenchu_core::terrain::level(
                    &game.mission.terrain,
                    &mut cursor,
                    position.wrapping_add(Position::new(0, -1000, 0)),
                    0,
                )?;
                if floor == tenchu_core::terrain::NONE || (floor - origin.y).abs() > 100 {
                    clear = false;
                    break;
                }
                let probe = tenchu_core::terrain::vector(
                    &game.mission.terrain,
                    &mut cursor,
                    position,
                    600,
                    tenchu_core::terrain::STEP_DOWN,
                )?;
                if probe.attribute & 0x204 != 0 {
                    clear = false;
                    break;
                }
            }
        }
        if clear {
            return Ok(origin);
        }
    }
    Err("Multiplayer showcase needs a clear, level staging area".into())
}

fn toward(game: &Game, slot: usize, target: Position, stop: i32) -> Result<Command> {
    let actor = game.roster.get(game.player_actor(slot).unwrap());
    let delta = target.wrapping_sub(actor.position);
    let mut command = Command::default();
    if delta.x != 0 || delta.z != 0 {
        command.navigation.heading = Some(game.math.atan2(-delta.x, -delta.z)?);
    }
    if game.math.length_wide(Position::new(delta.x, 0, delta.z)) > stop {
        command.buttons = input::UP;
    }
    Ok(command)
}

pub fn advance(game: &mut Game, scene: &Scene, feature: Feature, tick: u64) -> Result<()> {
    let origin = scene.player_start;
    let mut commands = [Command::default(); 4];
    for (slot, command) in commands.iter_mut().enumerate() {
        match feature {
            Feature::Squad => {
                if tick < 60 {
                    *command = toward(game, slot, origin, 1500)?;
                }
                if (60..80).contains(&tick) && slot == 2 {
                    command.buttons |= input::CROSS;
                }
            }
            Feature::Coop => {
                let guard = game.roster.get(scene.actor.unwrap());
                if guard.health > 0 {
                    *command = toward(game, slot, guard.position, 1000)?;
                    if command.buttons == 0 && (tick + slot as u64 * 7) % 26 < 2 {
                        command.buttons |= input::SQUARE;
                    }
                }
            }
            Feature::Duel => {
                let other = game.roster.get(game.player_actor((slot + 2) % 4).unwrap());
                if other.health > 0 {
                    *command = toward(game, slot, other.position, 1000)?;
                    if command.buttons == 0 && (tick + slot as u64 * 9) % 28 < 2 {
                        command.buttons |= input::SQUARE;
                    }
                }
            }
            Feature::Flag if slot == 0 => {
                let state = &game.roster.arena.as_ref().unwrap().summary;
                if state.team_scores[0] == 0 {
                    let flag = usize::from(state.flags[1].carrier != Some(slot));
                    *command = toward(game, slot, state.flags[flag].base, 200)?;
                }
            }
            Feature::Tag | Feature::SwordTag => {
                let state = &game.roster.arena.as_ref().unwrap().summary;
                if state.it == Some(slot) {
                    let target = game
                        .roster
                        .get(game.player_actor((slot + 1) % 4).unwrap())
                        .position;
                    *command = toward(
                        game,
                        slot,
                        target,
                        if feature == Feature::SwordTag {
                            900
                        } else {
                            150
                        },
                    )?;
                    if feature == Feature::SwordTag && command.buttons == 0 && tick % 24 < 2 {
                        command.buttons |= input::SQUARE;
                    }
                }
            }
            Feature::Escort => {
                let npc = game
                    .roster
                    .arena
                    .as_ref()
                    .unwrap()
                    .summary
                    .escort
                    .as_ref()
                    .unwrap()
                    .position;
                let near = if slot < 2 {
                    !(125..205).contains(&tick)
                } else {
                    (35..215).contains(&tick)
                };
                let target = if near {
                    npc
                } else {
                    origin.wrapping_add(Position::new(
                        if slot < 2 { -3000 } else { 3000 },
                        0,
                        if slot % 2 == 0 { -4500 } else { 4500 },
                    ))
                };
                *command = toward(game, slot, target, if near { 1000 } else { 200 })?;
            }
            Feature::Hill => {
                let start = if slot < 2 { 20 } else { 130 };
                if tick > start {
                    *command = toward(game, slot, origin, 800)?;
                }
            }
            _ => {}
        }
    }
    game.step_coop(&commands)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires TENCHU_DISC; staged multiplayer scenes use real shared-world actions"]
    fn showcase_actions_reach_their_objectives() {
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        let mut player = super::super::Player::new(
            super::super::catalog::parse(include_bytes!("../../data/multiplayer-demos.json"))
                .unwrap(),
        );
        loop {
            let (mut game, _) = player.load_game(&assets, None, None).unwrap();
            let super::super::Feature::Multiplayer(feature) = player.clip().feature else {
                panic!()
            };
            let mut scene = Scene::default();
            setup(&mut game, &mut scene, feature).unwrap();
            let initial = game
                .roster
                .players
                .iter()
                .map(|&id| game.roster.get(id).position)
                .collect::<Vec<_>>();
            let mut tagged = false;
            for tick in 0..u64::from(player.clip().seconds) * 30 {
                advance(&mut game, &scene, feature, tick).unwrap();
                tagged |= game
                    .roster
                    .arena
                    .as_ref()
                    .is_some_and(|s| s.summary.it != Some(0));
            }
            eprintln!(
                "{feature:?}: origin {:?}, positions {:?}, arena {:?}",
                scene.player_start,
                game.roster
                    .players
                    .iter()
                    .map(|&id| (game.roster.get(id).position, game.roster.get(id).health))
                    .collect::<Vec<_>>(),
                game.roster.arena.as_ref().map(|s| (
                    s.summary.team_scores,
                    s.summary.it,
                    s.summary.escort.as_ref().map(|e| (e.distance, e.status))
                ))
            );
            match feature {
                Feature::Squad => assert!(
                    game.roster
                        .players
                        .iter()
                        .enumerate()
                        .any(|(slot, &id)| game.roster.get(id).position != initial[slot])
                ),
                Feature::Coop => assert!(game.roster.get(scene.actor.unwrap()).health < 180),
                Feature::Duel => assert!(
                    game.roster
                        .players
                        .iter()
                        .any(|&id| game.roster.get(id).health < 100)
                ),
                Feature::Flag => {
                    assert!(game.roster.arena.as_ref().unwrap().summary.team_scores[0] > 0)
                }
                Feature::Tag | Feature::SwordTag => assert!(tagged),
                Feature::Escort => assert!(
                    game.roster
                        .arena
                        .as_ref()
                        .unwrap()
                        .summary
                        .escort
                        .as_ref()
                        .unwrap()
                        .distance
                        > 0
                ),
                Feature::Hill => {
                    assert!(game.roster.arena.as_ref().unwrap().summary.team_scores[0] > 0)
                }
            }
            if !player.next() {
                break;
            }
        }
    }
}
