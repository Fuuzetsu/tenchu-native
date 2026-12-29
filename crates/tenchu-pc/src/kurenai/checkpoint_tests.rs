use super::Assets;
use crate::rewind::{Recorder, Snapshot};
use tenchu_assets::{Result, kurenai::audio::HALF_FRAMES};
use tenchu_kurenai::{
    audio::{Audio, Event, Music},
    checkpoint::AudioSnapshot,
    random::Random,
};

fn audio_state(audio: &Audio) -> Result<Snapshot> {
    let mut capture = Recorder::default();
    audio.capture(&mut capture)?;
    capture.finish()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_audio() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut a = Audio::load(&assets)?;
    a.configure(85, 78, true);
    a.set_stereo(true);
    let mut random = Random::default();
    let mut timer = || 8723;
    a.events(
        &assets,
        [
            Event::Player(1),
            Event::Cutscene {
                block: 0,
                number: 0,
            },
            Event::Music(Music::Loop(55)),
        ],
        &mut random,
        &mut timer,
    )?;
    for _ in 0..3 {
        a.tick(&assets, false)?;
    }
    let mut pcm = vec![[0; 2]; HALF_FRAMES * 93 + 631];
    a.mix(&assets, &mut pcm)?;
    a.events(
        &assets,
        [
            Event::Voice(1001, 4),
            Event::SceneVoice(4001, 1),
            Event::Sound(22),
        ],
        &mut random,
        &mut timer,
    )?;
    a.tick(&assets, false)?;
    a.event(&assets, Event::Player(0), &mut random, &mut timer)?;
    a.pause_sound(3);
    let point = audio_state(&a)?;
    assert!(point.bytes()?.len() < 4096);
    let mut b = Audio::load(&assets)?;
    b.restore(&assets, point.decode::<AudioSnapshot>()?)?;
    assert_eq!(audio_state(&b)?.bytes()?, point.bytes()?);
    for n in 0..160 {
        let paused = (11..26).contains(&n);
        if n == 65 {
            a.music(Music::Once(55));
            b.music(Music::Once(55));
        }
        if matches!(n, 1 | 20 | 32 | 97) {
            let state = audio_state(&a)?;
            b.mix(&assets, &mut pcm[..HALF_FRAMES * 13])?;
            b.restore(&assets, state.decode()?)?;
        }
        assert!(
            a.tick(&assets, paused)? == b.tick(&assets, paused)?,
            "audio mismatch at {n}"
        );
    }
    assert_eq!(audio_state(&a)?.bytes()?, audio_state(&b)?.bytes()?);
    Ok(())
}
