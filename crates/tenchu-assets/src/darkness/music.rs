use super::archive::Archive;
use crate::{
    ReadAt, Result,
    audio::stream::{Clip, Encoding, Track},
    disc::Disc,
    slice, u16_le, u32_le,
};
use oxideav_core::{CodecId, CodecParameters, Decoder, Error, Frame, Packet, TimeBase};
use oxideav_wma::registration::WmaDecoder;

pub const TRACK_COUNT: u16 = 66;

/// Music IDs index an executable table, independent of archive directory order.
pub fn names(exe: &[u8]) -> Result<Vec<String>> {
    let start = super::data_offset(0x455ea8)?;
    (0..usize::from(TRACK_COUNT))
        .map(|id| {
            let pointer = u32_le(exe, start + 4 * id)?;
            let bytes = super::xbox_address(exe, pointer as usize, 56)?;
            let name = crate::text(bytes)?;
            if !bytes.contains(&0) || !name.ends_with(".wma") || name.contains(['/', '\\', ':']) {
                return Err(format!("Invalid RFD track name {id}"));
            }
            Ok(name)
        })
        .collect()
}

/// The defeat screen picks a song by stage layout, even when the player
/// has selected a different character.
pub fn game_over(exe: &[u8]) -> Result<[u16; 3]> {
    let start = super::data_offset(0x4db390)?;
    let mut ids = [0; 3];
    for (i, id) in ids.iter_mut().enumerate() {
        *id = u16_le(exe, start + 2 * i)?;
        if *id >= TRACK_COUNT {
            return Err(format!("Invalid RFD game-over track {id}"));
        }
    }
    Ok(ids)
}

const ARCHIVE: &str = "MEDIA/S.CON";
const HEADER: usize = 2415;
const PACKET: usize = 8223;

// All retail cues have the same fixed-size single-payload ASF layout.
fn header(data: &[u8], size: usize) -> Result<(usize, u32)> {
    if slice(data, 0, 4)? != [0x30, 0x26, 0xb2, 0x75]
        || u32_le(data, 16)? != (HEADER - 50) as u32
        || slice(data, HEADER - 50, 4)? != [0x36, 0x26, 0xb2, 0x75]
        || u32_le(data, 122)? != PACKET as u32
        || u32_le(data, 2297)? != 0x20161
        || u32_le(data, 2301)? != 48000
        || !(23000..=36000).contains(&u32_le(data, 2305)?)
        || u16_le(data, 2309)? != 8192
        || u16_le(data, 2313)? != 10
        || slice(data, 2315, 10)? != [0, 0x88, 0, 0, 15, 0, 0, 0x80, 0, 0]
    {
        return Err("Unsupported RFD soundtrack header".into());
    }
    let count = u32_le(data, 86)? as usize;
    if count == 0 || count > size.saturating_sub(HEADER) / PACKET {
        return Err("Truncated RFD music packets".into());
    }
    let duration = u64::from_le_bytes(data[94..102].try_into().unwrap()) / 10000;
    let preroll = u64::from(u32_le(data, 110)?);
    let end = duration
        .checked_sub(preroll)
        .and_then(|v| u32::try_from(v).ok())
        .filter(|&n| (1..=360000).contains(&n))
        .ok_or("Invalid RFD track duration")?;
    Ok((count, end))
}

pub fn tracks(disc: &Disc<impl ReadAt>) -> Result<Vec<Track>> {
    if !disc.is_xbox() {
        return ps2(disc);
    }
    let archive = Archive::open(disc, ARCHIVE)?;
    archive
        .files
        .iter()
        .filter(|f| f.name.starts_with("bgm/") && f.name.ends_with(".wma"))
        .map(|m| {
            let data = archive.prefix(disc, m, HEADER)?;
            let (_, end) = header(&data, m.size as usize)?;
            Ok(Track {
                encoding: Encoding::RfdWma,
                path: m.name.clone(),
                channel: 0,
                start: 0,
                end,
                repeat: true,
            })
        })
        .collect()
}

fn ps2(disc: &Disc<impl ReadAt>) -> Result<Vec<Track>> {
    let executable = super::executable(disc)?;
    let positions = super::address(&executable, 0x3c3b80, 63 * 4)?;
    let sizes = super::address(&executable, 0x3c3c7c, 63 * 4)?;
    let file = disc.find("BIN/IS.BIN")?;
    (0..63)
        .map(|i| {
            let start = u32_le(positions, i * 4)?;
            let size = u32_le(sizes, i * 4)?;
            let end = start.checked_add(size).ok_or("WoH music extent overflow")?;
            if size == 0
                || end > file.size
                || !start.is_multiple_of(1024)
                || !size.is_multiple_of(1024)
            {
                return Err("Invalid WoH music table".into());
            }
            Ok(Track {
                encoding: Encoding::Ps2Pcm,
                path: "BIN/IS.BIN".into(),
                channel: 0,
                start,
                end,
                repeat: true,
            })
        })
        .collect()
}

pub fn label(index: usize, track: &Track) -> String {
    if track.encoding == Encoding::Ps2Pcm {
        let seconds = track.end.saturating_sub(track.start) / (48000 * 4);
        return format!(
            "Disc track {:02} · {}:{:02}",
            index + 1,
            seconds / 60,
            seconds % 60
        );
    }
    let seconds = track.end / 1000;
    let name = track
        .path
        .trim_start_matches("bgm/")
        .trim_end_matches(".wma")
        .to_ascii_uppercase();
    format!(
        "{:02} · {name} · {}:{:02}",
        index + 1,
        seconds / 60,
        seconds % 60
    )
}

pub struct Music {
    data: Vec<u8>,
    next: usize,
    end: usize,
    skip: usize,
    remaining: usize,
    decoder: WmaDecoder,
}

impl Music {
    pub fn open(disc: &Disc<impl ReadAt>, track: &Track) -> Result<Self> {
        let data = Archive::open(disc, ARCHIVE)?.read(disc, &track.path)?;
        Self::from_wma(data)
    }

    pub fn from_wma(data: Vec<u8>) -> Result<Self> {
        let (count, duration) = header(&data, data.len())?;
        let mut params = CodecParameters::audio(CodecId::new("wma2"));
        params.sample_rate = Some(48000);
        params.channels = Some(2);
        params.bit_rate = Some(u64::from(u32_le(&data, 2305)?) * 8);
        params.extradata = data[2315..2325].to_vec();
        let decoder = WmaDecoder::from_params(&params).map_err(|e| e.to_string())?;
        Ok(Self {
            data,
            next: HEADER,
            end: HEADER + count * PACKET,
            // The decoder emits two 2048-sample preroll blocks. Bound the
            // loop by the ASF playback duration to omit final packet padding.
            skip: 4096,
            remaining: duration as usize * 48,
            decoder,
        })
    }

    pub fn next_clip(&mut self) -> Result<Option<Clip>> {
        while self.remaining > 0 {
            match self.decoder.receive_frame() {
                Ok(Frame::Audio(audio)) => {
                    let data = audio.data.first().ok_or("Missing RFD sample data")?;
                    let skip = self.skip.min(data.len() / 8);
                    self.skip -= skip;
                    let length = (data.len() / 8 - skip).min(self.remaining);
                    if length == 0 {
                        continue;
                    }
                    self.remaining -= length;
                    let frames = data[skip * 8..(skip + length) * 8]
                        .chunks_exact(8)
                        .map(|frame| {
                            let sample = |i| {
                                (f32::from_le_bytes(frame[i..i + 4].try_into().unwrap()) * 32768.)
                                    .round() as i16
                            };
                            [sample(0), sample(4)]
                        })
                        .collect();
                    return Ok(Some(Clip {
                        rate: 48000,
                        frames,
                    }));
                }
                Ok(_) => return Err("Expected an RFD audio frame".into()),
                Err(Error::Eof) => return Err("Truncated RFD audio".into()),
                Err(Error::NeedMore) => {}
                Err(e) => return Err(e.to_string()),
            }
            if self.next == self.end {
                self.decoder.flush().map_err(|e| e.to_string())?;
            } else {
                let data = slice(&self.data, self.next, PACKET)?;
                if data[..6] != [0x82, 0, 0, 8, 0x5d, 4]
                    || data[18] != 8
                    || u32_le(data, 19)? != 8192
                {
                    return Err("Invalid RFD soundtrack packet".into());
                }
                let packet = Packet::new(0, TimeBase::new(1, 48000), data[27..27 + 8192].to_vec());
                self.decoder
                    .send_packet(&packet)
                    .map_err(|e| e.to_string())?;
                self.next += PACKET;
            }
        }
        Ok(None)
    }
}
