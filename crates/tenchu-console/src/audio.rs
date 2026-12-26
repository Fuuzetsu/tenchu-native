use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    audio::{
        bank::Bank,
        stream::{Clip, Stream, Track},
    },
    disc::Disc,
};
use tenchu_audio::Mixer;
use tenchu_core::audio::Sound;

pub const RATE: u32 = 48_000;

pub enum Command {
    Bank(Arc<Bank>),
    Sounds(Vec<Sound>),
    Track(Option<Track>),
    Pause(bool),
    Stop,
}

// Keep just one XA sector of decoded audio. The reader and mixer live on the
// Vita audio thread or on the PS2 main thread with a separate read cache.
struct Playback {
    track: Track,
    stream: Stream,
    clip: Clip,
    phase: u32,
    previous: [i16; 2],
}

impl Playback {
    fn start(disc: &Disc<impl ReadAt>, track: Track) -> Result<Self> {
        let mut stream = Stream::open(disc, &track)?;
        let clip = stream.next(disc)?.ok_or("Empty XA track")?;
        Ok(Self {
            track,
            stream,
            clip,
            phase: 0,
            previous: [0; 2],
        })
    }

    fn next(&mut self, disc: &Disc<impl ReadAt>) -> Result<Option<[f32; 2]>> {
        let end = self.clip.frames.len() as u32 * RATE;
        if self.phase >= end {
            self.phase -= end;
            self.previous = *self.clip.frames.last().unwrap();
            self.clip = match self.stream.next(disc)? {
                Some(clip) => clip,
                None if self.track.repeat => {
                    self.stream = Stream::open(disc, &self.track)?;
                    self.stream.next(disc)?.ok_or("Empty XA track")?
                }
                None => return Ok(None),
            };
        }
        let index = (self.phase / RATE) as usize;
        let a = if index == 0 {
            self.previous
        } else {
            self.clip.frames[index - 1]
        };
        let b = self.clip.frames[index];
        let t = (self.phase % RATE) as f32 / RATE as f32;
        self.phase += self.clip.rate;
        Ok(Some(std::array::from_fn(|i| {
            f32::from(a[i]) + t * (f32::from(b[i]) - f32::from(a[i]))
        })))
    }
}

pub struct Audio<S> {
    disc: Disc<S>,
    mixer: Mixer,
    track: Option<Playback>,
}

impl<S: ReadAt> Audio<S> {
    pub fn new(disc: Disc<S>) -> Self {
        Self {
            disc,
            mixer: Mixer::new(RATE),
            track: None,
        }
    }

    pub fn command(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Bank(bank) => self.mixer.set_bank(bank),
            Command::Pause(pause) => self.mixer.paused = pause,
            Command::Sounds(sounds) => {
                for sound in sounds {
                    self.mixer.play(sound.id, sound.volume, sound.pan);
                }
            }
            Command::Stop => {
                self.mixer.clear_effects();
                self.mixer.paused = false;
                self.track = None;
            }
            Command::Track(track) => {
                self.track = None;
                if let Some(track) = track {
                    self.track = Some(Playback::start(&self.disc, track)?);
                }
            }
        }
        Ok(())
    }

    pub fn effect(&mut self, sound: tenchu_core::tenchu2::audio::Sound) {
        self.mixer.play_at(
            usize::from(sound.slot),
            i16::from(sound.id),
            sound.volume,
            sound.note,
        );
    }

    pub fn fill(&mut self, output: &mut [[i16; 2]]) -> Result<()> {
        let mut effects = [[0.0; 2]; 256];
        for block in output.chunks_mut(effects.len()) {
            let effects = &mut effects[..block.len()];
            if cfg!(all(target_arch = "mips", target_vendor = "sony")) {
                self.mixer.render_bank(effects);
            } else {
                self.mixer.render(effects);
            }
            for (frame, fx) in block.iter_mut().zip(effects) {
                let mut music = [0.0; 2];
                if !self.mixer.paused
                    && let Some(playback) = &mut self.track
                {
                    match playback.next(&self.disc)? {
                        Some(sample) => music = sample,
                        None => self.track = None,
                    }
                }
                *frame = std::array::from_fn(|i| {
                    (fx[i] * 32768.0 + music[i] * self.mixer.volume) as i16
                });
            }
        }
        Ok(())
    }
}
