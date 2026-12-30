//! Japanese sound banks, effect parameters and SPU2 stream reads.
use std::sync::Arc;

use super::Assets;
use crate::{
    ReadAt, Result,
    audio::{
        adpcm::Sample,
        stream::{Encoding, Track as Cue},
    },
    check_span,
    disc::{Disc, Entry},
    i16_le, u16_le, u32_le,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Bank {
    Common,
    Player(u8),
    Stage { episode: u8, offset: u8 },
    Cutscene { block: u8, number: u8 },
}

#[derive(Default)]
pub struct Sounds {
    pub samples: Vec<Arc<Sample>>,
    /// Maps logical stage effect IDs (3001 + index) to physical IDs.
    /// The rest of the exchange area is cleared on a bank change.
    pub exchange: Vec<u16>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Parameter {
    pub volume: u16,
    pub pitch_variation: i16,
}

/// Each SPU2 DMA interrupt retires one 16 KiB half.
const HALF_BYTES: u32 = 0x4000;
pub const HALF_FRAMES: usize = HALF_BYTES as usize / 4;

#[derive(Clone, Debug)]
pub struct Track {
    archive: Entry,
    offset: u32,
    bytes: u32,
}

impl Track {
    pub fn halves(&self) -> u32 {
        self.bytes.div_ceil(HALF_BYTES)
    }

    pub fn frames(&self) -> u32 {
        self.bytes / 4
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn sound_parameters(&self) -> Result<Vec<Parameter>> {
        let entry = self.disc.find("BIN/SP.BIN")?;
        self.disc
            .file(&entry)
            .read(0, 1536 * 4)?
            .chunks_exact(4)
            .map(|p| {
                Ok(Parameter {
                    volume: u16_le(p, 0)?,
                    pitch_variation: i16_le(p, 2)?,
                })
            })
            .collect()
    }

    pub fn stage_sound_index(&self, episode: u8, offset: u8) -> Result<u8> {
        if offset > 2 || episode > 39 {
            return Err(format!("Invalid Kurenai sound selector {episode}/{offset}"));
        }
        // The base game's 18-row array is followed by zero padding through row 20.
        let (base, row) = match episode {
            32.. => (0x2c3540, episode - 32),
            21.. => (0x2c3510, episode - 21),
            _ => (0x2c34d0, episode),
        };
        Ok(self.table(base + usize::from(row * 3 + offset), 1)?[0])
    }

    fn cut_sound_table(
        &self,
        table: usize,
        block: u8,
        stride: usize,
    ) -> Result<std::slice::ChunksExact<'_, u8>> {
        if block >= 19 {
            return Err(format!("Invalid Kurenai cutscene sound block {block}"));
        }
        self.object(self.pointer(table + usize::from(block) * 4)?, stride)
    }

    pub fn cut_sound_count(&self, block: u8) -> Result<u8> {
        Ok(self.cut_sound_table(0x2c33e0, block, 2)?.len() as u8)
    }

    pub fn sound_bank(&self, bank: Bank) -> Result<Sounds> {
        let count = |base, index| u16_le(self.table(base + index * 2, 2)?, 0);
        let mut exchange = Vec::new();
        let (path, count, offset, size) = match bank {
            Bank::Common => ("SOUND/SE_CM.KVB", 0x57, 0, 0x70ec0),
            Bank::Player(player) => {
                let i = usize::from(player == 1);
                (
                    "SOUND/PLAYER.SJ1",
                    count(0x462244, i)?,
                    self.pointer(0x462248 + 4 * i)?,
                    self.pointer(0x462250 + 4 * i)?,
                )
            }
            Bank::Stage { episode, offset } => {
                let i = usize::from(self.stage_sound_index(episode, offset)?);
                let position = self.pointer(0x2c2da0 + 4 * i)?;
                let size = self.pointer(0x2c2ed0 + 4 * i)?;
                let entry = self.disc.find("SOUND/SEVXT.SJ1")?;
                let mapping = self.disc.file(&entry).read(position as u64, size)?;
                exchange = mapping
                    .chunks_exact(2)
                    .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                    .collect();
                (
                    "SOUND/SESTG.SJ1",
                    count(0x2c2aa0, i)?,
                    self.pointer(0x2c2b40 + 4 * i)?,
                    self.pointer(0x2c2c70 + 4 * i)?,
                )
            }
            Bank::Cutscene { block, number } => {
                let row = |base, stride| {
                    self.cut_sound_table(base, block, stride)?
                        .nth(usize::from(number))
                        .ok_or_else(|| {
                            format!("Missing Kurenai cutscene sound bank {block}/{number}")
                        })
                };
                (
                    "SOUND/SECUT.SJ1",
                    u16_le(row(0x2c33e0, 2)?, 0)?,
                    u32_le(row(0x2c3430, 4)?, 0)? as usize,
                    u32_le(row(0x2c3480, 4)?, 0)? as usize,
                )
            }
        };
        let entry = self.disc.find(path)?;
        let data = self.disc.file(&entry).read(offset as u64, size)?;
        let samples = decode_bank(&data, usize::from(count))
            .map_err(|reason| format!("{path} at {offset:#x}: {reason}"))?;
        Ok(Sounds { samples, exchange })
    }

    pub fn music_track(&self, number: u8) -> Result<Track> {
        if number >= 75 {
            return Err(format!("Invalid Kurenai stream {number}"));
        }
        // BG_POS_TBL and BG_SIZE_TBL in the IOP image embedded in SLPS_253.84.
        let i = usize::from(number) * 4;
        let offset = u32_le(self.table(0x2d3acc + i, 4)?, 0)?;
        let bytes = u32_le(self.table(0x2d3bf8 + i, 4)?, 0)?;
        let archive = self.disc.find("BIN/2.BIN")?;
        check_span(offset.into(), bytes.into(), archive.size.into())?;
        Ok(Track {
            archive,
            offset,
            bytes,
        })
    }

    /// Transfer the open disc to the host music picker. Only cue numbers
    /// need to be saved. The shared PCM loader handles the stereo stripes.
    pub fn into_music_catalog(self) -> Result<(Disc<S>, Vec<Cue>)> {
        let mut cues = Vec::with_capacity(75);
        for id in 0..75 {
            let track = self.music_track(id)?;
            cues.push(Cue {
                encoding: Encoding::Ps2Pcm,
                path: "BIN/2.BIN".into(),
                channel: 0,
                start: track.offset,
                end: track.offset + track.bytes,
                repeat: true,
            });
        }
        Ok((self.disc, cues))
    }

    /// Read up to one ring starting at a half boundary, padding the final
    /// transfer with silence when it overlaps the following track.
    pub fn music_read(&self, track: &Track, half: u32, count: u32) -> Result<Vec<[i16; 2]>> {
        if half >= track.halves() || !(1..=32).contains(&count) {
            return Err(format!("Invalid Kurenai stream read {half}+{count}"));
        }
        let start = half * HALF_BYTES;
        let size = (track.bytes - start).min(count * HALF_BYTES);
        let bytes = self
            .disc
            .file(&track.archive)
            .read((track.offset + start).into(), size as usize)?;
        Ok(stereo_block(&bytes, count as usize))
    }
}

// The IOP file thread transfers the header and wave data separately. Entries
// start at one and refer to offsets relative to the start of the second DMA.
fn decode_bank(data: &[u8], count: usize) -> Result<Vec<Arc<Sample>>> {
    if u32_le(data, 0)? as usize != count {
        return Err("Inconsistent KVB sample count".into());
    }
    let start = ((count + 1) * 4).next_multiple_of(2048);
    let body = data.get(start..).ok_or("Truncated KVB header")?;
    let mut samples = Vec::with_capacity(count);
    for i in 1..=count {
        let offset = u32_le(data, i * 4)? as usize;
        let end = if i == count {
            body.len()
        } else {
            u32_le(data, (i + 1) * 4)? as usize
        };
        let sample = body.get(offset..end).ok_or("Invalid KVB sample offsets")?;
        if !offset.is_multiple_of(16) || !sample.chunks_exact(16).any(|block| block[1] & 1 != 0) {
            return Err(format!("Invalid or unterminated KVB sample {i}"));
        }
        samples.push(Arc::new(Sample::decode(sample)?));
    }
    Ok(samples)
}

fn stereo_block(bytes: &[u8], halves: usize) -> Vec<[i16; 2]> {
    let mut frames = vec![[0; 2]; HALF_FRAMES * halves];
    stereo_stripes(bytes, &mut frames);
    frames
}

pub(super) fn stereo_stripes(bytes: &[u8], frames: &mut [[i16; 2]]) {
    for (stripe, out) in bytes.chunks_exact(1024).zip(frames.chunks_exact_mut(256)) {
        let (left, right) = stripe.split_at(512);
        for (i, frame) in out.iter_mut().enumerate() {
            *frame = [left, right]
                .map(|channel| i16::from_le_bytes([channel[i * 2], channel[i * 2 + 1]]));
        }
    }
}

/// One event table maps each of four dedicated voices to up to 12 emitters.
pub type Ambience = [Vec<Emitter>; 4];

#[derive(Clone, Copy, Debug, Default)]
pub struct Emitter {
    pub position: [f32; 3],
    pub full_radius: f32,
    pub attenuation: f32,
    pub audible_radius: f32,
    pub sound: u16,
}

impl<S: ReadAt> Assets<S> {
    pub fn ambient_sounds(&self, stage: u8) -> Result<Ambience> {
        use crate::darkness::float;
        let (events, numbers, index) = match stage {
            0..=7 => (0x36a0d0, 0x36a110, stage),
            19..=26 => (0x36a0f0, 0x36a410, stage - 19),
            50 => (0x46278c, 0x36a710, 0),
            _ => return Err(format!("Missing Kurenai ambient stage {stage}")),
        };
        let table = self.pointer(events + 4 * usize::from(index))?;
        let emitters = self.object(table, 32)?;
        let channels = self.table(numbers + 96 * usize::from(index), 96)?;
        let mut rows = Ambience::default();
        for (row, indices) in rows.iter_mut().zip(channels.chunks_exact(24)) {
            for pair in indices.chunks_exact(2) {
                let id = i16_le(pair, 0)?;
                if id < 0 {
                    break;
                }
                let entry = emitters
                    .clone()
                    .nth(id as usize)
                    .ok_or("Invalid Kurenai sound emitter")?;
                row.push(Emitter {
                    position: [float(entry, 0)?, float(entry, 4)?, float(entry, 8)?],
                    full_radius: float(entry, 16)?,
                    attenuation: float(entry, 20)?,
                    audible_radius: float(entry, 24)?,
                    sound: u16_le(entry, 28)?,
                });
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kvb_keeps_loop_points_and_stops_at_the_next_offset() {
        let mut bank = vec![0; 2048 + 48];
        bank[0] = 2;
        bank[8] = 32;
        bank[2048 + 17] = 7;
        bank[2048 + 33] = 1;
        let samples = decode_bank(&bank, 2).unwrap();
        assert_eq!(samples[0].loop_start, Some(28));
        assert_eq!(samples[1].frames.len(), 28);
        bank[8] = 16;
        assert!(decode_bank(&bank, 2).is_err());
    }

    #[test]
    fn stream_stripes_preserve_signed_channels_and_clear_the_tail() {
        let mut data = [0u8; 2048];
        data[510..512].copy_from_slice(&(-423i16).to_le_bytes());
        data[1022..1024].copy_from_slice(&829i16.to_le_bytes());
        data[1536..1538].copy_from_slice(&(-180i16).to_le_bytes());
        let samples = stereo_block(&data, 4);
        assert_eq!(samples[255], [-423, 829]);
        assert_eq!(samples[256], [0, -180]);
        assert_eq!(samples.len(), 16384);
        assert!(samples[512..].iter().all(|&frame| frame == [0; 2]));
    }
}
