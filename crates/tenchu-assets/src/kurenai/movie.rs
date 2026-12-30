//! NTSC movie catalog and PSS transport. Keep only the read buffer, pending
//! video start codes, PCM queue and reference pictures resident.
mod bits;
mod coefficients;
mod video;

use std::collections::VecDeque;

use super::{Assets, audio::stereo_stripes};
use crate::{ReadAt, Result, disc::Entry, pixels::Image, slice, text, u16_le, u32_le};

pub struct Stream {
    pub display_size: [u16; 2],
    movie: Entry,
    offset: u32,
    video: Vec<u8>,
    audio: VecDeque<[i16; 2]>,
    stripe: Vec<u8>,
    remaining: Option<u32>,
    decoder: video::Decoder,
}

impl<S: ReadAt> Assets<S> {
    pub fn movie(&self, number: u8) -> Result<Stream> {
        let row = self
            .object(0x2c1820, 78)?
            .nth(usize::from(number.wrapping_sub(1)))
            .ok_or_else(|| format!("Invalid Kurenai movie {number}"))?;
        let path = text(&row[..64])?;
        let path = path
            .trim_start_matches("cdrom0:\\")
            .trim_end_matches(";1")
            .replace('\\', "/");
        let display_size = [u16_le(row, 64)?, u16_le(row, 66)?];
        Ok(Stream {
            display_size,
            movie: self.disc.find(&path)?,
            offset: 0,
            video: Vec::new(),
            audio: VecDeque::new(),
            stripe: Vec::new(),
            remaining: None,
            decoder: video::Decoder::default(),
        })
    }
}

impl Stream {
    pub fn name(&self) -> &str {
        &self.movie.name
    }

    pub fn samples(&mut self, assets: &Assets<impl ReadAt>, output: &mut [[i16; 2]]) -> Result<()> {
        while self.audio.len() < output.len() && self.fill(assets)? {}
        for frame in output {
            *frame = self.audio.pop_front().unwrap_or([0; 2]);
        }
        Ok(())
    }

    pub fn prime(&mut self, assets: &Assets<impl ReadAt>) -> Result<()> {
        while self.audio.len() < 0x6000 / 4 && self.fill(assets)? {}
        Ok(())
    }

    pub fn next_image(&mut self, assets: &Assets<impl ReadAt>) -> Result<Option<Image>> {
        loop {
            let mut first = false;
            let mut end = None;
            for i in 0..self.video.len().saturating_sub(3) {
                if self.video[i + 2] == 1
                    && self.video[i] == 0
                    && self.video[i + 1] == 0
                    && self.video[i + 3] == 0
                {
                    if first {
                        end = Some(i);
                        break;
                    }
                    first = true;
                }
            }
            if end.is_none() && self.fill(assets)? {
                continue;
            }
            if !first {
                return Ok(self.decoder.finish());
            }
            let split = end.unwrap_or(self.video.len());
            let output = self.decoder.read(&self.video[..split])?;
            self.video.drain(..split);
            if output.is_some() {
                return Ok(output);
            }
        }
    }

    fn fill(&mut self, assets: &Assets<impl ReadAt>) -> Result<bool> {
        let count = (self.movie.size - self.offset).min(0x10000);
        if count == 0 {
            return Ok(false);
        }
        let data = assets
            .disc
            .file(&self.movie)
            .read(self.offset.into(), count as usize)?;
        // Every program pack in these files starts on a 16 KiB boundary.
        let mut at = 0;
        while at < data.len() {
            let prefix = slice(&data, at, 4)?;
            if prefix[..3] != [0, 0, 1] {
                return Err(format!(
                    "Invalid PSS start code in {} at {:#x}",
                    self.name(),
                    self.offset as usize + at
                ));
            }
            let code = prefix[3];
            if code == 0xb9 {
                break;
            }
            if code == 0xba {
                at += 14 + usize::from(slice(&data, at, 14)?[13] & 7);
                continue;
            }
            let length = u16::from_be_bytes(slice(&data, at + 4, 2)?.try_into().unwrap());
            let packet = slice(&data, at + 6, usize::from(length))?;
            if matches!(code, 0xe0 | 0xbd) {
                let header = slice(packet, 0, 3)?;
                let body = packet
                    .get(3 + usize::from(header[2])..)
                    .ok_or("Invalid PSS packet header")?;
                if code == 0xe0 {
                    self.video.extend_from_slice(body);
                } else {
                    self.pcm(body)?;
                }
            }
            at += usize::from(length) + 6;
        }
        self.offset += count;
        Ok(true)
    }

    fn pcm(&mut self, packet: &[u8]) -> Result<()> {
        let mut payload = packet.get(4..).ok_or("Truncated PSS private packet")?;
        if self.remaining.is_none() {
            let header = slice(payload, 0, 40)?;
            if &header[..4] != b"SShd"
                || &header[32..36] != b"SSbd"
                || u32_le(header, 8)? != 1
                || u32_le(header, 12)? != 48000
                || u32_le(header, 16)? != 2
                || u32_le(header, 20)? != 512
            {
                return Err("Unsupported Kurenai movie PCM format".into());
            }
            self.remaining = Some(u32_le(header, 36)?);
            payload = &payload[40..];
        }
        let remaining = self.remaining.as_mut().unwrap();
        let bytes = payload.len().min(*remaining as usize);
        *remaining -= bytes as u32;
        self.stripe.extend_from_slice(&payload[..bytes]);
        for block in self.stripe.chunks_exact(1024) {
            let mut frames = [[0; 2]; 256];
            stereo_stripes(block, &mut frames);
            self.audio.extend(frames);
        }
        let used = self.stripe.len() / 1024 * 1024;
        self.stripe.drain(..used);
        Ok(())
    }
}
