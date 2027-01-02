use super::*;
use crate::level_editor::custom::tests::wav;
use std::{
    fs,
    time::{Duration, Instant},
};

fn temp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("tenchu-rfd-music-{}-{name}", std::process::id()))
}

#[test]
fn local_import_survives_restart_and_failed_edits() -> Result<()> {
    let store = temp("file.json");
    let path = temp("test.wav");
    let _ = fs::remove_file(&store);
    let new = || Music::new(store.clone(), PathBuf::new(), None, None, None);
    let mut music = new();
    assert!(music.clip().is_none() && music.error.is_empty());
    fs::write(&path, wav()).unwrap();
    music.import(&path, Some("Example.wav".into()))?;
    fs::write(&path, b"broken").unwrap();
    assert!(music.import(&path, None).is_err());
    fs::remove_file(path).unwrap();
    let mut restored = new();
    assert_eq!(restored.title, "Example.wav");
    assert_eq!(
        restored.clip().unwrap().frames,
        music.clip().unwrap().frames
    );
    restored.original()?;
    assert!(restored.clip().is_none() && new().clip().is_none());
    Music::save(&store, &Selection::Disc(Game::Gaisen, 0))?;
    let missing = new();
    assert!(missing.clip().is_none() && missing.error.contains("Shinobi Gaisen"));
    fs::remove_file(store).unwrap();
    Ok(())
}

pub(super) fn wait(music: &mut Music) -> Result<()> {
    let start = Instant::now();
    while music.album.as_ref().is_some_and(|a| a.pending.is_some()) {
        if start.elapsed() > Duration::from_secs(30) {
            return Err("Timed out loading music".into());
        }
        std::thread::sleep(Duration::from_millis(5));
        music.poll();
    }
    if !music.error.is_empty() {
        return Err(music.error.clone());
    }
    assert!(
        music
            .clip()
            .is_some_and(|c| c.rate > 0 && !c.frames.is_empty())
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_DISC, TENCHU_RFD_DISC and TENCHU_KURENAI_DISC"]
fn connected_soundtracks_decode_and_restore_by_cue() -> Result<()> {
    let store = temp("disc.json");
    let _ = fs::remove_file(&store);
    let path = |var| PathBuf::from(std::env::var_os(var).unwrap());
    let new = || {
        Music::new(
            store.clone(),
            path("TENCHU_RFD_DISC"),
            Some(path("TENCHU_KURENAI_DISC")),
            Some(path("TENCHU_DISC")),
            Some(path("TENCHU2_DISC")),
        )
    };
    let mut music = new();
    for (game, expected) in [
        (Game::Gaisen, 19),
        (Game::Tenchu2, 8),
        (Game::Darkness, 66),
        (Game::Kurenai, 75),
    ] {
        let album = music.open(game)?;
        eprintln!("{game:?} available cues {}", album.cues.len());
        assert_eq!(album.cues.len(), expected);
        let ids = album.cues.iter().map(|cue| cue.id).collect::<Vec<_>>();
        for id in ids {
            music.album.as_mut().unwrap().request(id, true)?;
            wait(&mut music).map_err(|e| format!("{game:?} {id}: {e}"))?;
            let bytes = fs::read(&store).unwrap();
            assert!(bytes.len() < 128);
            assert!(
                matches!(serde_json::from_slice::<Selection>(&bytes).unwrap(),Selection::Disc(source,cue) if source==game && cue==id)
            );
        }
        let mut resumed = new();
        wait(&mut resumed)?;
        assert_eq!(resumed.title, music.title);
        assert_eq!(
            resumed.clip().unwrap().frames.len(),
            music.clip().unwrap().frames.len()
        );
    }
    music.original()?;
    fs::remove_file(store).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_music_picker_restores_only_a_cue_number() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_KURENAI_DISC").unwrap());
    let store = temp("kurenai.json");
    let open = || Music::for_kurenai(store.clone(), path.clone(), None, None, None);
    let mut music = open();
    let album = music.open(Game::Kurenai)?;
    assert_eq!(album.cues.len(), 75);
    album.request(55, true)?;
    wait(&mut music)?;
    assert_eq!(music.clip().unwrap().rate, 48000);
    let bytes = fs::read(&store).unwrap();
    assert!(bytes.len() < 128);
    assert!(matches!(
        serde_json::from_slice::<Selection>(&bytes).unwrap(),
        Selection::Disc(Game::Kurenai, 55)
    ));
    let mut restored = open();
    wait(&mut restored)?;
    assert!(music.clip().unwrap().frames == restored.clip().unwrap().frames);
    restored.original()?;
    assert!(open().clip().is_none());
    fs::remove_file(store).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_TAIZEN_DISC, TENCHU_KURENAI_DISC and FFmpeg"]
fn taizen_disc_music_both_directions() -> Result<()> {
    let store = temp("taizen.json");
    let _ = fs::remove_file(&store);
    let new = || Music::for_taizen(store.clone());
    let mut music = new();
    let album = music.open(Game::Taizen)?;
    assert_eq!(album.cues.len(), 30);
    for id in 0..30 {
        music.album.as_mut().unwrap().request(id, true)?;
        wait(&mut music).map_err(|e| format!("Taizen cue {id}: {e}"))?;
        let clip = music.clip().unwrap();
        assert_eq!(clip.rate, 48_000);
        assert!(clip.frames.iter().flatten().any(|&value| value != 0));
    }
    let mut kurenai = Music::for_kurenai(
        store.clone(),
        PathBuf::from(std::env::var_os("TENCHU_KURENAI_DISC").unwrap()),
        None,
        None,
        None,
    );
    wait(&mut kurenai)?;
    assert_eq!(kurenai.title, music.title);
    music.open(Game::Kurenai)?.request(10, true)?;
    wait(&mut music)?;
    let mut resumed = new();
    wait(&mut resumed)?;
    assert_eq!(resumed.title, music.title);
    assert!(fs::metadata(&store).unwrap().len() < 128);
    fs::remove_file(store).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_ASSASSINS_DISC and the PSP playback decoder"]
fn assassins_cues_preview_and_restore() -> Result<()> {
    let store = temp("assassins.json");
    let _ = fs::remove_file(&store);
    let mut music = Music::for_taizen(store.clone());
    music.taizen = Some(crate::startup::assassins_disc().ok_or("Missing Time of the Assassins")?);
    let album = music.open(Game::Taizen)?;
    assert_eq!(album.cues.len(), 30);
    for id in 0..30 {
        music.album.as_mut().unwrap().request(id, true)?;
        wait(&mut music).map_err(|e| format!("Time of the Assassins cue {id}: {e}"))?;
        let clip = music.clip().unwrap();
        assert_eq!(clip.rate, 48_000);
        assert!(clip.frames.iter().flatten().any(|x| *x != 0));
    }
    let mut restored = Music::for_taizen(store.clone());
    wait(&mut restored)?;
    assert_eq!(restored.title, music.title);
    fs::remove_file(store).unwrap();
    Ok(())
}
