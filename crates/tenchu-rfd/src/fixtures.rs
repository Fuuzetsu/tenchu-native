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
