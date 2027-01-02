//! TgMD skeletons and the paired TgMT and KSTv character banks.
use super::{Assets, sequence::Sequence};
use crate::{
    ReadAt, Result,
    darkness::{collision::point, float},
    slice, u16_le, u32_le,
};

mod sole;
pub mod style;
pub use sole::SoleReferences;

pub const SLOTS: u16 = 81;
pub const BONES: usize = 27;
pub type Key = [i16; 4];
pub type Frame = [Key; BONES];

#[derive(Clone, Debug)]
pub struct Rig {
    pub parts: u32,
    pub parents: [Option<usize>; BONES],
    pub translations: [[f32; 3]; BONES],
    pub bind: [[f32; 16]; BONES],
}

#[derive(Debug, Default, Clone)]
pub struct Clip {
    pub end: u16,
    /// Includes the adjacent initialization row for zero-duration clips.
    pub frames: Vec<Frame>,
    pub sequence: Option<Sequence>,
}

#[derive(Debug)]
pub struct Bank {
    pub clips: Vec<Clip>,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn character_file(&self, slot: u16, field: usize) -> Result<Option<Vec<u8>>> {
        if slot >= SLOTS {
            return Err(format!("Invalid Kurenai character slot {slot}"));
        }
        let at = 0x2b4a90 + usize::from(slot) * 24 + field;
        let size = self.pointer(at + 4)?;
        if size == 0 {
            return Ok(None);
        }
        let file = self.disc.find("ARC/CHARA.BIN")?;
        self.disc
            .file(&file)
            .read(self.pointer(at)? as u64, size)
            .map(Some)
    }

    pub fn rigs(&self, slot: u16) -> Result<[Option<Rig>; 4]> {
        let mut rigs = std::array::from_fn(|_| None);
        let Some(data) = self.character_file(slot, 0)? else {
            return Ok(rigs);
        };
        match slice(&data, 0, 4)? {
            b"TgKP" => return Ok(rigs),
            b"TgMD" => (),
            _ => return Err(format!("Invalid Kurenai character file {slot}")),
        }
        let parts = super::skin::initial_parts(&data)?;
        for (i, rig) in rigs.iter_mut().enumerate() {
            let at = u32_le(&data, 4 + 4 * i)?;
            if at != u32::MAX {
                let model = data
                    .get(at as usize..)
                    .ok_or("Kurenai model outside file")?;
                let mut parsed = Rig::parse(model)?;
                parsed.parts = parts;
                *rig = Some(parsed);
            }
        }
        Ok(rigs)
    }

    /// EM03-1's ambush callback asks for motion 189, whose index is -1.
    /// SequenceCodeSet reads the preceding allocation tag. With zero in
    /// its unused half, the file header acts as masks and the first command
    /// is the terminator at byte 32.
    pub fn ambush_bind_sole(&self) -> Result<u16> {
        let definition = self.pointer(0x34aaf0 + 23 * 4)?;
        let entry = self.table(self.pointer(definition + 24)? + 189 * 6, 6)?;
        let resource = u16_le(entry, 2)?;
        let file = self
            .character_file(resource, 16)?
            .ok_or("Missing Kurenai ambush sequence")?;
        if u16_le(entry, 0)? != u16::MAX || u16_le(&file, 32)? != u16::MAX {
            return Err("Unexpected Kurenai ambush motion fallback".into());
        }
        u16_le(entry, 4)
    }

    pub fn motions(&self, slot: u16) -> Result<Option<Bank>> {
        let Some(data) = self.character_file(slot, 8)? else {
            return Ok(None);
        };
        let sequences = self.character_file(slot, 16)?;
        Bank::parse(&data, sequences.as_deref()).map(Some)
    }
}

impl Rig {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if slice(data, 0, 4)? != b"KMDs" {
            return Err("Invalid Kurenai skin model".into());
        }
        let links = slice(data, u32_le(data, 12)? as usize, BONES * 4)?;
        let offsets = slice(data, u32_le(data, 16)? as usize, BONES * 12)?;
        let matrices = slice(data, u32_le(data, 20)? as usize, BONES * 64)?;
        let mut rig = Self::skeleton(links, offsets)?;
        for i in 0..BONES {
            for j in 0..16 {
                rig.bind[i][j] = float(matrices, i * 64 + j * 4)?;
            }
        }
        Ok(rig)
    }

    fn skeleton(links: &[u8], offsets: &[u8]) -> Result<Self> {
        let mut rig = Self {
            parts: 0,
            parents: [None; BONES],
            translations: [[0.0; 3]; BONES],
            bind: [[0.0; 16]; BONES],
        };
        for i in 0..BONES {
            let parent = u16_le(links, i * 4 + 2)?;
            if u16_le(links, i * 4)? as usize != i
                || (parent != u16::MAX && parent as usize >= BONES)
            {
                return Err("Invalid Kurenai bone link".into());
            }
            rig.parents[i] = (parent != u16::MAX).then_some(usize::from(parent));
            rig.translations[i] = point(offsets, i * 12)?;
        }
        for i in 0..BONES {
            let mut next = Some(i);
            let mut seen = 0u32;
            while let Some(j) = next {
                if seen & (1 << j) != 0 {
                    return Err("Cyclic Kurenai skeleton".into());
                }
                seen |= 1 << j;
                next = rig.parents[j];
            }
        }
        Ok(rig)
    }
}

fn directory<'a>(data: &'a [u8], magic: &[u8; 4]) -> Result<Vec<Option<&'a [u8]>>> {
    let count = u32_le(data, 4)? as usize;
    if slice(data, 0, 4)? != magic || !(1..=4096).contains(&count) {
        return Err("Invalid Kurenai animation directory".into());
    }
    let mut end = data.len();
    let mut rows = Vec::with_capacity(count);
    for i in (0..count).rev() {
        let at = u32_le(data, 8 + i * 4)?;
        if at == u32::MAX {
            rows.push(None);
            continue;
        }
        let at = at as usize;
        if at < 8 + count * 4 || at >= end {
            return Err("Invalid Kurenai animation offset".into());
        }
        rows.push(Some(&data[at..end]));
        end = at;
    }
    rows.reverse();
    Ok(rows)
}

impl Clip {
    pub(super) fn parse(row: &[u8], adjacent: &[u8]) -> Result<Self> {
        let length = u16_le(row, 6)?;
        if slice(row, 0, 4)? != b"KMTv" || u16_le(row, 4)?.wrapping_add(2) != length {
            return Err("Invalid Kurenai animation header".into());
        }
        let end = length & 0x7ffe;
        let count = 1 + usize::from(end / 2);
        let mut keys = slice(row, 16, count * BONES * 8)?;
        if end == 0 {
            // _motionExecute reads two rows during selection, including
            // the next header or sector padding for a single-sample clip.
            keys = slice(adjacent, 16, 2 * BONES * 8)?;
        }
        let mut frames = Vec::with_capacity(count);
        for frame in keys.chunks_exact(BONES * 8) {
            let mut keys = [[0; 4]; BONES];
            for (word, bytes) in keys.iter_mut().flatten().zip(frame.chunks_exact(2)) {
                *word = i16::from_le_bytes([bytes[0], bytes[1]]);
            }
            frames.push(keys);
        }
        Ok(Self {
            end,
            frames,
            sequence: None,
        })
    }
}

impl Bank {
    pub fn parse(data: &[u8], sequences: Option<&[u8]>) -> Result<Self> {
        let motions = directory(data, b"TgMT")?;
        let commands = if let Some(data) = sequences {
            directory(data, b"KSTv")?
        } else {
            vec![None; motions.len()]
        };
        if motions.len() != commands.len() {
            return Err("Mismatched Kurenai sequence count".into());
        }
        let mut clips = Vec::with_capacity(motions.len());
        for (index, (row, commands)) in motions.into_iter().zip(commands).enumerate() {
            let row = row.ok_or("Missing Kurenai animation")?;
            let offset = u32_le(data, 8 + index * 4)? as usize;
            let mut clip = Clip::parse(row, &data[offset..])?;
            clip.sequence = commands.map(Sequence::parse).transpose()?;
            clips.push(clip);
        }
        Ok(Self { clips })
    }

    pub fn clip(&self, id: u16) -> Option<&Clip> {
        // The two file header words are included in motion IDs.
        self.clips.get(usize::from(id.checked_sub(2)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kurenai::sequence::Event;

    #[test]
    fn static_clip_and_two_word_indexing() {
        let mut data = b"TgMT\x01\0\0\0\x0c\0\0\0KMTv\xff\xff\x01\0".to_vec();
        data.resize(12 + 16 + BONES * 8, 0);
        data.resize(12 + 16 + 2 * BONES * 8, 0x4b);
        let mut sequence = b"KSTv\x01\0\0\0\xff\xff\xff\xff".to_vec();
        let bank = Bank::parse(&data, Some(&sequence)).unwrap();
        assert!(bank.clip(1).is_none());
        let clip = bank.clip(2).unwrap();
        assert_eq!(clip.end, 0);
        assert_eq!(clip.frames[1][4], [0x4b4b; 4]);
        assert!(clip.sequence.is_none());
        sequence[8..12].copy_from_slice(&12u32.to_le_bytes());
        assert!(Bank::parse(&data, Some(&sequence)).is_err());
        data.pop();
        assert!(Bank::parse(&data, None).is_err());
    }

    #[test]
    fn sequence_reads_all_mask_bits_and_validates_variable_records() {
        let mut data = vec![0u8; 32];
        data[15] = 0x80;
        data.extend([3, 0, 0, 0, 1, 0, 0, 0, 0x80, 0, 1, 0]);
        data.extend([
            3, 0, 42, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0x18, 0xfc, 0xff, 0xff, 0xf4, 1, 0, 0,
        ]);
        data.extend([0xff, 0xff]);
        let seq = Sequence::parse(&data).unwrap();
        assert_eq!(seq.commands[0].mask, Some(1 << 63));
        assert_eq!(
            seq.commands[0].event,
            Event::Motion {
                set: -128,
                clear: 1
            }
        );
        assert_eq!(
            seq.commands[1].event,
            Event::Move {
                direction: 2,
                speed: -1000,
                damping: 500
            }
        );
        for incorrect in [36, 44, 46] {
            let mut corrupted = data.clone();
            corrupted[incorrect] = if incorrect == 44 { 2 } else { 0xff };
            assert!(Sequence::parse(&corrupted).is_err());
        }
        assert!(Sequence::parse(&data[..60]).is_err());
    }
}
