use super::{Voice, banks::Samples};
use std::{collections::VecDeque, ops::Range};
use tenchu_assets::{Result, darkness::sounds::Sample};

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Slot {
    pub index: usize,
    pub channel: Option<u16>,
    pub id: u16,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Packet {
    stream: bool,
    span: Range<usize>,
    last: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Effect {
    pub slot: Option<Slot>,
    pub group: usize,
    pub thunder: bool,
    pub playing: bool,
    pub sequence: u64,
    pub replacement: Option<super::custom::Playback>,
    pub(super) sample: usize,
    voice: Voice,
    packets: VecDeque<Packet>,
    offset: usize,
    phase: u64,
    repeat: bool,
    end: bool,
    fading: bool,
    fade_start: u32,
    fade_time: i32,
    level: i32,
    mixer_level: i32,
    fade_level: i32,
    start_grace: u8,
    stop_grace: u8,
}

impl Effect {
    pub fn new(
        slot: Slot,
        group: usize,
        sample: usize,
        voice: Voice,
        repeat: bool,
        sequence: u64,
    ) -> Self {
        Self {
            slot: Some(slot),
            replacement: None,
            thunder: matches!(slot.id, 3022 | 3023),
            group,
            sample,
            voice,
            sequence,
            repeat,
            packets: VecDeque::with_capacity(2),
            offset: 0,
            phase: 0,
            playing: true,
            end: false,
            fading: false,
            fade_start: 0,
            fade_time: 0,
            level: 0,
            mixer_level: 0,
            fade_level: 0,
            start_grace: 10,
            stop_grace: 5,
        }
    }

    pub fn stereo(&mut self, level: i32, pan: i32) {
        self.level = level.clamp(-6400, 0);
        if (-6400..=6400).contains(&pan) {
            self.voice.left = -pan.max(0);
            self.voice.right = pan.min(0);
        }
        self.volume();
    }

    pub fn mixer_level(&mut self, level: i32) {
        self.mixer_level = level.clamp(-6400, 0);
        self.volume();
    }

    fn volume(&mut self) {
        let gain = (self.level + 6400) as f32 / 6400.;
        let master = (self.mixer_level + 6400) as f32 / 6400.;
        let fade = (self.fade_level + 6400) as f32 / 6400.;
        let scale = if self.voice.spatial { 1. } else { 0.3 };
        self.voice.volume = super::decibels(gain * (master * fade * scale));
    }

    pub fn fade(&mut self, now: u32, time: i32) {
        if !self.fading {
            self.fade_level = 0;
            self.fade_start = now;
            self.fade_time = time;
            self.fading = true;
        }
    }

    pub fn stop(&mut self, now: u32) {
        self.fade(now, 200);
        self.slot = None;
    }

    pub fn can_release(&self) -> bool {
        self.slot.is_none()
            && self.start_grace == 0
            && self.stop_grace == 0
            && !self.playing
            && self.packets.is_empty()
    }

    fn queue(&mut self, sample: &Sample) {
        const CHUNK: usize = 8192;
        let stream = self.offset >= sample.resident.len();
        let (start, read) = if stream {
            (
                sample.stream.start + self.offset - sample.resident.len(),
                CHUNK,
            )
        } else {
            // Even a short preload copy completes a read. The first
            // streamed bytes go into a separate packet.
            (
                sample.resident.start + self.offset,
                (sample.resident.len() - self.offset).min(CHUNK),
            )
        };
        let size = read.min(sample.bytes() - self.offset);
        self.offset += read;
        if self.offset >= sample.bytes() {
            if self.repeat {
                self.offset = 0;
            } else {
                self.end = true;
            }
        }
        self.packets.push_back(Packet {
            stream,
            span: start..start + size,
            last: self.end,
        });
    }

    pub fn update(&mut self, data: &Samples, now: u32) {
        if self.fading {
            let time = self.fade_time;
            let elapsed = now.wrapping_sub(self.fade_start) as i32;
            if elapsed >= time {
                self.fading = false;
                if self.playing {
                    self.playing = false;
                    self.repeat = false;
                    self.packets.clear();
                    self.phase = 0;
                }
            } else {
                self.fade_level = (-(elapsed.wrapping_mul(6400) / time)).clamp(-6400, 0);
                self.volume();
            }
        }
        while self.playing && !self.end && self.packets.len() < 2 {
            self.queue(&data.rows[self.sample]);
        }
        self.start_grace = self.start_grace.saturating_sub(1);
        if !self.playing && self.packets.is_empty() {
            self.stop_grace = self.stop_grace.saturating_sub(1);
        }
    }

    pub fn advance(
        &mut self,
        data: &Samples,
        listener: [[f32; 3]; 3],
        now: u32,
        mut output: Option<&mut [[f32; 2]; 800]>,
    ) -> Result<()> {
        if self.packets.is_empty() {
            return Ok(());
        }
        let step = self.voice.rate;
        let gains = self.voice.gains(listener);
        let mut written = 0;
        while written < 800
            && let Some(packet) = self.packets.front()
        {
            let end = packet.span.len() as u64 / 2 * 48000;
            let available = end.saturating_sub(self.phase).div_ceil(u64::from(step));
            let count = (available as usize).min(800 - written);
            if let Some(output) = &mut output {
                let bytes: &[u8] = if packet.stream {
                    &data.stream
                } else {
                    &data.resident
                };
                let span = &mut output[written..written + count];
                let replaced = if let Some(replacement) = &mut self.replacement {
                    replacement.mix(gains, self.repeat, span)?
                } else {
                    false
                };
                if !replaced {
                    self.voice
                        .mix(&bytes[packet.span.clone()], gains, self.phase, step, span)?;
                }
            }
            self.phase += count as u64 * u64::from(step);
            written += count;
            if self.phase >= end {
                self.phase -= end;
                if self.packets.pop_front().unwrap().last {
                    self.fade(now, 200);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(repeat: bool) -> (Effect, Samples) {
        let voice = Voice {
            channels: 1,
            rate: 22050,
            ..Default::default()
        };
        let slot = Slot {
            index: 0,
            channel: None,
            id: 1,
        };
        let mut effect = Effect::new(slot, 0, 0, voice, repeat, 1);
        let data = Samples {
            extra_voices: 0..0,
            rows: vec![Sample {
                rate: 22050,
                resident: 0..512,
                stream: 0..256,
            }],
            resident: bytemuck::cast_slice(&[8192i16; 256]).to_vec(),
            stream: std::sync::Arc::new(bytemuck::cast_slice(&[-16384i16; 128]).to_vec()),
        };
        effect.update(&data, 0);
        (effect, data)
    }

    #[test]
    fn a_short_preload_preserves_fractional_position_and_finishes_on_device_time() {
        let (mut effect, data) = sound(false);
        let mut out = [[0.; 2]; 800];
        effect
            .advance(&data, [[0.; 3]; 3], 0, Some(&mut out))
            .unwrap();
        assert_eq!(out[557], [0.25; 2]);
        assert_eq!(out[558], [-0.5; 2]);
        assert!(!effect.fading);
        out.fill([0.; 2]);
        effect
            .advance(&data, [[0.; 3]; 3], 16, Some(&mut out))
            .unwrap();
        assert_eq!(out[35], [-0.5; 2]);
        assert_eq!(out[36], [0.; 2]);
        effect.update(&data, 215);
        assert!(effect.playing);
        effect.update(&data, 216);
        assert!(!effect.playing);
    }

    #[test]
    fn stopped_loop_waits_for_both_grace_counts() {
        let (mut effect, data) = sound(true);
        effect.stop(0);
        for i in 1..10 {
            assert!(!effect.can_release());
            effect.update(&data, i * 40);
        }
        assert!(effect.can_release());
    }
}
