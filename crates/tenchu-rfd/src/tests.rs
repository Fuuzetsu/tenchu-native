use super::*;
use std::{
    cell::RefCell,
    fs::File,
    io::{Read, Seek, SeekFrom},
};
use tenchu_assets::disc::SectorFormat;

struct Source(RefCell<File>);
impl ReadAt for Source {
    fn byte_len(&self) -> u64 {
        self.0.borrow().metadata().unwrap().len()
    }
    fn read_exact_at(&self, offset: u64, output: &mut [u8]) -> Result<()> {
        let mut file = self.0.borrow_mut();
        file.seek(SeekFrom::Start(offset))
            .and_then(|_| file.read_exact(output))
            .map_err(|e| e.to_string())
    }
}

struct EndMovies;
impl Movies for EndMovies {
    fn open(&mut self, _: &str, _: Vec<u8>, _: bool) -> Result<()> {
        Ok(())
    }
    fn frame(&mut self, _: u32) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
    fn close(&mut self) {}
}

fn open() -> Result<Game<Source>> {
    let path = std::env::var_os("TENCHU_RFD_DISC").ok_or("Set TENCHU_RFD_DISC")?;
    let disc = Disc::open(
        Source(RefCell::new(File::open(path).map_err(|e| e.to_string())?)),
        SectorFormat::Iso,
        0,
    )?;
    Game::open(disc, None, Box::new(EndMovies))
}

#[test]
fn invalid_media_and_traversal() {
    assert!(Disc::open([0; 8192], SectorFormat::Iso, 0).is_err());
    assert!(files::path("C:\\secrets").is_err());
    assert!(files::path(r"Z:\media\..\file").is_err());
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn title_to_rikimaru_prologue() -> Result<()> {
    let mut game = open()?;
    let mut prompt = false;
    let mut menu = false;
    let mut cutscene = false;
    let mut analog = 0;
    for _ in 0..2000 {
        let s = *game.state();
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
            (7, _) if s.total.is_multiple_of(30) => pad.buttons = Pad::A,
            (5, _) => {
                cutscene = true;
                pad.buttons = Pad::START;
            }
            (3, _) if cutscene && s.mission_time > 90 => {
                let player = s.players[0];
                if analog == 0 {
                    assert!(prompt && menu);
                    assert_eq!((s.stage, s.hero, s.player_ports), (26, 0, [0, -2]));
                    // firstPlayerStarts[16] in stage/player_starts.cpp.
                    assert_eq!([player.position[0], player.position[2]], [8406., -10217.]);
                    assert_eq!(player.health, 100.);
                } else if analog == 30 {
                    assert_eq!(
                        (player.action, player.animation, player.stick_speed),
                        (5, 6, 2)
                    );
                    assert!(player.position[0] > 8406. && player.position[2] < -10217.);
                    return Ok(());
                }
                analog += 1;
                pad.left = [0, 30000];
            }
            _ => {}
        }
        game.tick([Some(pad), None, None, None])?;
    }
    Err(format!("Prologue failed to start: {:?}", game.state()))
}
