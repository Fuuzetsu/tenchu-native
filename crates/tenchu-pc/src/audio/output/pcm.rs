//! The Xbox mixer runs on logic ticks. Bound both the producer queue and
//! the resampler backlog so a stalled device cannot hold up the game.
use super::{Command, Output};
use std::{
    collections::VecDeque,
    sync::mpsc::{self, Receiver, SyncSender},
};
use tenchu_assets::Result;

type Chunk = Box<[[f32; 2]]>;
const RATE: u32 = 48_000;
const CAPACITY: usize = 4800;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Game,
    Music,
    Paused,
}

pub struct Pcm {
    output: Output,
    sender: SyncSender<Chunk>,
    mode: Mode,
    volume: u16,
    ambience: tenchu_audio::Ambience,
    thunder: bool,
}

impl Pcm {
    pub fn new() -> Result<Self> {
        Ok(Self::connect(Output::open()?))
    }

    pub(crate) fn connect(output: Output) -> Self {
        let (sender, receiver) = mpsc::sync_channel(6);
        output.send(Command::Stream(receiver));
        Self {
            output,
            sender,
            mode: Mode::Game,
            volume: 100,
            ambience: Default::default(),
            thunder: false,
        }
    }

    pub(crate) fn output(&self) -> &Output {
        &self.output
    }

    pub fn configure(&mut self, mode: Mode, volume: u16) {
        if self.mode != mode {
            if mode != Mode::Paused {
                // No queued effects may leak into music-only playback.
                let (sender, receiver) = mpsc::sync_channel(6);
                self.output.send(Command::Stream(receiver));
                self.sender = sender;
            }
            self.output.send(Command::Pause {
                paused: mode != Mode::Game,
                music_while_paused: mode == Mode::Music,
            });
            self.mode = mode;
        }
        if self.volume != volume {
            self.output.send(Command::Volume(volume));
            self.volume = volume;
        }
    }

    pub(crate) fn game_audio(&self) -> bool {
        self.mode == Mode::Game && self.volume != 0
    }

    pub(crate) fn stop_ambience(&mut self) {
        if self.ambience != Default::default() {
            self.output.send(Command::StopAmbience);
            self.ambience = Default::default();
        }
    }

    pub fn weather(
        &mut self,
        ambience: tenchu_audio::Ambience,
        storm: bool,
        cue: Option<tenchu_audio::ThunderCue>,
    ) {
        if ambience != self.ambience {
            self.output.send(Command::Ambience(ambience));
            self.ambience = ambience;
        }
        if !storm && self.thunder {
            self.output.send(Command::Thunder(None));
            self.thunder = false;
        } else if storm
            && self.mode == Mode::Game
            && let Some(cue) = cue
        {
            self.output.send(Command::Thunder(Some(cue)));
            self.thunder = true;
        }
    }

    pub fn preview(&self, clip: Option<tenchu_assets::audio::stream::Clip>) {
        self.output.send(match clip {
            Some(clip) => Command::Clip(clip.into(), 127, 64, true),
            None => Command::Preview(None),
        });
    }

    pub fn write(&self, audio: &[[f32; 2]]) {
        if self.mode != Mode::Paused && self.volume != 0 {
            let _ = self.sender.try_send(audio.into());
        }
    }
}

pub(super) struct Buffer {
    receiver: Option<Receiver<Chunk>>,
    queue: VecDeque<[f32; 2]>,
    rate: u32,
    phase: u32,
    primed: bool,
}
impl Buffer {
    pub fn new(rate: u32) -> Self {
        Self {
            receiver: None,
            queue: VecDeque::new(),
            rate,
            phase: 0,
            primed: false,
        }
    }
    pub fn connect(&mut self, receiver: Receiver<Chunk>) {
        self.receiver = Some(receiver);
        self.queue.clear();
        self.primed = false;
        self.phase = 0;
        self.queue.reserve(CAPACITY);
    }
    pub fn update(&mut self, paused: bool) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        if paused {
            self.queue.clear();
            self.primed = false;
            self.phase = 0;
        }
        while let Ok(chunk) = receiver.try_recv() {
            if paused {
                continue;
            }
            let frames = &chunk[chunk.len().saturating_sub(CAPACITY)..];
            let discard = (self.queue.len() + frames.len()).saturating_sub(CAPACITY);
            self.queue.drain(..discard);
            self.queue.extend(frames.iter().copied());
        }
        // Leave a tick in reserve for 60 Hz producers on a different clock.
        self.primed |= self.queue.len() >= 1600;
    }
    pub fn frame(&mut self) -> Option<[f32; 2]> {
        self.receiver.as_ref()?;
        if self.queue.is_empty() {
            self.primed = false;
            self.phase = 0;
        }
        if !self.primed {
            return Some([0.; 2]);
        }
        let a = self.queue[0];
        let b = self.queue.get(1).copied().unwrap_or(a);
        let t = self.phase as f32 / self.rate as f32;
        self.phase += RATE;
        while self.phase >= self.rate {
            self.phase -= self.rate;
            self.queue.pop_front();
        }
        Some(std::array::from_fn(|i| {
            (a[i] + (b[i] - a[i]) * t).clamp(-1., 1.)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn music_switch_replaces_both_queued_and_buffered_game_audio() {
        let mut out = Buffer::new(RATE);
        let (game_tx, game_rx) = mpsc::channel();
        out.connect(game_rx);
        game_tx.send(vec![[0.75; 2]; 1600].into()).unwrap();
        out.update(false);
        assert_eq!(out.frame(), Some([0.75; 2]));
        game_tx.send(vec![[0.5; 2]; 800].into()).unwrap();
        let (tx, rx) = mpsc::channel();
        out.connect(rx);
        tx.send(vec![[-0.5; 2]; 1600].into()).unwrap();
        out.update(false);
        assert_eq!(out.frame(), Some([-0.5; 2]));
    }

    #[test]
    fn resample_across_ticks_and_discard_before_resuming() {
        for rate in [44_100, 48_000, 96_000] {
            let mut out = Buffer::new(rate);
            let (tx, rx) = mpsc::channel();
            out.connect(rx);
            for tick in 0..2 {
                tx.send(
                    (tick * 800..(tick + 1) * 800)
                        .map(|i| [i as f32 / 1600., -0.5])
                        .collect(),
                )
                .unwrap();
            }
            out.update(false);
            for i in 0..rate / 30 {
                let [l, r] = out.frame().unwrap();
                assert!((l - i as f32 * 30. / rate as f32).abs() < 0.001);
                assert_eq!(r, -0.5);
            }
            assert_eq!(out.frame(), Some([0.; 2]));
            tx.send(vec![[0.5; 2]; 1600].into()).unwrap();
            out.update(true);
            out.update(false);
            assert_eq!(out.frame(), Some([0.; 2]));
        }
    }
}

#[test]
fn sound_preview_mixes_with_pcm_and_can_stop_during_pause() {
    use super::Playback;
    use tenchu_assets::audio::stream::Clip;
    let (commands, rx) = mpsc::channel();
    let mut playback = Playback::new(48000, rx);
    let (tx, input) = mpsc::sync_channel(2);
    commands.send(Command::Stream(input)).unwrap();
    tx.send(vec![[0.2, -0.1]; 2000].into_boxed_slice()).unwrap();
    playback.update();
    assert_eq!(playback.frame(), [0.2, -0.1]);
    let clip = Clip {
        rate: 22050,
        frames: vec![[8192, 8192]; 8192],
    };
    commands
        .send(Command::Clip(clip.into(), 127, 64, true))
        .unwrap();
    playback.update();
    let mixed = playback.frame();
    assert!(mixed[0] > 0.2 && mixed[1] > -0.1);
    commands
        .send(Command::Pause {
            paused: true,
            music_while_paused: false,
        })
        .unwrap();
    playback.update();
    let paused = playback.frame();
    assert!(paused[0] > 0. && paused[1] > 0.);
    commands.send(Command::Preview(None)).unwrap();
    playback.update();
    assert_eq!(playback.frame(), [0., 0.]);
}

#[test]
fn weather_follows_the_game_while_music_continues_during_pause() {
    use super::Playback;
    let (commands, rx) = mpsc::channel();
    let mut playback = Playback::new(RATE, rx);
    let (tx, input) = mpsc::channel();
    commands.send(Command::Stream(input)).unwrap();
    let song = [0.2, -0.3];
    tx.send(vec![song; 4000].into_boxed_slice()).unwrap();
    commands
        .send(Command::Ambience(tenchu_audio::Ambience {
            rain: 1.,
            wind: 0.,
            exposure: 1.,
        }))
        .unwrap();
    playback.update();
    assert!((0..1024).any(|_| playback.frame() != song));
    for paused in [true, false] {
        commands
            .send(Command::Pause {
                paused,
                music_while_paused: paused,
            })
            .unwrap();
        playback.update();
        assert_eq!((0..256).all(|_| playback.frame() == song), paused);
    }
}

#[test]
fn stopping_optional_rain_keeps_pcm_and_sound_previews() {
    use super::Playback;
    use tenchu_assets::audio::stream::Clip;
    use tenchu_audio::library::{Rule, Selection, Shared};

    let (output, rx) = Output::recording();
    let mut playback = Playback::new(RATE, rx);
    let mut pcm = Pcm::connect(output);
    let cue = |value| Clip {
        rate: RATE,
        frames: vec![[value; 2]; 2048],
    };
    let library = Shared::default();
    let rain = Rule {
        clips: vec![cue(-10000).into()],
        selection: Selection::Random,
        gain: 1.,
        muted: false,
    };
    library
        .lock()
        .unwrap()
        .install(true, [("generated:rain".into(), rain)].into());
    pcm.output().send(Command::Library(library));
    let game = [0.1, -0.1];
    pcm.write(&vec![game; 3000]);
    pcm.weather(
        tenchu_audio::Ambience {
            rain: 1.,
            wind: 0.,
            exposure: 1.,
        },
        false,
        None,
    );
    playback.update();
    assert!((0..512).all(|_| playback.frame()[0] < game[0]));
    pcm.preview(Some(cue(5000)));
    pcm.stop_ambience();
    playback.update();
    assert!(!playback.mixer.has_weather());
    assert!(playback.frame()[0] > game[0]);
    pcm.preview(None);
    playback.update();
    assert_eq!(playback.frame(), game);
}
