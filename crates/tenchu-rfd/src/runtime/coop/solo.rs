use super::*;
use crate::campaign::MULTIPLAYER_STAGES;

pub(super) fn solo_stage(stage: u8, hero: Hero) -> Result<Box<Game<Source>>> {
    let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
    game.advance_to_title()?;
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
    let mut game = solo_stage(21, Hero::Rikimaru)?;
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
        game.kill_actor(wave * 2)?;
        game.kill_actor(wave * 2 + 1)?;
    }
    verdict(&mut game, 1, Pad::B)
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
