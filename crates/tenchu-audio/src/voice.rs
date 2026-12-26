use super::envelope::Envelope;
use std::sync::Arc;
use tenchu_assets::audio::{adpcm::Sample, bank::Bank, stream::Clip};

/// Render a source voice with its pitch, gains and envelope. Only looping samples
/// are limited to the cue window; unusable or excessively long voices return None.
pub fn clip(bank: &Arc<Bank>, id: i16, loop_frames: usize) -> Option<Clip> {
    let mut voice = Voice::stereo(bank, id, [127; 2], 36, 44_100)?;
    let sample = &bank.samples[voice.sample];
    let length = sample.frames.len();
    let limit = if sample.loop_start.is_some_and(|start| start < length) {
        loop_frames as f64
    } else {
        (length as f64 / voice.step).ceil() + 1.0
    };
    if limit > 44_100.0 * 30.0 {
        return None;
    }
    let frames: Vec<_> = (0..limit as usize)
        .map_while(|_| voice.frame(1))
        .map(|frame| frame.map(|sample| (sample * 32768.0).round().clamp(-32768.0, 32767.0) as i16))
        .collect();
    frames
        .iter()
        .flatten()
        .any(|&sample| sample != 0)
        .then_some(Clip {
            rate: 44_100,
            frames,
        })
}

pub(super) struct Voice {
    pub bank: Arc<Bank>,
    pub id: i16,
    pub note: u8,
    sample: usize,
    pub position: f64,
    step: f64,
    pub volume: [f32; 2],
    pub event_gain: [f32; 2],
    pub looping: bool,
    envelope: Envelope,
    pub during_pause: bool,
}

impl Voice {
    pub fn stereo(bank: &Arc<Bank>, id: i16, volume: [u8; 2], note: u8, rate: u32) -> Option<Self> {
        let mut voice = Self::new(bank, id, 127, 64, note, rate, false)?;
        for (gain, volume) in voice.volume.iter_mut().zip(volume) {
            *gain *= f32::from(volume) / 127.0;
        }
        voice.event_gain = volume.map(|v| f32::from(v.min(127)) / 127.0);
        Some(voice)
    }

    pub fn new(
        bank: &Arc<Bank>,
        id: i16,
        volume: u8,
        pan: u8,
        note: u8,
        rate: u32,
        during_pause: bool,
    ) -> Option<Self> {
        let Some(Some(program)) = bank.programs.get((id as u16 >> 4) as usize) else {
            return None;
        };
        let tone = program.tones.get((id & 15) as usize)?;
        let sample = bank.samples.get(tone.sample)?;
        if sample.frames.is_empty() {
            return None;
        }
        let event_volume = f32::from(volume.min(127)) / 127.0;
        let volume = f32::from(volume) / 127.0 * f32::from(bank.volume) / 127.0
            * f32::from(program.volume)
            / 127.0
            * f32::from(tone.volume)
            / 127.0;
        let pan = f32::from(pan.min(127));
        let pitch =
            (f64::from(note) - f64::from(tone.center) - f64::from(tone.fine) / 128.0) / 12.0;
        Some(Self {
            bank: bank.clone(),
            id,
            note,
            event_gain: [
                event_volume * ((127.0 - pan) / 63.0).min(1.0),
                event_volume * (pan / 64.0).min(1.0),
            ],
            looping: sample.loop_start.is_some_and(|s| s < sample.frames.len()),
            sample: tone.sample,
            position: 0.0,
            step: 44100.0 * pitch.exp2() / f64::from(rate),
            volume: [
                volume * ((127.0 - pan) / 63.0).min(1.0),
                volume * (pan / 64.0).min(1.0),
            ],
            envelope: Envelope::new(tone.adsr),
            during_pause,
        })
    }

    pub fn frame(&mut self, ticks: u64) -> Option<[f32; 2]> {
        let sample = &self.bank.samples[self.sample];
        let length = sample.frames.len();
        if self.position >= length as f64 {
            let start = sample.loop_start.filter(|&start| start < length)?;
            self.position =
                start as f64 + (self.position - length as f64) % (length - start) as f64;
        }
        for _ in 0..ticks {
            self.envelope.tick();
        }
        if self.envelope.finished() {
            return None;
        }
        let value = interpolate(sample, self.position as usize, self.position.fract() as f32)
            * self.envelope.volume()
            / 32768.0;
        self.position += self.step;
        Some(self.volume.map(|v| value * v))
    }

    // Process an entire block per active voice. A 32.32 phase accumulator
    // avoids software double-precision operations on every EE sample.
    pub(super) fn add_block(&mut self, output: &mut [[f32; 2]], mut clock: u32) -> bool {
        const ONE: f64 = 4294967296.0;
        let mut phase = (self.position * ONE) as u64;
        let step = (self.step * ONE).round() as u64;
        let sample = &self.bank.samples[self.sample];
        let end = (sample.frames.len() as u64) << 32;
        let repeat = sample.loop_start.map(|start| (start as u64) << 32);
        let mut held = self.envelope.held();
        for frame in output {
            if phase >= end {
                let Some(start) = repeat.filter(|&start| start < end) else {
                    return false;
                };
                phase = start + (phase - end) % (end - start);
            }
            if !held {
                clock += 44100;
                if clock >= 48000 {
                    clock -= 48000;
                    self.envelope.tick();
                    if self.envelope.finished() {
                        return false;
                    }
                    held = self.envelope.held();
                }
            }
            let fraction = (phase as u32) as f32 * (1.0 / 4294967296.0);
            let value = interpolate(sample, (phase >> 32) as usize, fraction)
                * self.envelope.volume()
                / 32768.0;
            frame[0] += self.volume[0] * value;
            frame[1] += self.volume[1] * value;
            phase += step;
        }
        self.position = phase as f64 / ONE;
        true
    }
}

#[inline]
fn interpolate(sample: &Sample, index: usize, fraction: f32) -> f32 {
    let length = sample.frames.len();
    let next = if index + 1 < length {
        index + 1
    } else {
        sample.loop_start.unwrap_or(index).min(length - 1)
    };
    let a = f32::from(sample.frames[index]);
    let b = f32::from(sample.frames[next]);
    a + (b - a) * fraction
}
