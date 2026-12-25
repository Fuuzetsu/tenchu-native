//! The mixer services the WMA decoder at 30 Hz. Playback consumes 800
//! stereo frames per game tick, independently of the service interval.
use super::{Decoder, Voice};
use crate::files::Files;
use std::collections::VecDeque;
use tenchu_assets::{ReadAt, Result};

const PACKETS: usize = 8;
const BYTES: usize = 8192;
pub(super) const STORAGE: usize = PACKETS * BYTES;
const END: u64 = (BYTES as u64 / 4) * 48000;

#[derive(serde::Serialize, serde::Deserialize)]
struct Packet {
    index: usize,
    last: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Track {
    decoder: Decoder,
    data: Vec<u8>,
    queue: VecDeque<Packet>,
    phase: u64,
    ready: bool,
    repeat: bool,
    playing: bool,
    paused: bool,
    eof: bool,
    pub stopped: bool,
    pub replacement: Option<super::custom::Playback>,
    mixer_level: i32,
    voice: Voice,
}

impl Track {
    pub fn open(decoder: Decoder, data: Vec<u8>) -> Self {
        Self {
            decoder,
            data,
            queue: VecDeque::with_capacity(PACKETS),
            phase: 0,
            ready: false,
            repeat: false,
            playing: false,
            paused: false,
            eof: false,
            stopped: false,
            replacement: None,
            mixer_level: 0,
            voice: Voice {
                channels: 2,
                rate: 48000,

                ..Default::default()
            },
        }
    }

    pub fn level(&mut self, value: i32) -> bool {
        self.mixer_level = value;
        if !self.ready {
            return false;
        }
        self.mixer_level = self.mixer_level.clamp(-6400, 0);
        self.voice.volume = super::decibels((self.mixer_level + 6400) as f32 / 6400.);
        true
    }

    fn rewind(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        self.decoder = Decoder::open(self.decoder.path.clone(), files)?;
        Ok(())
    }

    fn flush(&mut self) {
        self.queue.clear();
        self.phase = 0;
        self.playing = false;
        self.repeat = false;
    }

    pub fn stop(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        if self.playing {
            self.flush();
            self.paused = false;
            self.rewind(files)?;
        }
        Ok(())
    }

    fn decode(&mut self, files: &Files<impl ReadAt>, index: usize) -> Result<()> {
        let start = index * BYTES;
        let mut loaded = 0;
        let mut rewound = false;
        while loaded < BYTES {
            let n = self
                .decoder
                .read(files, &mut self.data[start + loaded..start + BYTES])?
                as usize;
            if n == 0 && rewound {
                return Err("Empty RFD music track".into());
            }
            loaded += n;
            if loaded < BYTES {
                if !self.repeat {
                    // The unfilled tail keeps its old samples.
                    self.eof = true;
                    break;
                }
                self.rewind(files)?;
                rewound = true;
            }
        }
        self.queue.push_back(Packet {
            index,
            last: self.eof,
        });
        Ok(())
    }

    pub fn update(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        if !self.ready {
            self.ready = true;
            self.level(self.mixer_level);
        }
        while self.playing && !self.eof && self.queue.len() < PACKETS {
            let index = (0..PACKETS)
                .find(|&i| !self.queue.iter().any(|p| p.index == i))
                .unwrap();
            self.decode(files, index)?;
        }
        Ok(())
    }

    pub fn advance(
        &mut self,
        files: &Files<impl ReadAt>,
        mut out: Option<&mut [[f32; 2]; 800]>,
        mut mission_music: Option<&mut super::custom::Playback>,
    ) -> Result<()> {
        if self.paused || self.queue.is_empty() {
            return Ok(());
        }
        let step = (48000. * (self.voice.pitch as f32 / 4096.).exp2()) as u32;
        if step == 0 {
            return Err("Invalid RFD music pitch".into());
        }
        let gains = self.voice.gains([[0.; 3]; 3]);
        let mut offset = 0;
        while offset < 800
            && let Some(packet) = self.queue.front()
        {
            let start = packet.index * BYTES;
            let available = END.saturating_sub(self.phase).div_ceil(u64::from(step));
            let n = (available as usize).min(800 - offset);
            if let Some(dest) = &mut out {
                let span = &mut dest[offset..offset + n];
                let replaced = if let Some(replacement) =
                    mission_music.as_deref_mut().or(self.replacement.as_mut())
                {
                    replacement.mix(gains, true, span)?
                } else {
                    false
                };
                if !replaced {
                    self.voice.mix(
                        &self.data[start..start + BYTES],
                        gains,
                        self.phase,
                        step,
                        span,
                    )?;
                }
            }
            self.phase += n as u64 * u64::from(step);
            offset += n;
            if self.phase >= END {
                self.phase -= END;
                if self.queue.pop_front().unwrap().last {
                    self.stop(files)?;
                    self.stopped = true;
                }
            }
        }
        Ok(())
    }

    pub fn looping(&self) -> bool {
        self.ready && self.playing && self.repeat
    }

    pub fn into_storage(self) -> Vec<u8> {
        self.data
    }

    pub fn play(&mut self, repeat: bool) {
        self.repeat = repeat;
        self.playing = true;
        self.paused = false;
        self.eof = false;
        self.stopped = false;
    }

    pub fn pause(&mut self, pause: bool) {
        if self.ready && pause != self.paused {
            self.playing = !pause;
            self.paused = pause;
        }
    }
}
