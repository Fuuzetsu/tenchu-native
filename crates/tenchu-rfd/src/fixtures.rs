//! Owned-disc transition fixtures shared with the desktop renderer tests.
//! These are isolated source-state checks, not ordinary-play recordings.
use super::*;

pub struct EndMovies;
impl Movies for EndMovies {
    fn open(&mut self, _: &str, _: Vec<u8>, _: bool) -> Result<()> {
        Ok(())
    }
    fn frame(&mut self, _: u32) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
    fn close(&mut self) {}
}

/// Interrupt a closed blink with the retail hurt sequence, then let it end.
/// Ayame has no key 3, so the original material retains the closed blink.
pub fn held_hurt_expression<S: ReadAt>(game: &mut Game<S>) -> Result<()> {
    use crate::{host::op, model::channels};
    if game.state().players[0].action != 0 {
        return Err("Expression fixture needs an idle player".into());
    }
    let actor: u32 = game.runtime.memory().read(game.host.layout.players)?;
    if actor == 0 {
        return Err("No player for expression fixture".into());
    }
    channels::request(
        &mut game.runtime.memory(),
        op::PlayChannel,
        [actor + 160, 0, 0, 0],
    )?;
    for _ in 0..6 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    channels::request(
        &mut game.runtime.memory(),
        op::PlayChannel,
        [actor + 160, 0, 3, 1],
    )?;
    for _ in 0..65 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    let ram = game.runtime.memory();
    let channel = ram.read::<u32>(actor + 336)?;
    if !channels::held_hurt_eyes(&ram, channel)? {
        return Err("Hurt sequence did not retain its final eye key".into());
    }
    Ok(())
}

pub fn story<S: ReadAt>(
    game: &mut Game<S>,
    ayame: bool,
    mut inspect: impl FnMut(&Game<S>) -> Result<()>,
) -> Result<()> {
    let mut prompt = false;
    let mut menu = false;
    let mut cutscene = 0;
    let mut analog = 0;
    let mut character_frames = 0;
    let mut preview = false;
    let mut items = false;
    for _ in 0..4200 {
        let s = *game.state();
        inspect(game)?;
        let mut pad = Pad::default();
        match (s.mode, s.title_phase) {
            (1, 1) => {
                assert!(game.samples().iter().flatten().any(|&s| s != 0.0));
                assert!(
                    game.frame()
                        .commands
                        .iter()
                        .any(|cmd| matches!(cmd,Command::Draw(d) if d.device.textures[0]!=0))
                );
                prompt = true;
                pad.buttons = Pad::START;
            }
            (1, 3 | 4) if s.total.is_multiple_of(30) => {
                menu |= s.title_phase == 4;
                pad.buttons = Pad::A;
            }
            (7, _) if s.phase == 4 => {
                character_frames += 1;
                if ayame && character_frames == 300 {
                    pad.buttons = Pad::RIGHT;
                }
                if character_frames == 360 {
                    pad.buttons = Pad::A;
                }
            }
            (9, _) if s.total.is_multiple_of(60) => pad.buttons = Pad::A,
            (2 | 8 | 10, _) if s.total.is_multiple_of(45) => {
                preview |= s.mode == 10;
                items |= s.mode == 8;
                pad.buttons = Pad::START;
            }
            (5, _) => {
                cutscene += 1;
                if (ayame || cutscene > 840) && s.total.is_multiple_of(10) {
                    pad.buttons = Pad::START;
                }
            }
            (3, _) if (ayame || cutscene > 0) && s.mission_time > 90 => {
                let player = s.players[0];
                // stage/player_starts.cpp, firstPlayerStarts[16] and storyStarts[1][1].
                let (stage, hero, x, z) = if ayame {
                    (1, 1, 6998., -21307.)
                } else {
                    (26, 0, 8406., -10217.)
                };
                if analog == 0 {
                    assert!(prompt && menu);
                    if ayame {
                        assert!(preview && items);
                    }
                    assert_eq!((s.stage, s.hero, s.player_ports), (stage, hero, [0, -2]));
                    assert_eq!([player.position[0], player.position[2]], [x, z]);
                    assert_eq!(player.health, 100.);
                } else if analog == 30 {
                    assert_eq!(player.stick_speed, 2);
                    assert_ne!([player.position[0], player.position[2]], [x, z]);
                    if !ayame {
                        assert_eq!((player.action, player.animation), (5, 6));
                    }
                    return Ok(());
                }
                analog += 1;
                pad.left = [0, 30000];
            }
            _ => {}
        }
        game.tick([Some(pad), None, None, None])?;
    }
    Err(format!("Story failed to start: {:?}", game.state()))
}

pub fn split_pads(s: &State, i: usize, coop: bool) -> [Pad; 2] {
    let mut pads = [Pad::default(); 2];
    if s.mode == 3 {
        if s.mission_time > 300 {
            pads[0].left = [0, 30000];
            pads[1].left = [30000, 0];
        }
    } else if i.is_multiple_of(20) {
        pads[0].buttons = match (s.mode, s.title_phase) {
            (1, 1) => Pad::START,
            (1, 3) => Pad::A,
            (1, 4) if s.title_cursor == 0 => Pad::DOWN,
            (1, 4) => Pad::A,
            (1, 11) if coop && s.title_cursor == 0 => Pad::DOWN,
            (1, 11) | (7 | 9, _) => Pad::A,
            (2 | 5 | 8 | 10, _) => Pad::START,
            _ => 0,
        };
        if s.mode == 7 {
            pads[1].buttons = if i.is_multiple_of(40) {
                Pad::A
            } else {
                Pad::START
            };
        }
    }
    pads
}

pub fn split_screen<S: ReadAt>(game: &mut Game<S>, coop: bool) -> Result<()> {
    game.advance_to_title()?;
    // title/multiplayer_art.cpp and stage/player_starts.cpp
    let (stage, starts) = if coop {
        (23, [[3500., -1100.], [3500., -600.]])
    } else {
        (13, [[767., -1054.], [2882., -3312.]])
    };
    let mut started = false;
    for i in 0..2900 {
        let s = *game.state();
        let pads = split_pads(&s, i, coop);
        if s.mode == 3 {
            let positions = s.players.map(|p| [p.position[0], p.position[2]]);
            if !started {
                assert_eq!(s.stage, stage);
                assert_ne!(s.flags & (1 << 26), 0);
                assert_eq!(s.player_ports, [0, 1]);
                assert_eq!(positions, starts);
                assert_eq!(s.players.map(|p| p.health), [100.; 2]);
                started = true;
            }
            // Wait for the versus countdown to finish before moving either player.
            if s.mission_time == 336 {
                assert_eq!(s.players.map(|p| p.stick_speed), [2, 2]);
                assert_eq!(s.players.map(|p| p.buttons), [1, 8]);
                for (actual, start) in positions.into_iter().zip(starts) {
                    assert_ne!(actual, start);
                }
                for x in [0, 320] {
                    assert!(game.frame().commands.iter().any(|c| matches!(c,Command::Draw(d) if d.device.viewport == [x,0,320,480] && d.device.render[143]!=0)));
                }
                return Ok(());
            }
        }
        game.tick([Some(pads[0]), Some(pads[1]), None, None])?;
    }
    Err(format!("Could not start a local match: {:?}", game.state()))
}

pub fn enter_mission<S: ReadAt>(game: &mut Game<S>, selection: campaign::Mission) -> Result<()> {
    game.advance_to_title()?;
    game.start_mission(selection)?;
    wait_for_mission(game, selection)
}

pub fn wait_for_mission<S: ReadAt>(game: &mut Game<S>, selection: campaign::Mission) -> Result<()> {
    for i in 0..2300 {
        let s = *game.state();
        if s.playing() && s.mission_time >= 45 {
            assert_eq!(
                (s.stage, s.hero, s.difficulty),
                (
                    selection.stage.into(),
                    selection.hero as i32,
                    selection.difficulty.into()
                )
            );
            assert!(s.players[0].health > 0.);
            assert!(s.players[0].position.into_iter().all(f32::is_finite));
            assert_eq!(s.player_ports, [0, -2]);
            assert!(!game.take_save_change());
            return Ok(());
        }
        let buttons = match (s.mode, i % 10) {
            (5, 0) if s.mission_flags & 0x20 != 0 => Pad::A,
            (5, 0) => Pad::START,
            (3, 0) if s.stage == 28 && s.mission_flags & 0x100 != 0 => Pad::A,
            _ => 0,
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
    }
    Err(format!(
        "Mission did not start: {selection:?} {:?}",
        game.state()
    ))
}
