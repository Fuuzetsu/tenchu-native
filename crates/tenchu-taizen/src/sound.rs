//! SAS voice state. VAG blocks are copied at key-on, so a bank can be
//! released while its last samples are being mixed.
#![allow(non_snake_case)]
use crate::Game;
use tenchu_assets::audio::adpcm::Predictor;

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
struct Voice {
    samples: Vec<i16>,
    start: Option<usize>,
    playing: bool,
    phase: u64,
    step: u64,
    gain: [i32; 2],
}

impl Voice {
    fn load(&mut self, bytes: &[u8], repeat: bool) {
        self.samples.clear();
        self.start = None;
        self.playing = false;
        let bytes = if bytes.starts_with(b"VAGp") && bytes.len() >= 48 {
            let size = u32::from_be_bytes(bytes[12..16].try_into().unwrap()) as usize;
            &bytes[48..][..size.min(bytes.len() - 48)]
        } else {
            bytes
        };
        let mut predictor = Predictor::default();
        for block in bytes.chunks_exact(16) {
            if block[1] == 7 {
                break;
            }
            if repeat && block[1] & 4 != 0 {
                self.start = Some(self.samples.len())
            }
            let Ok(v) = predictor.spu_block(block) else {
                break;
            };
            self.samples.extend_from_slice(&v);
            if block[1] & 1 != 0 {
                if repeat && block[1] & 2 != 0 {
                    self.start.get_or_insert(0);
                }
                break;
            }
        }
    }
    fn mix(&mut self, buffer: &mut [[f32; 2]]) {
        const UNIT: u64 = 4096 * 48000;
        for frame in buffer {
            if self.phase / UNIT >= self.samples.len() as u64 {
                let Some(start) = self.start.filter(|&s| s < self.samples.len()) else {
                    self.playing = false;
                    break;
                };
                self.phase -= (self.samples.len() - start) as u64 * UNIT;
            }
            let i = (self.phase / UNIT) as usize;
            let a = f32::from(self.samples[i]);
            let b = f32::from(*self.samples.get(i + 1).unwrap_or(&self.samples[i]));
            let sample =
                (a + (b - a) * (self.phase % UNIT) as f32 / UNIT as f32) / (32768. * 4096.);
            self.phase += self.step;
            for (c, gain) in frame.iter_mut().zip(self.gain) {
                *c += sample * gain as f32;
            }
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Mixer {
    voices: [Voice; 24],
    #[serde(skip, default = "silence")]
    buffer: Vec<[f32; 2]>,
}
fn silence() -> Vec<[f32; 2]> {
    vec![[0.; 2]; 1600]
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            voices: Default::default(),
            buffer: silence(),
        }
    }
}
impl Mixer {
    pub fn render(&mut self) {
        self.buffer.fill([0.; 2]);
        for voice in &mut self.voices {
            if voice.playing {
                voice.mix(&mut self.buffer)
            }
        }
    }
}
impl Game {
    pub fn audio(&mut self) -> &[[f32; 2]] {
        &self.mixer.get_mut().buffer
    }
    pub fn music_volume(&self) -> u8 {
        self.volume.get()
    }
    pub fn music_looping(&self) -> bool {
        self.looping.get()
    }
    pub fn music_finished(&self) {
        self.music.take();
    }
    pub(crate) fn initSoundMixer(&self) {
        for v in &mut self.mixer.borrow_mut().voices {
            v.step = 4096 * 44100;
            v.gain = [4096; 2];
        }
    }
    pub(crate) fn sceSasSetKeyOn(&self, id: i32) -> i32 {
        let mut mix = self.mixer.borrow_mut();
        let Some(v) = mix.voices.get_mut(id as usize) else {
            return -1;
        };
        v.phase = 0;
        v.playing = !v.samples.is_empty();
        0
    }
    pub(crate) fn sceSasSetKeyOff(&self, id: i32) -> i32 {
        let mut mix = self.mixer.borrow_mut();
        let Some(v) = mix.voices.get_mut(id as usize) else {
            return -1;
        };
        v.playing = false;
        0
    }
    pub(crate) fn sceSasSetPitch(&self, id: i32, pitch: i32) -> i32 {
        let mut mix = self.mixer.borrow_mut();
        let Some(v) = mix.voices.get_mut(id as usize) else {
            return -1;
        };
        v.step = pitch.clamp(1, 0x4000) as u64 * 44100;
        0
    }
    pub(crate) fn sceSasSetVolume(&self, id: i32, l: i32, r: i32, _fx_l: i32, _fx_r: i32) -> i32 {
        let mut mix = self.mixer.borrow_mut();
        let Some(v) = mix.voices.get_mut(id as usize) else {
            return -1;
        };
        v.gain = [l, r];
        0
    }
    pub(crate) fn sceSasSetVoice(&self, id: i32, data: u32, size: u32, repeat: i32) -> i32 {
        let mut mix = self.mixer.borrow_mut();
        let Some(v) = mix.voices.get_mut(id as usize) else {
            return -1;
        };
        let mem = self.memory.borrow();
        let p = (data & 0x0fff_ffff) as usize;
        let Some(bytes) = mem.get(p..).and_then(|tail| tail.get(..size as usize)) else {
            return -1;
        };
        v.load(bytes, repeat != 0);
        0
    }
    pub(crate) fn sceSasGetEndFlag(&self) -> u32 {
        self.mixer
            .borrow()
            .voices
            .iter()
            .enumerate()
            .fold(0, |mask, (i, v)| mask | (u32::from(!v.playing) << i))
    }
    pub(crate) fn sceDisplayWaitVblank(&self) -> i32 {
        self.mixer.borrow_mut().render();
        0
    }
    pub(crate) fn sceDisplayWaitVblankCB(&self) -> i32 {
        0
    }
}
