use super::{Assets, Audio, Event, Music, Random, Result, audio_state};
use std::sync::Arc;
use tenchu_assets::audio::stream::Clip;
use tenchu_kurenai::audio::{CustomAudio, FRAMES};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paused_music_keeps_dma_and_effects_on_game_time() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut game = Audio::load(&assets)?;
    let mut uninterrupted = Audio::load(&assets)?;
    for audio in [&mut game, &mut uninterrupted] {
        audio.music(Music::Loop(10));
        for _ in 0..3 {
            assert!(!audio.has_mission_music());
            audio.tick(&assets, false)?;
        }
        assert!(audio.has_mission_music());
    }
    let start = audio_state(&game)?;
    let custom = CustomAudio {
        mission: Some(Arc::new(Clip {
            rate: 24000,
            frames: (0..797).map(|i| [i, -i]).collect(),
        })),
        ..Default::default()
    };
    // Cross both halves of the DMA buffer and the full 32-half ring.
    let mut heard = false;
    for i in 0..187 {
        if i == 10 || i == 130 {
            let clips = if i == 10 {
                custom.clone()
            } else {
                CustomAudio::default()
            };
            uninterrupted.set_custom_audio(clips.clone());
            game.set_custom_audio(clips);
        }
        let samples = game.advance_paused_music(&assets)?;
        assert!(
            samples == uninterrupted.tick(&assets, false)?,
            "paused field {i}"
        );
        if i >= 130 {
            heard |= samples.iter().any(|s| *s != [0, 0]);
        }
    }
    assert!(heard);
    assert!(audio_state(&game)?.bytes()? == start.bytes()?);
    let mut frozen = Audio::load(&assets)?;
    frozen.restore(&assets, start.decode()?)?;
    for _ in 0..12 {
        assert!(game.tick(&assets, false)? == uninterrupted.tick(&assets, false)?);
        frozen.tick(&assets, false)?;
    }
    // Keep a guard contact playing over a second host pause. Its voice
    // must resume on the same sample as in the unpaused game state.
    for audio in [&mut game, &mut frozen] {
        audio.event(
            &assets,
            Event::Voice(38, 4),
            &mut Random::default(),
            &mut || 8723,
        )?;
        // SCP_SEGetVoiceStat returns the previous poll.
        audio.tick(&assets, false)?;
        assert!(!audio.voice_in_use(4));
        audio.tick(&assets, false)?;
        assert!(audio.voice_in_use(4));
    }
    uninterrupted.tick(&assets, false)?;
    uninterrupted.tick(&assets, false)?;
    let before = audio_state(&game)?;
    for _ in 0..4 {
        assert!(game.advance_paused_music(&assets)? == uninterrupted.tick(&assets, false)?);
    }
    assert!(audio_state(&game)?.bytes()? == before.bytes()?);
    // The next stop is acknowledged on the original transfer boundary.
    for audio in [&mut game, &mut frozen] {
        audio.music(Music::Stop);
        assert!(!audio.has_mission_music());
        assert!(audio.advance_paused_music(&assets)? == [[0; 2]; FRAMES]);
    }
    for _ in 0..10 {
        game.tick(&assets, false)?;
        frozen.tick(&assets, false)?;
        assert!(audio_state(&game)?.bytes()? == audio_state(&frozen)?.bytes()?);
    }
    assert!(!game.music_busy());
    // Restores discard the optional local playback offset.
    for audio in [&mut game, &mut frozen] {
        audio.restore(&assets, before.decode()?)?;
    }
    game.advance_paused_music(&assets)?;
    game.restore(&assets, before.decode()?)?;
    assert!(game.tick(&assets, false)? == frozen.tick(&assets, false)?);
    for cue in [Music::Once(10), Music::Loop(9)] {
        let mut other = Audio::load(&assets)?;
        other.music(cue);
        for _ in 0..3 {
            other.tick(&assets, false)?;
        }
        assert!(other.track().is_some());
        assert!(!other.has_mission_music());
    }
    Ok(())
}
