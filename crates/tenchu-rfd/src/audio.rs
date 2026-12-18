use crate::{
    files::{self, Files},
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::collections::HashMap;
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

#[derive(Clone, Copy, Pod, Zeroable)]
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
}

pub struct Audio {
    pub output: [[f32; 2]; 800],
    streams: HashMap<u32, Decoder>,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            output: [[0.; 2]; 800],
            streams: HashMap::new(),
        }
    }
}

impl Audio {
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
                self.streams.insert(a, Decoder::open(name, files)?);
            }
            op::MusicClose => {
                self.streams.remove(&a);
            }
            op::MusicRewind | op::MusicRead => {
                let decoder = self.streams.get_mut(&a).ok_or("Invalid music stream")?;
                if op == op::MusicRewind {
                    *decoder = Decoder::open(decoder.path.clone(), files)?;
                } else {
                    let mut count = 0;
                    ram.fill(b, c as usize, |dest| {
                        count = decoder.read(dest)?;
                        Ok(())
                    })?;
                    return Ok(count);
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
                let channels = voice.channels as usize;
                if !matches!(channels, 1 | 2) || voice.bits != 16 {
                    return Err(format!(
                        "Unsupported RFD sound format {channels}ch {}bit",
                        voice.bits
                    ));
                }
                let stride = channels * 2;
                let mut phase = u64::from(cursor);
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
            }
            _ => return Err(format!("Invalid audio service {op}")),
        }
        Ok(0)
    }
}
