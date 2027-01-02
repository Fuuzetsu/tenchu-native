//! UMD playback. Decode from pipes, with one frame of video consumed per
//! nominal game tick. No game data is extracted to disk.
use super::*;
use crate::audio::output::Pcm;
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};

const MOVIES: [&str; 12] = [
    "MOVIE",
    "RIN_OP",
    "RIN_ED",
    "AYA_OP",
    "AYA_ED",
    "RIKI_OP",
    "RIKI_ED",
    "TETU_OP",
    "TETU_ED",
    "ONI_OP",
    "ONI_ED",
    "CREDITS_JP",
];

struct Decoder(Child);
impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Decoder {
    fn open(bytes: Vec<u8>, video: bool) -> Result<Self> {
        let mut cmd =
            Command::new(std::env::var_os("TENCHU_FFMPEG").unwrap_or_else(|| "ffmpeg".into()));
        cmd.args([
            "-nostdin",
            "-loglevel",
            "error",
            "-protocol_whitelist",
            "pipe",
            "-i",
            "pipe:0",
        ]);
        if video {
            cmd.args([
                "-an",
                "-pix_fmt",
                "rgba",
                "-vf",
                "scale=480:272",
                "-f",
                "rawvideo",
            ]);
        } else {
            cmd.args(["-vn", "-ac", "2", "-ar", "48000", "-f", "f32le"]);
        }
        let mut decoder = Self(
            cmd.arg("pipe:1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| {
                    format!("Cannot start Taizen media decoder. Check TENCHU_FFMPEG. {e}")
                })?,
        );
        let mut input = decoder.0.stdin.take().unwrap();
        std::thread::spawn(move || {
            let _ = input.write_all(&bytes);
        });
        Ok(decoder)
    }
    fn read(&mut self, buf: &mut [u8]) -> usize {
        let mut n = 0;
        let output = self.0.stdout.as_mut().unwrap();
        while n < buf.len() {
            match output.read(&mut buf[n..]) {
                Ok(0) | Err(_) => break,
                Ok(count) => n += count,
            }
        }
        n
    }
}

// PSMF carries ATRAC3plus inside private-stream 1. Concatenate its PES
// payloads before removing frame headers, which can span sector boundaries.
fn soundtrack(movie: &[u8]) -> Result<Vec<u8>> {
    let mut stream = Vec::new();
    for sector in movie.chunks_exact(2048).skip(1) {
        let pos = 14;
        if sector[pos..pos + 4] != [0, 0, 1, 0xbd] {
            continue;
        }
        let end = pos + 6 + u16::from_be_bytes([sector[pos + 4], sector[pos + 5]]) as usize;
        let payload = pos + 9 + sector[pos + 8] as usize;
        if let Some(bytes) = sector.get(payload..end)
            && bytes.len() >= 4
            && bytes[0] == 0
        {
            stream.extend_from_slice(&bytes[4..]);
        }
    }
    if !stream.starts_with(&[0x0f, 0xd0]) || stream.len() < 8 {
        return Err("Missing PSMF audio".into());
    }
    let frame = 16 + 8 * ((usize::from(stream[2] & 3) << 8) | usize::from(stream[3]));
    let mut out = vec![0; 96];
    out[..8].copy_from_slice(b"EA3\x01\x00\x60\xff\xff");
    out[32] = 1;
    out[34..36].copy_from_slice(&stream[2..4]);
    for chunk in stream.chunks_exact(frame) {
        if chunk[..4] != stream[..4] {
            return Err("Damaged PSMF audio".into());
        }
        out.extend_from_slice(&chunk[8..]);
    }
    Ok(out)
}

struct Movie {
    video: Decoder,
    sound: Option<Decoder>,
    frame: Vec<u8>,
}

#[derive(Default)]
pub(super) struct Media {
    output: Option<Pcm>,
    movie: Option<Movie>,
    track: Option<String>,
    music: Option<Decoder>,
    repeat: Option<Vec<u8>>,
}
impl Media {
    pub fn new() -> Self {
        let output = Pcm::new().map_err(|e| eprintln!("Taizen audio: {e}")).ok();
        Self {
            output,
            ..Default::default()
        }
    }
    pub fn frame(&self) -> Option<&[u8]> {
        self.movie.as_ref().map(|m| m.frame.as_slice())
    }
    pub fn reset(&mut self) {
        self.movie = None;
        self.track = None;
        self.music = None;
        self.repeat = None;
    }
    pub fn advance(&mut self, g: &mut Game, input: Input, settings: &Settings) -> Result<()> {
        if self.movie.is_none() {
            g.tick(input)?;
            if let Some(id) = g.take_movie()
                && let Some(name) = MOVIES.get(usize::from(id) - 1)
            {
                let movie = g.assets().file(g.language(), &format!("ARC/{name}"))?;
                self.reset();
                let sound = soundtrack(&movie)
                    .and_then(|b| Decoder::open(b, false))
                    .map_err(|e| eprintln!("{e}"))
                    .ok();
                match Decoder::open(movie, true) {
                    Ok(video) => {
                        self.movie = Some(Movie {
                            video,
                            sound,
                            frame: vec![0; WIDTH * HEIGHT * 4],
                        })
                    }
                    Err(e) => eprintln!("{e}"),
                }
            }
        }
        let mut pcm = [[0f32; 2]; 1600];
        if let Some(m) = self.movie.as_mut() {
            if input.buttons & 8 != 0 || m.video.read(&mut m.frame) != m.frame.len() {
                self.movie = None;
                return Ok(());
            }
            if let Some(audio) = m.sound.as_mut() {
                audio.read(bytemuck::cast_slice_mut(&mut pcm));
            }
        } else {
            if g.music() != self.track {
                self.reset();
                self.track = g.music();
                if let Some(path) = &self.track {
                    let bytes = if let Some(path) = settings.tracks.get(path) {
                        crate::audio::library::read(path, 64 * 1024 * 1024).ok()
                    } else {
                        None
                    };
                    let data = match bytes {
                        Some(b) => Ok(b),
                        None => g.assets().file(g.language(), path),
                    };
                    match data.and_then(|b| {
                        if g.music_looping() {
                            self.repeat = Some(b.clone())
                        }
                        Decoder::open(b, false)
                    }) {
                        Ok(m) => self.music = Some(m),
                        Err(e) => {
                            eprintln!("{path}: {e}");
                            g.music_finished()
                        }
                    }
                }
            }
            if let Some(decoder) = &mut self.music {
                let dest: &mut [u8] = bytemuck::cast_slice_mut(&mut pcm);
                let n = decoder.read(dest);
                if n < dest.len() {
                    if let Some(bytes) = self.repeat.as_ref()
                        && let Ok(mut next) = Decoder::open(bytes.clone(), false)
                        && next.read(&mut dest[n..]) != 0
                    {
                        self.music = Some(next);
                    } else {
                        self.reset();
                        g.music_finished();
                    }
                }
            }
            let volume = f32::from(g.music_volume()) / 100.;
            for (dest, fx) in pcm.iter_mut().zip(g.audio()) {
                for i in 0..2 {
                    dest[i] = (dest[i] * volume + fx[i]).clamp(-1., 1.);
                }
            }
        }
        if !settings.muted
            && let Some(output) = &self.output
        {
            output.write(&pcm);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires TENCHU_TAIZEN_DISC and FFmpeg"]
    fn movies() -> Result<()> {
        let path = std::env::var_os("TENCHU_TAIZEN_DISC").unwrap();
        let mut disc = Assets::open(source::open_disc(Path::new(&path))?)?;
        if let Some(europe) = std::env::var_os("TENCHU_ASSASSINS_DISC") {
            disc.connect(Localization::open(source::open_disc(Path::new(&europe))?)?);
        }
        for &language in disc.languages() {
            for name in MOVIES {
                let movie = disc.file(language, &format!("ARC/{name}"))?;
                let mut sound = Decoder::open(soundtrack(&movie)?, false)?;
                let mut video = Decoder::open(movie, true)?;
                let mut pixels = vec![0; WIDTH * HEIGHT * 4];
                let mut samples = [0; 12800];
                assert_eq!(video.read(&mut pixels), pixels.len(), "{name}");
                assert_eq!(
                    sound.read(&mut samples),
                    samples.len(),
                    "{name} {language:?}"
                );
            }
        }
        Ok(())
    }
}
