use super::archive::Archive;
use crate::{
    ReadAt, Result,
    audio::stream::{Clip, Encoding, Track},
    disc::Disc,
    slice, u16_le, u32_le,
};
use oxideav_wma::{
    Version, WmaHeader,
    packet::{AssembledStream, PacketAssembler},
    stream_config::StreamConfig,
    vendor_decode::BlockSynth,
    vendor_frame::FrameParser,
};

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

fn stream_config(rate: u32, extra: &[u8]) -> Result<StreamConfig> {
    let wma = WmaHeader::parse(Version::V2, 48000, 2, rate * 8, 8192, extra)
        .map_err(|e| e.to_string())?;
    StreamConfig::derive(
        wma.version,
        wma.sample_rate,
        wma.channels,
        rate,
        wma.block_align,
        wma.flags2,
    )
    .map_err(|e| e.to_string())
}

pub struct Music {
    data: Vec<u8>,
    next: usize,
    end: usize,
    skip: usize,
    remaining: usize,
    config: StreamConfig,
    synth: BlockSynth,
    packet: Option<Packet>,
}

impl Music {
    pub fn open(disc: &Disc<impl ReadAt>, track: &Track) -> Result<Self> {
        let data = Archive::open(disc, ARCHIVE)?.read(disc, &track.path)?;
        Self::from_wma(data)
    }

    pub fn from_wma(data: Vec<u8>) -> Result<Self> {
        let (count, duration) = header(&data, data.len())?;
        let config = stream_config(u32_le(&data, 2305)?, &data[2315..2325])?;
        Ok(Self {
            data,
            next: HEADER,
            end: HEADER + count * PACKET,
            // The decoder emits two 2048-sample preroll blocks. Bound the
            // loop by the ASF playback duration to omit final packet padding.
            skip: 4096,
            remaining: duration as usize * 48,
            synth: BlockSynth::new(&config),
            config,
            packet: None,
        })
    }

    pub fn next_clip(&mut self) -> Result<Option<Clip>> {
        while self.remaining > 0 {
            if let Some(packet) = &mut self.packet
                && packet.left > 0
            {
                let mut frames = packet.frame(&mut self.synth, self.config.frame_length);
                let skip = self.skip.min(frames.len());
                self.skip -= skip;
                frames.drain(..skip);
                frames.truncate(self.remaining);
                if !frames.is_empty() {
                    self.remaining -= frames.len();
                    return Ok(Some(Clip {
                        rate: 48000,
                        frames,
                    }));
                }
                continue;
            }
            if self.packet.as_ref().is_some_and(|packet| !packet.aligned()) {
                self.synth.reset();
            }
            if self.next == self.end {
                return Err("Truncated RFD audio".into());
            }
            self.packet = Some(Packet::read(&self.config, &self.data[self.next..self.end])?);
            self.next += PACKET;
        }
        Ok(None)
    }
}

// A frame may end in the following packet. Keep just those two bodies so
// oxideav-wma's reader_at never scans the whole song. Synthesis overlaps
// packets, but each packet starts its own block-size sequence.
struct Packet {
    stream: AssembledStream,
    parser: FrameParser,
    bit: u64,
    left: u8,
}

impl Packet {
    fn read(config: &StreamConfig, data: &[u8]) -> Result<Self> {
        let mut packets = PacketAssembler::new(config);
        for data in data.chunks_exact(PACKET).take(2) {
            if data[..6] != [0x82, 0, 0, 8, 0x5d, 4] || data[18] != 8 || u32_le(data, 19)? != 8192 {
                return Err("Invalid RFD soundtrack packet".into());
            }
            packets
                .push_packet(&data[27..27 + 8192])
                .map_err(|e| e.to_string())?;
        }
        let first = packets.packets()[0];
        Ok(Self {
            stream: packets.finish(),
            parser: FrameParser::new(config, &[u64::from(first.body_bits)]),
            bit: first.frames_start_bit(),
            left: first.header.frame_count,
        })
    }

    // Keep the overlap across clean padding and exact carries, following
    // oxideav-wma 0.0.5 WmaDecoder::decode_packet.
    fn aligned(&self) -> bool {
        self.stream.packets.get(1).is_none_or(|next| {
            self.bit == next.frames_start_bit()
                || (next.header.carry_bits == 0 && self.bit <= next.body_start_bit)
        })
    }

    fn frame(&mut self, synth: &mut BlockSynth, length: u16) -> Vec<[i16; 2]> {
        let mut bits = self.stream.reader_at(self.bit);
        let Ok(frame) = self.parser.parse_frame(&mut bits) else {
            // Keep the declared playback duration on a damaged packet.
            synth.reset();
            let missing = std::mem::take(&mut self.left);
            return vec![[0; 2]; usize::from(length) * usize::from(missing)];
        };
        self.bit = bits.position() as u64;
        self.left -= 1;
        let mut samples = Vec::with_capacity(usize::from(length));
        for block in &frame.blocks {
            let channels = synth.block(block);
            let sample = |v: f64| (v as f32 * 32768.).round() as i16;
            samples.extend(
                channels[0]
                    .iter()
                    .zip(&channels[1])
                    .map(|(&l, &r)| [sample(l), sample(r)]),
            );
        }
        samples
    }
}

#[test]
fn packet_boundaries_match_the_stream_decoder() {
    use oxideav_core::{CodecId, CodecParameters, Decoder, Frame, TimeBase};
    use oxideav_wma::{registration::WmaDecoder, vendor_analysis::VendorEncoder};

    let mut params = CodecParameters::audio(CodecId::new("wma2"));
    params.sample_rate = Some(48000);
    params.channels = Some(2);
    params.bit_rate = Some(192000);
    params.extradata = vec![0, 0x88, 0, 0, 15, 0, 0, 0x80, 0, 0];
    let mut reference = WmaDecoder::from_params(&params).unwrap();
    let config = stream_config(24000, &params.extradata).unwrap();
    let mut encoder = VendorEncoder::new(&config).unwrap();
    let tone = |f: f64| (0..65536).map(|i| (f * f64::from(i)).sin() * 0.4).collect();
    encoder.push(&[tone(0.05), tone(0.09)]).unwrap();
    let mut data = Vec::new();
    for payload in encoder.finish().unwrap() {
        let mut packet = [0; PACKET];
        packet[..6].copy_from_slice(&[0x82, 0, 0, 8, 0x5d, 4]);
        packet[18] = 8;
        packet[19..23].copy_from_slice(&8192_u32.to_le_bytes());
        packet[27..27 + 8192].copy_from_slice(&payload);
        data.extend_from_slice(&packet);
        reference
            .send_packet(&oxideav_core::Packet::new(
                0,
                TimeBase::new(1, 48000),
                payload,
            ))
            .unwrap();
    }
    reference.flush().unwrap();
    let mut expected = Vec::new();
    while let Ok(Frame::Audio(audio)) = reference.receive_frame() {
        expected.extend(
            audio.data[0]
                .chunks_exact(4)
                .map(|b| (f32::from_le_bytes(b.try_into().unwrap()) * 32768.).round() as i16),
        );
    }
    assert!(data.len() >= PACKET * 3 && expected.iter().any(|&v| v != 0));
    let mut music = Music {
        end: data.len(),
        data,
        next: 0,
        skip: 4096,
        remaining: 48000,
        synth: BlockSynth::new(&config),
        config,
        packet: None,
    };
    let mut pcm = Vec::new();
    while let Some(clip) = music.next_clip().unwrap() {
        pcm.extend(clip.frames.into_iter().flatten());
    }
    assert!(pcm == expected[4096 * 2..(4096 + 48000) * 2]);
}
