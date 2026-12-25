use super::solo::solo_stage;
use super::*;
use crate::campaign::MULTIPLAYER_STAGES;

fn pair_stage(stage: u8) -> Result<Box<Game<Source>>> {
    let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
    game.advance_to_coop(stage)?;
    for tick in 0..2300 {
        let state = game.state();
        if state.playing() && state.mission_time > 260 {
            assert_eq!(state.stage as u8, stage);
            return Ok(game);
        }
        let [a, b] = fixtures::split_pads(state, tick, true);
        game.tick([Some(a), Some(b), None, None])?;
    }
    Err("could not enter co-op mission".into())
}

fn coop_verdict_title(pair: bool, win: bool) -> Result<()> {
    let stages: &[u8] = if win {
        &[20, 25]
    } else {
        &MULTIPLAYER_STAGES[0]
    };
    for &stage in stages {
        let mut game = if pair {
            pair_stage(stage)?
        } else {
            solo_stage(stage, Hero::Rikimaru)?
        };
        if win {
            for slot in 0..game.state().actors {
                game.kill_actor(slot)?;
            }
        } else {
            game.defeat_player()?;
        }
        let mut verdict = 0;
        let mut returned = false;
        for tick in 0..1400 {
            let s = *game.state();
            if s.mode == 1 {
                assert_ne!(s.phase, 4, "Opening movie after exiting stage {stage}");
            }
            if s.mode == 11 {
                if verdict == 0 {
                    let scene = session(&mut game);
                    let task = task(&scene, &[call::UPDATE_MISSION_VERDICT]);
                    assert_eq!(
                        scene.ram.read::<i32>(task + 36)?,
                        if win { 1 } else { -1 },
                        "stage {stage}"
                    );
                }
                verdict += 1;
            }
            if verdict > 0 && s.mode == 1 && s.title_phase == 1 {
                assert!(game.host.graphics.prompt.is_none(), "orphaned prompt");
                returned = true;
                break;
            }
            let buttons = match verdict {
                65 | 145 => Pad::Y,
                100 => Pad::B,
                180 => Pad::A,
                _ => 0,
            };
            game.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                pair.then(Pad::default),
                None,
                None,
            ])
            .map_err(|e| {
                format!("stage {stage} pair {pair} win {win} tick {tick} verdict {verdict}: {e}")
            })?;
        }
        assert!(
            returned,
            "stage {stage} did not reach title after {verdict} results frames"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn coop_verdict_title_solo_win() -> Result<()> {
    coop_verdict_title(false, true)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn coop_verdict_title_solo_loss() -> Result<()> {
    coop_verdict_title(false, false)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn coop_verdict_title_split_win() -> Result<()> {
    coop_verdict_title(true, true)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn coop_verdict_title_split_loss() -> Result<()> {
    coop_verdict_title(true, false)
}

fn pause_match(stage: u8, pair: bool) -> Result<()> {
    let mut game = if pair && stage == 13 {
        let mut game = Box::new(Game::open(disc()?, None, Box::new(fixtures::EndMovies))?);
        fixtures::split_screen(&mut game, false)?;
        game
    } else if pair {
        pair_stage(stage)?
    } else {
        solo_stage(stage, Hero::Rikimaru)?
    };
    let ports = game.state().player_ports;
    let press = |game: &mut Game<Source>, slot: usize, buttons: u16| -> Result<()> {
        for i in 0..20 {
            let mut pads = [Some(Pad::default()), pair.then(Pad::default), None, None];
            if i == 0 {
                pads[slot].as_mut().unwrap().buttons = buttons;
            }
            game.tick(pads)?;
        }
        Ok(())
    };
    let owner = usize::from(pair);
    let time = game.state().mission_time;
    press(&mut game, owner, Pad::START)?;
    if pair {
        press(&mut game, 0, Pad::A)?;
    }
    press(&mut game, owner, Pad::UP)?;
    press(&mut game, owner, Pad::A)?;
    assert!(game.host.graphics.prompt.is_some());
    press(&mut game, owner, Pad::B)?;
    assert_eq!(game.state().mission_time, time);
    assert!(game.host.graphics.prompt.is_none());
    press(&mut game, owner, Pad::A)?;
    press(&mut game, owner, Pad::A)?;
    let mut reloaded = !game.state().playing();
    for _ in 0..100 {
        reloaded |= !game.state().playing();
        if reloaded && game.state().playing() && game.state().mission_time >= 260 {
            break;
        }
        press(&mut game, 0, 0)?;
    }
    assert!(game.state().playing(), "{:?}", game.state());
    assert!(reloaded && game.state().mission_time >= 260 && game.state().mission_time < 280);
    assert_eq!(game.state().stage as u8, stage);
    assert_eq!(game.state().player_ports, ports);
    for button in [Pad::START, Pad::DOWN, Pad::A, Pad::A] {
        press(&mut game, 0, button)?;
    }
    for _ in 0..75 {
        if game.state().mode == 1 && game.state().title_phase == 1 {
            assert!(!game.take_save_change());
            return Ok(());
        }
        press(&mut game, 0, 0)?;
    }
    Err(format!("Match did not exit: {:?}", game.state()))
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn pause_match_versus() -> Result<()> {
    pause_match(13, true)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn pause_match_coop() -> Result<()> {
    pause_match(23, true)
}
#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn pause_match_solo() -> Result<()> {
    for stage in [10, 23] {
        pause_match(stage, false)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn guest_weapon_changes_keep_the_fighters_motion_tables() -> Result<()> {
    for id in [23, 54, 88, 89] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.set_tweaks(crate::Tweaks {
            movesets: [Some(id), None],
            ..Default::default()
        });
        fixtures::enter_mission(&mut game, Mission::default())?;
        let mut s = session(&mut game);
        let actor = s.ram.read::<u32>(s.host.layout.players)?;
        let base = s.ram.read::<[u32; 2]>(actor + 1172)?;
        assert!(!base.contains(&0));
        for item in [10032u16, 10034] {
            s.put(actor + 1360, item)?;
            s.change_equipment_action(actor)?;
            assert_eq!(
                s.ram.read::<[u32; 2]>(actor + 1172)?,
                base,
                "{id} item {item}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn stage9_adds_the_boss_mesh_without_losing_a_players_borrowed_bank() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.set_tweaks(crate::Tweaks {
        movesets: [Some(25), None],
        ..Default::default()
    });
    fixtures::enter_mission(
        &mut game,
        Mission {
            hero: Hero::Ayame,
            stage: 9,
            ..Default::default()
        },
    )?;
    let slot = [data::MODEL_RESOURCES, 17, 0, 0];
    let bank = session(&mut game).request(op::AnimationBank, slot)?;
    assert_ne!(bank, 0);
    assert_eq!(session(&mut game).request(op::ModelReady, slot)?, 0);
    // Drive the load task in isolation. A full room transition would
    // first remove the actors still using the departing room's resources.
    let mut s = session(&mut game);
    s.start_stage9_swap(data::ROOMS_SWAP_READY)?;
    let swap = task(&s, &[call::UPDATE_STAGE9_SWAP]);
    for _ in 0..500 {
        s.update_stage9_swap(swap)?;
        if s.ram.read::<u8>(data::ROOMS_SWAP_READY)? != 0 {
            break;
        }
    }
    assert_ne!(s.ram.read::<u8>(data::ROOMS_SWAP_READY)?, 0);
    assert_ne!(s.request(op::ModelMesh, slot)?, 0);
    assert_eq!(s.request(op::AnimationBank, slot)?, bank);
    Ok(())
}
