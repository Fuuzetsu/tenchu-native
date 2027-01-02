use super::adpcm::Xa;
use crate::{ReadAt, Result, disc::Disc};

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Track {
    #[serde(default)]
    pub encoding: Encoding,
    pub path: String,
    pub channel: u8,
    pub start: u32,
    pub end: u32,
    pub repeat: bool,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Encoding {
    /// Start/end are 2048-byte disc sectors.
    #[default]
    Xa,
    /// S.CON member path and duration in milliseconds.
    RfdWma,
    /// Byte extents in IS.BIN, 48 kHz PCM, alternating 256-sample channels.
    Ps2Pcm,
    /// Whole .at3 member on a PSP UMD, decoded at the platform boundary.
    PspAtrac,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Clip {
    pub rate: u32,
    pub frames: Vec<[i16; 2]>,
}

pub struct Stream(Input);

enum Input {
    Xa {
        decoder: Xa,
        sector: u32,
        end: u32,
        channel: u8,
        coding: Option<u8>,
    },
    Pcm {
        file: crate::disc::Entry,
        offset: u32,
        end: u32,
    },
    Wma(Box<crate::darkness::music::Music>),
}

impl Stream {
    pub fn open<S: ReadAt>(disc: &Disc<S>, track: &Track) -> Result<Self> {
        if track.encoding == Encoding::PspAtrac {
            return Err("PSP ATRAC tracks need a platform decoder".into());
        }
        if track.encoding == Encoding::RfdWma {
            return Ok(Self(Input::Wma(Box::new(
                crate::darkness::music::Music::open(disc, track)?,
            ))));
        }
        let file = disc.find(&track.path)?;
        if track.encoding == Encoding::Ps2Pcm {
            if file.directory
                || track.start >= track.end
                || track.end > file.size
                || !track.start.is_multiple_of(1024)
                || !track.end.is_multiple_of(1024)
            {
                return Err(format!("PCM cue outside {}", track.path));
            }
            return Ok(Self(Input::Pcm {
                file,
                offset: track.start,
                end: track.end,
            }));
        }
        if file.directory || track.start > track.end || track.end > file.size.div_ceil(2048) {
            return Err(format!("XA cue outside {}", track.path));
        }
        let sector = file
            .sector
            .checked_add(track.start)
            .ok_or("XA extent overflow")?;
        let end = file
            .sector
            .checked_add(track.end)
            .ok_or("XA extent overflow")?;
        Ok(Self(Input::Xa {
            decoder: Xa::default(),
            sector,
            end,
            channel: track.channel,
            coding: None,
        }))
    }

    pub fn next<S: ReadAt>(&mut self, disc: &Disc<S>) -> Result<Option<Clip>> {
        match &mut self.0 {
            Input::Wma(music) => music.next_clip(),
            Input::Pcm { file, offset, end } => {
                if offset == end {
                    return Ok(None);
                }
                let size = (*end - *offset).min(64 * 1024);
                let bytes = disc.file(file).read(u64::from(*offset), size as usize)?;
                *offset += size;
                pcm(&bytes).map(Some)
            }
            Input::Xa {
                decoder,
                sector: cursor,
                end,
                channel,
                coding: previous,
            } => {
                while *cursor < *end {
                    let sector = disc.xa_sector(*cursor)?;
                    *cursor += 1;
                    if sector[0] != 1 || sector[1] != *channel || sector[2] & 0x24 != 0x24 {
                        continue;
                    }
                    let coding = sector[3];
                    if coding & !0x55 != 0 || coding & 0x40 != 0 {
                        return Err(format!("Unsupported XA coding {coding:#04x}"));
                    }
                    if previous.is_some_and(|v| v != coding) {
                        return Err("XA coding changes within a cue".into());
                    }
                    *previous = Some(coding);
                    let stereo = coding & 1 != 0;
                    let eight_bit = coding & 16 != 0;
                    let mut frames = Vec::new();
                    for group in sector[8..8 + 18 * 128].chunks_exact(128) {
                        frames.extend(decoder.group(group, stereo, eight_bit)?);
                    }
                    return Ok(Some(Clip {
                        rate: if coding & 4 != 0 { 18900 } else { 37800 },
                        frames,
                    }));
                }
                Ok(None)
            }
        }
    }
}

fn pcm(data: &[u8]) -> Result<Clip> {
    if !data.len().is_multiple_of(1024) {
        return Err("Partial PS2 stereo PCM block".into());
    }
    let mut frames = Vec::with_capacity(data.len() / 4);
    for block in data.chunks_exact(1024) {
        for i in 0..256 {
            frames.push([
                crate::u16_le(block, i * 2)? as i16,
                crate::u16_le(block, 512 + i * 2)? as i16,
            ]);
        }
    }
    Ok(Clip {
        rate: 48000,
        frames,
    })
}

impl Clip {
    pub fn load<S: ReadAt>(disc: &Disc<S>, track: &Track) -> Result<Self> {
        let mut stream = Stream::open(disc, track)?;
        let mut clip = Self {
            rate: 37800,
            frames: Vec::new(),
        };
        while let Some(sector) = stream.next(disc)? {
            clip.rate = sector.rate;
            clip.frames.extend(sector.frames);
        }
        if clip.frames.is_empty() && track.start != track.end {
            return Err(format!(
                "No XA audio in {} channel {}",
                track.path, track.channel
            ));
        }
        Ok(clip)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ps2_pcm_keeps_signed_stereo_channels_across_dma_blocks() {
        let mut data = vec![0; 2048];
        for (i, block) in data.chunks_exact_mut(1024).enumerate() {
            for sample in 0..256 {
                let value = (sample + i * 256) as i16;
                block[sample * 2..sample * 2 + 2].copy_from_slice(&value.to_le_bytes());
                block[512 + sample * 2..514 + sample * 2].copy_from_slice(&(-value).to_le_bytes());
            }
        }
        let clip = super::pcm(&data).unwrap();
        assert_eq!(clip.rate, 48000);
        assert_eq!(
            clip.frames,
            (0..512i16).map(|v| [v, -v]).collect::<Vec<_>>()
        );
        assert!(super::pcm(&data[..1023]).is_err());
    }
}
