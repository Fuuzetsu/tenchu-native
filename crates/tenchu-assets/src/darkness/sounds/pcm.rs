//! Recordings in a bank are split between the resident MLP file and
//! sector-aligned chunks in its MLS companion.
use crate::{Result, slice, u32_le};
use std::ops::Range;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Sample {
    pub rate: u32,
    pub resident: Range<usize>,
    pub stream: Range<usize>,
}

impl Sample {
    fn parse(row: &[u8], prefix: &[u8], tail_size: usize) -> Result<Self> {
        let rate = u32_le(row, 16)?;
        if u32_le(row, 12)? != 0x10001
            || u32_le(row, 24)? != 0x100002
            || !(8000..=48000).contains(&rate)
        {
            return Err("Unsupported RFD sound format".into());
        }
        let frames = u32_le(row, 32)? as usize;
        if !(1..=4 * 1024 * 1024).contains(&frames) {
            return Err("Invalid RFD recording length".into());
        }
        let start = u32_le(row, 0)? as usize;
        let len = u32_le(row, 4)? as usize;
        slice(prefix, start, len)?;
        if !len.is_multiple_of(2)
            || len > frames * 2
            || (len < frames * 2 && !len.is_multiple_of(512))
        {
            return Err("Invalid RFD sound prefix".into());
        }
        let tail = u32_le(row, 8)? as usize;
        let end = tail
            .checked_add(frames * 2 - len)
            .filter(|&end| end <= tail_size)
            .ok_or("Invalid RFD sound stream")?;
        Ok(Self {
            rate,
            resident: start..start + len,
            stream: tail..end,
        })
    }

    pub fn bank(prefix: &[u8], tail_size: usize) -> Result<Vec<Self>> {
        let count = u32_le(prefix, 0)? as usize;
        if !(1..=1000).contains(&count) {
            return Err("Invalid RFD sound count".into());
        }
        slice(prefix, 4, count * 36)?
            .chunks_exact(36)
            .map(|row| Self::parse(row, prefix, tail_size))
            .collect()
    }

    pub fn clip(&self, prefix: &[u8], stream: &[u8]) -> Result<crate::audio::stream::Clip> {
        let first = prefix
            .get(self.resident.clone())
            .ok_or("Short RFD recording preload")?;
        let rest = stream
            .get(self.stream.clone())
            .ok_or("Short RFD recording stream")?;
        let frames = first
            .chunks_exact(2)
            .chain(rest.chunks_exact(2))
            .map(|v| [i16::from_le_bytes([v[0], v[1]]); 2])
            .collect();
        Ok(crate::audio::stream::Clip {
            rate: self.rate,
            frames,
        })
    }

    pub fn bytes(&self) -> usize {
        self.resident.len() + self.stream.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_read_starts_on_a_sector_even_after_a_short_prefix() {
        let mut bank = vec![0u8; 40 + 512];
        for (at, word) in [
            (0, 1u32),
            (4, 40),
            (8, 512),
            (12, 1024),
            (16, 0x10001),
            (20, 22050),
            (28, 0x100002),
            (36, 300),
        ] {
            bank[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
        let samples = Sample::bank(&bank, 1112).unwrap();
        assert_eq!(samples[0].resident, 40..552);
        assert_eq!(samples[0].stream, 1024..1112);
        assert!(Sample::bank(&bank, 1111).is_err());
        assert!(Sample::bank(&bank[..551], 1112).is_err());
        bank[8..12].copy_from_slice(&510u32.to_le_bytes());
        assert!(Sample::bank(&bank, 1114).is_err());
    }
}
