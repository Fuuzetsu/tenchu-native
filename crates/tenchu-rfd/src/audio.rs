pub(crate) mod playlist;
mod stream;
use crate::{
    files::{self, Files},
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::collections::HashMap;
use stream::Track;
use tenchu_assets::{ReadAt, Result, darkness::music::Music};

struct Decoder {
    path: String,
    music: Music,
    samples: Vec<[i16; 2]>,
    byte: usize,
}

impl Decoder {
    fn open(path: String, files: &Files<impl ReadAt>) -> Result<Self> {
        let music = Music::from_wma(files.cached(&path)?.to_vec())?;
        Ok(Self {
            path,
            music,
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

#[derive(Clone, Copy, Pod, Zeroable, Default)]
#[repr(C)]
struct Voice {
    channels: u32,
    rate: u32,
    bits: u32,
    volume: i32,
    pitch: i32,
    left: i32,
    right: i32,
    position: [f32; 3],
    minimum: f32,
    maximum: f32,
    rolloff: f32,
    spatial: u32,
    music: u32,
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
        if self.spatial != 0 {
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
        if !matches!(channels, 1 | 2) || self.bits != 16 {
            return Err(format!(
                "Unsupported RFD sound format {channels}ch {}bit",
                self.bits
            ));
        }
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

pub struct Audio {
    pub player: playlist::Player,
    pub output: [[f32; 2]; 800],
    pub music: Box<[[f32; 2]; 800]>,
    streams: HashMap<u32, Track>,
    current: Option<u32>,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            player: Default::default(),
            output: [[0.; 2]; 800],
            music: Box::new([[0.; 2]; 800]),
            streams: HashMap::new(),
            current: None,
        }
    }
}

impl Audio {
    pub fn looping(&self) -> bool {
        self.current
            .and_then(|id| self.streams.get(&id))
            .is_some_and(Track::looping)
    }

    pub fn advance_music(&mut self, files: &Files<impl ReadAt>) -> Result<()> {
        self.music.fill([0.; 2]);
        if let Some(track) = self.current.and_then(|id| self.streams.get_mut(&id))
            && track.looping()
        {
            track.update(files)?;
            track.advance(files, Some(&mut self.music))?;
        }
        Ok(())
    }

    pub fn request(
        &mut self,
        files: &Files<impl ReadAt>,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, _]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::MusicOpen => {
                let name = files::path(&ram.string(b)?)?;
                let decoder = Decoder::open(name, files)?;
                let packets = ram.bytes(c, stream::STORAGE)?.into_owned();
                self.streams.insert(a, Track::open(decoder, packets));
            }
            op::MusicClose => {
                if let Some(track) = self.streams.remove(&a) {
                    track.restore_packets(ram, b)?;
                }
                if self.current == Some(a) {
                    self.current = None;
                }
            }
            op::MusicUpdate..=op::MusicStopped => {
                let track = self.streams.get_mut(&a).ok_or("Invalid music stream")?;
                if op == op::MusicAdvance {
                    if b != 0 && self.current == Some(a) {
                        track.advance(files, Some(&mut self.music))?;
                        for (mix, song) in self.output.iter_mut().zip(self.music.iter()) {
                            mix[0] += song[0];
                            mix[1] += song[1];
                        }
                    } else {
                        track.advance(files, (b != 0).then_some(&mut self.output))?;
                    }
                } else {
                    if op == op::MusicPlay {
                        self.current = Some(a);
                    }
                    return track.control(files, op, b);
                }
            }
            op::Mix => {
                let voice: Voice = ram.read(a)?;
                let [data, size, cursor, step, offset, frames]: [u32; 6] = ram.read(b)?;
                let gains = voice.gains(ram.read(c)?);
                let dest = self
                    .output
                    .get_mut(offset as usize..)
                    .and_then(|s| s.get_mut(..frames as usize))
                    .ok_or("Invalid audio output span")?;
                let pcm = ram.bytes(data, size as usize)?;
                voice.mix(&pcm, gains, u64::from(cursor), step, dest)?;
            }
            _ => return Err(format!("Invalid audio service {op}")),
        }
        Ok(0)
    }
}
