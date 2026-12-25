pub(crate) mod ambient;
mod banks;
pub(crate) use banks::{BankData, Cast};
mod custom;
mod effect;
mod effects;
mod listener;
mod playlist;
pub(crate) use playlist::{State as Song, setting as volume_setting};
mod stream;
use crate::{
    files::Files,
    host::{Memory, op},
};
use glam::Vec3;
use stream::Track;
use tenchu_assets::{ReadAt, Result, darkness::music::Music};

#[derive(serde::Serialize, serde::Deserialize)]
struct Decoder {
    path: String,
    offset: usize,
    #[serde(skip)]
    current: Option<Source>,
}
struct Source {
    music: Music,
    samples: Vec<[i16; 2]>,
    byte: usize,
}

impl Decoder {
    fn open(path: String, files: &Files<impl ReadAt>) -> Result<Self> {
        let current = Some(Source::open(files.cached(&path)?)?);
        Ok(Self {
            path,
            current,
            offset: 0,
        })
    }
    fn read(&mut self, files: &Files<impl ReadAt>, dest: &mut [u8]) -> Result<u32> {
        if self.current.is_none() {
            let mut source = Source::open(files.cached(&self.path)?)?;
            let mut skip = self.offset;
            let mut scratch = [0; 8192];
            while skip > 0 {
                let bytes = skip.min(scratch.len());
                if source.read(&mut scratch[..bytes])? as usize != bytes {
                    return Err("Invalid RFD music position".into());
                }
                skip -= bytes;
            }
            self.current = Some(source);
        }
        let n = self.current.as_mut().unwrap().read(dest)?;
        self.offset += n as usize;
        Ok(n)
    }
}
impl Source {
    fn open(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            music: Music::from_wma(bytes.to_vec())?,
            samples: Vec::new(),
            byte: 0,
        })
    }
    fn read(&mut self, mut dest: &mut [u8]) -> Result<u32> {
        let size = dest.len();
        while !dest.is_empty() {
            if self.byte == self.samples.len() * 4 {
                let Some(clip) = self.music.next_clip()? else {
                    break;
                };
                self.samples = clip.frames;
                self.byte = 0;
            }
            let remaining = &bytemuck::cast_slice(&self.samples)[self.byte..];
            let n = dest.len().min(remaining.len());
            dest[..n].copy_from_slice(&remaining[..n]);
            dest = &mut dest[n..];
            self.byte += n;
        }
        Ok((size - dest.len()) as u32)
    }
}

fn decibels(gain: f32) -> i32 {
    if gain != 0. {
        ((gain.log10() * 2000.) as i32).clamp(-10000, 0)
    } else {
        -6400
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Voice {
    channels: u32,
    rate: u32,
    volume: i32,
    pitch: i32,
    left: i32,
    right: i32,
    position: [f32; 3],
    minimum: f32,
    maximum: f32,
    rolloff: f32,
    spatial: bool,
}

impl Voice {
    fn gains(&self, [position, front, up]: [[f32; 3]; 3]) -> [f32; 2] {
        let gain = |v: i32| {
            if v <= -10000 {
                0.
            } else {
                10f32.powf(v as f32 / 2000.)
            }
        };
        let volume = gain(self.volume);
        let mut levels = [gain(self.left) * volume, gain(self.right) * volume];
        if self.spatial {
            let offset = Vec3::from(self.position) - Vec3::from(position);
            let distance = offset
                .length()
                .clamp(self.minimum, self.maximum.max(self.minimum));
            let attenuation = if distance > self.minimum {
                self.minimum / (self.minimum + self.rolloff * (distance - self.minimum))
            } else {
                1.
            };
            let right = Vec3::from(up).cross(Vec3::from(front)).normalize_or_zero();
            let pan = right.dot(offset.normalize_or_zero()).clamp(-1., 1.);
            levels[0] *= attenuation * (1. - pan.max(0.)).sqrt();
            levels[1] *= attenuation * (1. + pan.min(0.)).sqrt();
        }
        levels
    }

    fn mix(
        &self,
        pcm: &[u8],
        gains: [f32; 2],
        mut phase: u64,
        step: u32,
        dest: &mut [[f32; 2]],
    ) -> Result<()> {
        let channels = self.channels as usize;
        let stride = channels * 2;
        for pair in dest {
            let start = (phase / 48000) as usize * stride;
            let sample = pcm
                .get(start..start + stride)
                .ok_or("Invalid RFD audio position")?;
            let next = pcm
                .get(start + stride..start + 2 * stride)
                .unwrap_or(sample);
            let fraction = (phase % 48000) as f32 / 48000.;
            for i in 0..2 {
                let j = (i % channels) * 2;
                let read = |data: &[u8]| i16::from_le_bytes([data[j], data[j + 1]]) as f32;
                let s = read(sample);
                pair[i] += (s + (read(next) - s) * fraction) * gains[i] / 32768.;
            }
            phase += u64::from(step);
        }
        Ok(())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Audio {
    pub replace_thunder: bool,
    #[serde(skip)]
    mute_extra_voices: bool,
    #[serde(with = "serde_big_array::BigArray")]
    pub output: [[f32; 2]; 800],
    #[serde(with = "crate::checkpoint::boxed")]
    pub music: Box<[[f32; 2]; 800]>,
    #[serde(skip)]
    mission_music: Option<custom::Playback>,
    player: playlist::Player,
    effects: effects::Effects,
    banks: banks::Banks,
    listener: listener::Listener,
    samples: u64,
    generation: u64,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            output: [[0.; 2]; 800],
            replace_thunder: false,
            mute_extra_voices: false,
            music: Box::new([[0.; 2]; 800]),
            mission_music: None,
            player: Default::default(),
            effects: Default::default(),
            banks: Default::default(),
            listener: Default::default(),
            samples: 0,
            generation: 0,
        }
    }
}

impl Audio {
    pub(crate) fn set_effects_volume(&mut self, value: u32) {
        self.effects.volume(value);
    }

    pub(crate) fn limit_music(&mut self, value: u32, percent: i8) {
        self.player.limit(value, percent);
    }

    pub(crate) fn mission_listener(&mut self, mode: u32) {
        self.listener.distance_only = mode == 2;
        self.listener.mode = mode;
    }

    pub(crate) fn song(&self) -> Song {
        self.player.state
    }

    pub fn refresh_sounds(&mut self) {
        let Some(library) = &self.effects.library else {
            return;
        };
        let mut library = library.lock().unwrap();
        if self.generation == library.generation {
            return;
        }
        self.generation = library.generation;
        if let Some(track) = &mut self.player.stream
            && let Some(replacement) = &mut track.replacement
        {
            replacement.refresh(&mut library);
        }
        for effect in &mut self.effects.voices {
            if let Some(replacement) = &mut effect.replacement {
                replacement.refresh(&mut library);
            }
        }
    }

    pub fn effects_volume(&self) -> f32 {
        (6400 + self.effects.level.clamp(-6400, 0)) as f32 / 6400.
    }

    pub fn looping(&self) -> bool {
        self.player.stream.as_ref().is_some_and(Track::looping)
    }

    pub fn advance_music(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        self.refresh_sounds();
        self.music.fill([0.; 2]);
        if let Some(track) = &mut self.player.stream
            && track.looping()
        {
            track.update(files)?;
            track.advance(files, Some(&mut self.music), self.mission_music.as_mut())?;
        }
        Ok(())
    }

    pub fn stereo(&mut self, id: u16, channel: Option<u16>, repeat: bool, levels: [u16; 2]) {
        self.effects.stereo(
            &self.banks,
            id,
            channel,
            repeat,
            levels,
            self.milliseconds(),
        );
    }

    pub(crate) fn stop_effect(&mut self, id: u16) -> bool {
        self.effects.stop(self.milliseconds(), |s| s.id == id)
    }

    fn milliseconds(&self) -> u32 {
        (self.samples / 48) as u32
    }

    pub(crate) fn mix_tick(
        &mut self,
        files: &Files<impl ReadAt>,
        state: &crate::State,
    ) -> Result<()> {
        if state.total & 1 != 0 {
            self.service(files)?;
        }
        if !state.playing()
            && let Some(music) = &mut self.mission_music
        {
            music.restart();
        }
        self.advance(files, true, state.playing())
    }

    fn service(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        self.effects.service(&self.banks, self.milliseconds());
        if self.player.stream.is_some() && self.player.sequence.is_none() {
            self.player.sequence = Some(self.effects.sequence());
        }
        self.player.service(files)
    }

    fn advance(
        &mut self,
        files: &Files<impl ReadAt>,
        audible: bool,
        in_mission: bool,
    ) -> Result<()> {
        let now = self.milliseconds();
        let listener = self.listener.orientation();
        // Device outputs are linked newest first. The music output joins
        // on its first service, which can be later than the open request.
        let mut track = self.player.sequence.zip(self.player.stream.as_mut());
        let mut song = |track: &mut Track, out: &mut [[f32; 2]; 800]| -> Result<()> {
            let music = self
                .mission_music
                .as_mut()
                .filter(|_| in_mission && track.looping());
            track.advance(files, audible.then_some(&mut self.music), music)?;
            if audible {
                for (mix, music) in out.iter_mut().zip(self.music.iter()) {
                    mix[0] += music[0];
                    mix[1] += music[1];
                }
            }
            Ok(())
        };
        for effect in self.effects.voices.iter_mut().rev() {
            if let Some((_, music)) = track.take_if(|(seq, _)| *seq > effect.sequence) {
                song(music, &mut self.output)?;
            }
            let data = self.banks.data(effect.group);
            let muted = (effect.thunder && self.replace_thunder)
                || (self.mute_extra_voices && data.extra_voices.contains(&effect.sample));
            effect.advance(
                data,
                listener,
                now,
                (audible && !muted).then_some(&mut self.output),
            )?;
        }
        if let Some((_, music)) = track {
            song(music, &mut self.output)?;
        }
        self.samples += 800;
        Ok(())
    }

    pub fn request(
        &mut self,
        files: &mut Files<impl ReadAt>,
        pool: &mut crate::pool::Pool,
        ram: &mut Memory<'_>,
        op: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        let [a, b, c, d] = args;
        let now = self.milliseconds();
        match op {
            op::InitSongs..=op::VolumeSetting => {
                if op == op::FadeMusic && b == 10 {
                    self.effects.fade_scene(now, a, c != 0);
                }
                let result = self.player.request(files, pool, ram, op, args)?;
                if op == op::PlaySong
                    && let Some(library) = &self.effects.library
                    && let Some(id) = self.player.track
                    && let Some(track) = &mut self.player.stream
                {
                    track.replacement =
                        Some(custom::Playback::song(library, id, files.music_path(id)));
                }
                return Ok(result);
            }
            op::ListenerMode => self.listener.mode = a,
            op::ListenerDistance => self.listener.distance_only = a != 0,
            op::EffectVolume => self.set_effects_volume(a),
            op::StereoEffect => {
                let channel = (b != u32::MAX).then_some(b as u16);
                self.stereo(a as u16, channel, d != 0, [c as u16, (c >> 16) as u16]);
            }
            op::PositionEffect => {
                self.position_effect(ram.read(c)?, a as u16, ram.read(b)?, d != 0)
            }
            op::ActorEffect => self.actor(ram.read(d)?, a as u16, ram.read(b)?, c != 0),
            op::StopEffect => return Ok(self.stop_effect(a as u16).into()),
            op::StopChannel => {
                return Ok(self
                    .effects
                    .stop(now, |s| s.channel == Some(a as u16))
                    .into());
            }
            op::ResetEffects | op::CheckVolumes => {
                if op == op::ResetEffects || a == 0 {
                    self.effects.stop(now, |_| true);
                    let point = self.listener.place(ram.read(b)?, [0.; 3]);
                    self.effects.at(&self.banks, 79, Some(point), true, now);
                }
            }
            op::UpdateAudio => {
                self.listener.follow(ram.read(a)?);
                self.effects.retire_ended(now);
                self.player.tick(files)?;
            }
            op::AudioTime => return Ok(now),
            _ => return Err(format!("Invalid RFD audio service {op}")),
        }
        Ok(1)
    }
}

impl Audio {
    pub(crate) fn carry_library(&mut self, old: &mut Self) {
        self.effects.library = old.effects.library.take();
        self.mission_music = old.mission_music.take();
    }
}
