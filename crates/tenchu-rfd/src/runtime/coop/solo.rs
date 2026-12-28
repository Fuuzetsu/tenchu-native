use super::*;
use crate::campaign::MULTIPLAYER_STAGES;

pub(super) fn solo_stage(stage: u8, hero: Hero) -> Result<Box<Game<Source>>> {
    solo_fighter(stage, hero, None)
}

fn solo_fighter(stage: u8, hero: Hero, fighter: Option<u32>) -> Result<Box<Game<Source>>> {
    let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
    game.advance_to_title()?;
    game.set_tweaks(crate::Tweaks {
        movesets: [fighter, None],
        ..Default::default()
    });
    let mission = Mission {
        hero,
        stage,
        ..Default::default()
    };
    game.start_solo_multiplayer(mission)?;
    fixtures::wait_for_mission(&mut game, mission)?;
    for _ in 0..210 {
        solo_tick(&mut game, 0)?;
    }
    Ok(game)
}

fn solo_tick(game: &mut Game<Source>, buttons: u16) -> Result<()> {
    game.tick([
        Some(Pad {
            buttons,
            ..Default::default()
        }),
        None,
        None,
        None,
    ])
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn unlocked_title_offers_solo_without_a_second_pad() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.advance_to_title()?;
    game.set_multiplayer_unlocked(true);
    for tick in 0..600 {
        let state = game.state();
        let buttons = match (tick % 20, state.title_phase) {
            (0, 1) => Pad::START,
            (0, 4) if state.title_cursor == 0 => Pad::DOWN,
            (0, 3 | 4) => Pad::A,
            _ => 0,
        };
        solo_tick(&mut game, buttons)?;
        if game.take_solo_request() {
            assert_eq!(game.state().title_cursor, 1);
            assert!(!game.take_solo_request());
            assert!(!game.take_save_change());
            return Ok(());
        }
    }
    Err("The one-pad multiplayer menu was unavailable".into())
}

fn verdict(game: &mut Game<Source>, expected: i32, button: u16) -> Result<()> {
    let stage = game.state().stage;
    let mut seen = false;
    for tick in 0..1800 {
        let s = *game.state();
        if s.mode == 11 && !seen {
            let scene = session(game);
            let result = task(&scene, &[call::UPDATE_MISSION_VERDICT]);
            assert_eq!(
                scene.ram.read::<i32>(result + 36)?,
                expected,
                "stage {stage}"
            );
            seen = true;
        }
        if seen
            && ((button == Pad::B && s.mode == 1 && s.title_phase == 1)
                || (button == Pad::A && s.playing() && s.mission_time >= 210))
        {
            assert_eq!(s.mode, if button == Pad::A { 3 } else { 1 });
            if button == Pad::A {
                assert_eq!(s.stage, stage);
                assert!(s.players[0].health > 0.);
                assert_eq!(s.player_ports, [0, -2]);
                assert!(s.actors > 0);
            }
            return Ok(());
        }
        assert!(
            !matches!(s.mode, 6 | 14),
            "Campaign result on stage {stage}"
        );
        solo_tick(
            game,
            if s.mode == 11 && tick % 20 == 0 {
                button
            } else {
                0
            },
        )?;
        assert!(!game.take_save_change());
    }
    Err(format!(
        "Stage {stage} did not finish, mode {} phase {}",
        game.state().mode,
        game.state().phase
    ))
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_defeat_can_retry_and_leave_the_same_arena() -> Result<()> {
    let mut game = solo_stage(10, Hero::Ayame)?;
    game.defeat_player()?;
    verdict(&mut game, -1, Pad::A)?;
    game.kill_actor(0)?;
    verdict(&mut game, 1, Pad::B)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_collection_uses_the_only_inventory() -> Result<()> {
    let mut game = solo_stage(23, Hero::Tesshu)?;
    for i in 0..game.state().actors {
        game.kill_actor(i)?;
    }
    for _ in 0..300 {
        solo_tick(&mut game, 0)?;
    }
    let mut s = session(&mut game);
    let actor = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let manager = s.ram.read::<u32>(data::ITEM_MANAGER)?;
    let mut item = s.ram.read::<u32>(manager + 32)?;
    let mut count = 0;
    while item != 0 {
        if s.ram.read::<i16>(item + 132)? == 10051 {
            items::pickup::collect(
                &mut s.ram,
                actor,
                item,
                data::EXTRA_ITEMS,
                data::MISSION_STATS,
            )?;
            count += 1;
        }
        item = s.ram.read(item + 16)?;
    }
    assert_eq!(count, 6);
    verdict(&mut game, 1, Pad::B)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_five_rounds_spawn_and_finish_without_a_partner() -> Result<()> {
    for fighter in [None, Some(89)] {
        let mut game = solo_fighter(21, Hero::Rikimaru, fighter)?;
        let event = task(&session(&mut game), &[call::UPDATE_CLEAR_EVENT]);
        for wave in 0..5 {
            for _ in 0..700 {
                if game.state().actors == 2 * (wave + 1)
                    && session(&mut game).ram.read::<i16>(event + 68)? == 7
                {
                    break;
                }
                solo_tick(&mut game, 0)?;
            }
            assert_eq!(game.state().actors, 2 * (wave + 1));
            assert_eq!(session(&mut game).ram.read::<i16>(event + 68)?, 7);
            if fighter.is_some() {
                // Chimera also appears in round three. Its bank must remain
                // live after the last replacement drops that pair.
                assert_eq!(game.state().players[0].model, 19);
                let before = game.player_animation(0).unwrap().frame;
                for _ in 0..5 {
                    solo_tick(&mut game, 0)?;
                }
                assert_ne!(
                    game.player_animation(0).unwrap().frame,
                    before,
                    "wave {wave}"
                );
            }
            game.kill_actor(wave * 2)?;
            game.kill_actor(wave * 2 + 1)?;
        }
        verdict(&mut game, 1, Pad::B)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_goals_finish_without_entering_campaign_results() -> Result<()> {
    for stage in [13, 20, 22, 24, 25] {
        let mut game = solo_stage(stage, Hero::Tesshu)?;
        if stage == 24 {
            let mut s = session(&mut game);
            let actor = s.ram.read::<u32>(data::STAGE_ACTORS)?;
            let [x, z] = s.host.files.objectives.escort[7];
            position::pair(&mut s.ram, actor, [x, -500., z, 0.])?;
        } else {
            for i in 0..game.state().actors {
                game.kill_actor(i)?;
            }
            if stage == 22 {
                let mut s = session(&mut game);
                s.put(data::MISSION_STATS + 8, 9u16)?;
                s.put(data::MISSION_STATS + 10, 0u16)?;
            }
        }
        verdict(&mut game, 1, Pad::B)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_arena_opponent_can_find_and_damage_the_player() -> Result<()> {
    let mut game = solo_stage(11, Hero::Rikimaru)?;
    let guard = *game.actors().iter().find(|a| a.slot == 0).unwrap();
    game.move_player(
        0,
        [
            guard.position[0] - guard.heading.sin() * 100.,
            guard.position[1],
            guard.position[2] - guard.heading.cos() * 100.,
        ],
    )?;
    let initial = game.state().players[0].health;
    let mut targeted = false;
    for _ in 0..900 {
        solo_tick(&mut game, 0)?;
        let s = session(&mut game);
        let enemy = s.ram.read::<u32>(data::STAGE_ACTORS)?;
        let player = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
        targeted |= s.ram.read::<u32>(enemy + 1268)? == player;
        if targeted && game.state().players[0].health < initial {
            return Ok(());
        }
    }
    Err(format!("Guard did not attack, targeted = {targeted}"))
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_stealth_mission_fails_on_alert() -> Result<()> {
    let mut game = solo_stage(25, Hero::Rikimaru)?;
    let mut s = session(&mut game);
    let event = task(&s, &[call::UPDATE_CLEAR_EVENT]);
    s.put(data::STAGE_ACTORS + 666, 8u16)?;
    s.callback(call::UPDATE_CLEAR_EVENT, event)?;
    verdict(&mut game, -1, Pad::B)
}

fn solo_maps(hero: Hero) -> Result<()> {
    for stage in MULTIPLAYER_STAGES.into_iter().flatten() {
        let mut game = solo_stage(stage, hero)?;
        let state = *game.state();
        assert_eq!(state.flags & (1 << 26), 0);
        assert!(game.frame().commands.iter().any(|command| {
            matches!(command, crate::Command::Draw(draw)
                if draw.device.viewport == [0, 0, 640, 480] && draw.device.render[143] != 0)
        }));
        let s = session(&mut game);
        assert_eq!(
            s.host
                .files
                .hud
                .multiplayer
                .stages
                .map(|row| row.map(|v| v as u8)),
            MULTIPLAYER_STAGES
        );
        assert_eq!(s.ram.read::<u32>(data::PLAYER_ACTORS + 4)?, 0);
        assert_eq!(s.ram.read::<u32>(data::CONTROL_LOCKS)? & 7, 0);
        let obj = task(&s, &[call::UPDATE_CLEAR_EVENT]);
        assert_eq!(
            s.ram.read::<i16>(obj + 68)?,
            if stage == 21 { 7 } else { 2 }
        );
        assert!(state.actors > 0);
        for _ in 0..30 {
            game.tick([
                Some(Pad {
                    left: [0, 24000],
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
        }
        assert_ne!(
            state.players[0].position,
            game.state().players[0].position,
            "{hero:?} {stage}"
        );
        assert!(!game.take_save_change());
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_maps_rikimaru() -> Result<()> {
    solo_maps(Hero::Rikimaru)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_maps_ayame() -> Result<()> {
    solo_maps(Hero::Ayame)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn solo_maps_tesshu() -> Result<()> {
    solo_maps(Hero::Tesshu)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn custom_waves_mixed_roster_and_duplicates() -> Result<()> {
    use crate::waves::{self, Enemy, PROFILES, Wave};
    let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
    let mut mission = waves::Mission {
        waves: std::iter::once(Wave {
            scale: Default::default(),
            enemies: vec![Enemy::new(46); 6],
        })
        .chain(PROFILES.chunks(3).map(|group| Wave {
            scale: Default::default(),
            enemies: group.iter().map(|p| Enemy::new(p.kind)).collect(),
        }))
        .chain(std::iter::once(Wave {
            scale: Default::default(),
            enemies: vec![Enemy::new(33)],
        }))
        .collect(),
        ..Default::default()
    };
    mission.scale.hp = 200;
    // Fill all 60 waves and the total 120 enemy budget.
    while mission.waves.len() < waves::MAX_WAVES {
        let size = if mission.total() + waves::MAX_WAVES - mission.waves.len() < waves::MAX_ENEMIES
        {
            2
        } else {
            1
        };
        mission.waves.push(Wave {
            scale: Default::default(),
            enemies: vec![Enemy::new(46); size],
        });
    }
    assert_eq!(mission.total(), waves::MAX_ENEMIES);
    for wave in &mut mission.waves {
        for (i, enemy) in wave.enemies.iter_mut().enumerate() {
            enemy.hp = Some(25 + i as u16);
            enemy.damage = Some(0);
        }
    }
    game.start_waves(mission.clone(), Some((Hero::Rikimaru, 1)))?;
    fixtures::wait_for_mission(
        &mut game,
        Mission {
            hero: Hero::Rikimaru,
            stage: 21,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    let event = task(&session(&mut game), &[call::UPDATE_CLEAR_EVENT]);
    let mut slot = 0;
    for (index, wave) in mission.waves.iter().enumerate() {
        for _ in 0..700 {
            if game.state().actors == slot + wave.enemies.len() as i32
                && session(&mut game).ram.read::<i16>(event + 68)? == 7
            {
                break;
            }
            solo_tick(&mut game, 0)?;
        }
        assert_eq!(game.wave_progress(), Some((&mission, index + 1)));
        assert_eq!(
            session(&mut game).ram.read::<i16>(event + 68)?,
            7,
            "wave {index}"
        );
        for (i, enemy) in wave.enemies.iter().enumerate() {
            let s = session(&mut game);
            let a = s.ram.read::<u32>(data::STAGE_ACTORS + slot as u32 * 4)?;
            assert_eq!(s.ram.read::<u8>(s.ram.read::<u32>(a + 816)?)?, enemy.kind);
            assert_eq!(s.ram.read::<f32>(a + 80)?, (25 + i) as f32 * 2.);
            game.kill_actor(slot)?;
            slot += 1;
            solo_tick(&mut game, 0)?;
        }
    }
    verdict(&mut game, 1, Pad::B)?;
    assert!(game.wave_progress().is_none());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn custom_waves_damage_and_retry() -> Result<()> {
    use crate::waves::{self, Enemy};
    let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
    let mut mission = waves::Mission::default();
    mission.waves.truncate(1);
    let mut guard = Enemy::new(46);
    guard.damage = Some(12);
    guard.scale.damage = 50;
    guard.hp = Some(151);
    mission.scale.damage = 200;
    mission.waves[0].scale.damage = 75;
    mission.waves[0].enemies = vec![guard];
    game.start_waves(mission.clone(), Some((Hero::Ayame, 1)))?;
    fixtures::wait_for_mission(
        &mut game,
        Mission {
            hero: Hero::Ayame,
            stage: 21,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    let ready = |game: &mut Game<Source>| -> Result<()> {
        let event = task(&session(game), &[call::UPDATE_CLEAR_EVENT]);
        for _ in 0..700 {
            if session(game).ram.read::<i16>(event + 68)? == 7 {
                return Ok(());
            }
            solo_tick(game, 0)?;
        }
        Err("Wave did not start".into())
    };
    ready(&mut game)?;
    let guard = game.actors()[0];
    game.move_player(
        0,
        [
            guard.position[0] - guard.heading.sin() * 100.,
            guard.position[1],
            guard.position[2] - guard.heading.cos() * 100.,
        ],
    )?;
    let hp = game.state().players[0].health;
    for _ in 0..900 {
        solo_tick(&mut game, 0)?;
        if game.state().players[0].health < hp {
            break;
        }
    }
    assert_eq!(hp - game.state().players[0].health, 9.);
    for _ in 0..120 {
        let s = session(&mut game);
        let actor = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
        if s.ram.read::<u32>(actor + 796)? & 0x2000 == 0 {
            break;
        }
        solo_tick(&mut game, 0)?;
    }
    game.defeat_player().map_err(|e| format!("defeat: {e}"))?;
    verdict(&mut game, -1, Pad::A)?;
    ready(&mut game)?;
    assert_eq!(game.wave_progress(), Some((&mission, 1)));
    assert_eq!(game.actors()[0].maximum, 151.);
    game.kill_actor(0)?;
    verdict(&mut game, 1, Pad::B)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; reported five-round start and rematch"]
fn custom_waves_move_on_the_floor_before_and_after_retry() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mission = crate::waves::Mission::default();
    assert_eq!(
        mission.waves[0]
            .enemies
            .iter()
            .map(|e| e.kind)
            .collect::<Vec<_>>(),
        [33, 44]
    );
    game.start_waves(mission.clone(), Some((Hero::Rikimaru, 1)))?;
    fixtures::wait_for_mission(
        &mut game,
        Mission {
            stage: 21,
            ..Default::default()
        },
    )?;
    for round in 0..2 {
        let event = task(&session(&mut game), &[call::UPDATE_CLEAR_EVENT]);
        for _ in 0..700 {
            if session(&mut game).ram.read::<i16>(event + 68)? == 7 {
                break;
            }
            solo_tick(&mut game, 0)?;
        }
        assert_eq!(session(&mut game).ram.read::<i16>(event + 68)?, 7);
        let start = game.state().players[0].position;
        let mut previous = start;
        let mut distance = 0.;
        for tick in 0..120 {
            game.tick([
                Some(Pad {
                    left: [[0, 30000], [30000, 0], [0, -30000], [-30000, 0]][tick / 30],
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            let p = game.state().players[0];
            distance += ((p.position[0] - previous[0]).powi(2)
                + (p.position[2] - previous[2]).powi(2))
            .sqrt();
            previous = p.position;
            assert!(p.health > 0., "round {round}, tick {tick}: {p:?}");
            assert!(
                p.position[1] < start[1] + 10.,
                "round {round}, tick {tick}: {start:?} -> {:?}",
                p.position
            );
        }
        eprintln!(
            "custom-wave round {round}: horizontal travel {distance}, player {:?}",
            game.state().players[0].position
        );
        assert!(distance > 100., "round {round}: {distance}");
        assert_eq!(game.wave_progress(), Some((&mission, 1)));
        if round == 0 {
            game.defeat_player()?;
            verdict(&mut game, -1, Pad::A)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; custom boss damage through native contact dispatch"]
fn custom_headless_giant_takes_regular_hits() -> Result<()> {
    use crate::waves::{self, Enemy};
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mut mission = waves::Mission::default();
    mission.waves.truncate(1);
    mission.waves[0].enemies = vec![Enemy::new(37)];
    game.start_waves(mission, Some((Hero::Rikimaru, 1)))?;
    fixtures::wait_for_mission(
        &mut game,
        Mission {
            stage: 21,
            ..Default::default()
        },
    )?;
    for _ in 0..360 {
        solo_tick(&mut game, 0)?;
    }
    fn strike(game: &mut Game<Source>, amount: f32) -> Result<f32> {
        let mut s = session(game);
        let giant = s.ram.read::<u32>(data::STAGE_ACTORS)?;
        let player = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
        assert_eq!(s.ram.read::<u8>(s.ram.read::<u32>(giant + 816)?)?, 37);
        // A landed sword contact, with no enchanted-weapon damage bit.
        s.put(player + 76, amount)?;
        s.put(player + 148, 0u32)?;
        s.put(player + 152, 1u16)?;
        s.put(giant + 138, 1u8)?;
        s.put(giant + 144, player)?;
        s.put(giant + 948, -1i32)?;
        s.put(giant + 796, s.ram.read::<u32>(giant + 796)? & !0x2000)?;
        s.put(giant + 800, 0u32)?;
        s.put(giant + 808, 23u32)?;
        s.put(giant + 824, 0u32)?;
        s.check_actor_damage(giant)?;
        s.ram.read(giant + 72)
    }
    // Without custom-wave ownership the source holy-blade rule still applies.
    let waves = game.host.tools.waves.take();
    assert_eq!(strike(&mut game, 20.)?, 200.);
    game.host.tools.waves = waves;
    let health = strike(&mut game, 20.)?;
    assert!(
        health > 0. && health < 200.,
        "ordinary melee left {health}/200 HP"
    );
    assert!(strike(&mut game, 1000.)? < 1.);
    verdict(&mut game, 1, Pad::B)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn custom_waves_poison() -> Result<()> {
    use crate::waves::{self, Enemy};
    let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
    let mut mission = waves::Mission::default();
    mission.waves.truncate(1);
    mission.waves[0].enemies = vec![Enemy::new(43); 6];
    mission.scale.damage = 0;
    game.start_waves(mission, Some((Hero::Tesshu, 1)))?;
    let mut moved = false;
    for t in 0..3800 {
        let s = *game.state();
        if s.playing() && s.mission_time >= 330 && !moved {
            let a = &game.actors()[0];
            game.move_player(
                0,
                [
                    a.position[0] - a.heading.sin() * 120.,
                    a.position[1],
                    a.position[2] - a.heading.cos() * 120.,
                ],
            )?;
            moved = true;
        }
        if s.playing() && s.mission_time >= 1150 {
            assert_eq!(s.players[0].health, s.players[0].maximum);
            return Ok(());
        }
        let pad = if s.playing() {
            Pad::default()
        } else {
            fixtures::split_pads(&s, t, true)[0]
        };
        game.tick([Some(pad), None, None, None])?;
    }
    Err("Encounter stalled".into())
}
