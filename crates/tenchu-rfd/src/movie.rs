//! The retail XMV files carry word-swapped WMV2 frames and, for three
//! fullscreen movies, interleaved 44.1 kHz stereo PCM.
mod controller;
pub(crate) use controller::Controller;

use super::Movies;
use std::ops::Range;
use tenchu_assets::Result;
use wmv_decoder::{
    YuvFrame,
    decoder::MacroblockDecoder,
    wmv2::{Wmv2FrameHeader, Wmv2Params},
};

fn word(data: &[u8], at: usize) -> Result<u32> {
    let b = data.get(at..at + 4).ok_or("Short XMV packet")?;
    Ok(u32::from_le_bytes(b.try_into().unwrap()))
}

struct Picture {
    time: u32,
    bytes: Range<usize>,
}

struct Movie {
    params: Wmv2Params,
    height: u32,
    extra: [u8; 4],
    data: Vec<u8>,
    pictures: Vec<Picture>,
    samples: Vec<[i16; 2]>,
    duration: u32,
}

fn format(data: &[u8]) -> Result<(u32, u32, u32)> {
    let width = word(data, 20)?;
    let height = word(data, 24)?;
    let audio = word(data, 32)? & 65535;
    if word(data, 12)? != u32::from_le_bytes(*b"xobX")
        || word(data, 16)? != 4
        || !matches!((width, height), (640, 480) | (144, 96) | (224, 168))
        || audio > 1
        || (audio == 1
            && (word(data, 36)? != 0x20001 || word(data, 40)? != 44100 || word(data, 44)? != 16))
    {
        return Err("Unsupported RFD XMV format".into());
    }
    Ok((width, height, audio))
}

impl Movie {
    fn parse(mut data: Vec<u8>) -> Result<Self> {
        let (width, height, audio) = format(&data)?;
        // Motion compensation addresses complete macroblocks, even below the visible tutorial rectangle.
        let params = Wmv2Params::new(width, height.next_multiple_of(16));
        let mut extra = None;
        let mut pictures = Vec::new();
        let mut samples = Vec::new();
        let mut time = 0u32;
        let mut packet = 0;
        let mut length = word(&data, 4)? as usize;
        let mut header = 36 + 12 * audio as usize;
        while packet < data.len() {
            let end = packet
                .checked_add(length)
                .filter(|&n| n <= data.len())
                .ok_or("XMV packet exceeds file")?;
            if length < 12 + header + 4 * audio as usize {
                return Err("Invalid XMV packet size".into());
            }
            let start = packet + header;
            length = word(&data, start)? as usize;
            let desc = word(&data, start + 4)?;
            let mut cursor = start + 12;
            let video_end = cursor + (desc & 0x7fffff) as usize;
            if video_end > end {
                return Err("XMV video exceeds packet".into());
            }
            let mut pcm = video_end..video_end;
            if audio != 0 {
                let size = (word(&data, cursor)? & 0x7fffff) as usize;
                if video_end + size > end || !size.is_multiple_of(4) {
                    return Err("Invalid XMV audio span".into());
                }
                cursor += 4;
                pcm.end += size;
            }
            if desc >> 31 != 0 {
                let flags = word(&data, cursor)?;
                let bits = ((flags & 63).reverse_bits() >> 16) | (((flags >> 6) & 7) << 7);
                if extra.replace(bits.to_be_bytes()).is_some() {
                    return Err("Unexpected XMV codec change".into());
                }
                cursor += 4;
            }
            for _ in 0..((desc >> 23) & 255) {
                let frame = word(&data, cursor)?;
                cursor += 4;
                let next = cursor + ((frame & 0x1ffff) as usize + 1) * 4;
                if next > video_end {
                    // OP_NTSC packet 0 counts the final WMV2 word as the
                    // first stereo sample. The picture needs all 208 bytes.
                    if packet == 0
                        && video_end == 2552
                        && cursor == 2348
                        && next == video_end + 4
                        && pcm.len() == 173576
                    {
                        pcm.start = next;
                    } else {
                        return Err("Truncated XMV picture".into());
                    }
                }
                for chunk in data[cursor..next].chunks_exact_mut(4) {
                    chunk.reverse();
                }
                time = time
                    .checked_add(frame >> 17)
                    .filter(|&n| n < 360000)
                    .ok_or("Excessive XMV duration")?;
                if pictures.len() >= 12000 {
                    return Err("Too many XMV pictures".into());
                }
                pictures.push(Picture {
                    time,
                    bytes: cursor..next,
                });
                cursor = next;
            }
            samples.extend(data[pcm].chunks_exact(4).map(|b| {
                [
                    i16::from_le_bytes([b[0], b[1]]),
                    i16::from_le_bytes([b[2], b[3]]),
                ]
            }));
            header = 0;
            packet = end;
        }
        if pictures.is_empty() {
            return Err("Empty XMV movie".into());
        }
        // XMV's nominal duration field includes the audio stream duration.
        let duration = (time + 33).max((samples.len() as u64 * 1000 / 44100) as u32);
        Ok(Self {
            params,
            height,
            extra: extra.ok_or("Missing WMV2 parameters")?,
            data,
            pictures,
            samples,
            duration,
        })
    }

    fn decoder(&self) -> MacroblockDecoder {
        let mut decoder = MacroblockDecoder::new(self.params.width, self.params.height);
        decoder.wmv2_set_extradata(&self.extra);
        decoder
    }
}

struct Playback {
    movie: Movie,
    decoder: MacroblockDecoder,
    image: YuvFrame,
    next: usize,
    phase: u64,
    cycle: u64,
    repeat: bool,
    gain: [f32; 2],
}

impl Playback {
    fn picture(&mut self, index: u32) -> Result<Option<Vec<u8>>> {
        let elapsed = (u64::from(index) * 1000 + 15) / 30;
        let duration = u64::from(self.movie.duration);
        if elapsed >= duration && !self.repeat {
            return Ok(None);
        }
        let time = (elapsed % duration) as u32;
        if self.cycle != elapsed / duration {
            self.decoder = self.movie.decoder();
            self.next = 0;
            self.phase = 0;
            self.cycle = elapsed / duration;
        }
        while let Some(p) = self.movie.pictures.get(self.next) {
            if p.time > time && self.next > 0 {
                break;
            }
            let data = &self.movie.data[p.bytes.clone()];
            let params = &self.movie.params;
            let header =
                Wmv2FrameHeader::parse(data, params.width.div_ceil(16), params.height.div_ceil(16))
                    .map_err(|e| format!("WMV2 header {}: {e}", self.next))?;
            self.decoder
                .decode_wmv2_frame(data, &header, params, &mut self.image)
                .map_err(|e| format!("WMV2 frame {}: {e}", self.next))?;
            self.next += 1;
        }
        let mut pixels = wmv_decoder::yuv420p_to_rgba(&self.image);
        pixels.truncate((self.movie.height * self.image.width * 4) as usize);
        Ok(Some(pixels))
    }
}

#[derive(Default)]
pub struct Xmv(Option<Playback>);

impl Movies for Xmv {
    fn open(&mut self, name: &str, data: Vec<u8>, repeat: bool) -> Result<()> {
        let movie = Movie::parse(data).map_err(|e| format!("{name}: {e}"))?;
        let image = YuvFrame::new(movie.params.width, movie.params.height);
        let decoder = movie.decoder();
        self.0 = Some(Playback {
            movie,
            decoder,
            image,
            next: 0,
            phase: 0,
            cycle: 0,
            repeat,
            gain: [0.; 2],
        });
        Ok(())
    }

    fn frame(&mut self, index: u32) -> Result<Option<Vec<u8>>> {
        self.0.as_mut().ok_or("RFD movie is closed")?.picture(index)
    }

    fn levels(&mut self, db: [i32; 2]) {
        if let Some(movie) = &mut self.0 {
            movie.gain = db.map(|v| 10f32.powf(v as f32 / 2000.) / 32768.);
        }
    }

    fn mix(&mut self, dest: &mut [[f32; 2]]) {
        let Some(movie) = &mut self.0 else { return };
        if movie.next == 0 {
            return;
        }
        let samples = &movie.movie.samples;
        for pair in dest {
            let index = (movie.phase / 160) as usize;
            let Some(a) = samples.get(index) else { break };
            let b = samples.get(index + 1).unwrap_or(a);
            let t = (movie.phase % 160) as f32 / 160.;
            for n in 0..2 {
                let s = a[n] as f32;
                pair[n] += (s + (b[n] as f32 - s) * t) * movie.gain[n];
            }
            movie.phase += 147;
        }
    }
    fn close(&mut self) {
        self.0 = None;
    }
}
