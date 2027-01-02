//! UMD playback. Decode from pipes, with one frame of video consumed per
//! nominal game tick. No game data is extracted to disk.
use super::*;
use crate::audio::output::Pcm;
use crate::audio::{atrac::Decoder, output::Command, replacements::mission::Music};
use std::sync::Arc;
use tenchu_assets::audio::stream::Clip;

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
    pub(super) output: Option<Pcm>,
    custom: Option<tenchu_audio::Music>,
    preview: bool,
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
    pub fn silence_weather(&mut self) {
        if let Some(output) = &mut self.output {
            output.stop_ambience();
        }
    }
    pub fn reset(&mut self) {
        self.silence_weather();
        self.movie = None;
        self.track = None;
        self.music = None;
        self.repeat = None;
        self.custom = None;
        self.preview(None);
    }
    pub(super) fn preview(&mut self, clip: Option<Arc<Clip>>) {
        if let Some(output) = &self.output
            && (clip.is_some() || self.preview)
        {
            self.preview = clip.is_some();
            output.output().send(Command::Preview(clip));
        }
    }
    pub fn advance(
        &mut self,
        g: &mut Game,
        input: Input,
        settings: &Settings,
        mission: &Music,
        audible: bool,
    ) -> Result<()> {
        self.preview(None);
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
        self.mix(g, settings, mission, input.buttons & 8 != 0, audible, false);
        Ok(())
    }
    pub(super) fn mix(
        &mut self,
        g: &mut Game,
        settings: &Settings,
        mission: &Music,
        skip: bool,
        audible: bool,
        network: bool,
    ) {
        let mut pcm = [[0f32; 2]; 1600];
        let master = f32::from(settings.volume) / 100.;
        let settings = &settings.taizen;
        if let Some(m) = self.movie.as_mut() {
            if skip || m.video.read(&mut m.frame) != m.frame.len() {
                self.movie = None;
                return;
            }
            if let Some(audio) = m.sound.as_mut() {
                audio.read(bytemuck::cast_slice_mut(&mut pcm));
                for sample in pcm.iter_mut().flatten() {
                    *sample *= master * f32::from(settings.movies) / 100.;
                }
            }
        } else {
            let track = g.music();
            let custom = track
                .as_ref()
                .filter(|path| {
                    g.playing()
                        && !g.in_scene()
                        && g.music_looping()
                        && !settings.tracks.contains_key(*path)
                })
                .and_then(|_| mission.clip());
            let changed = match (&self.custom, custom) {
                (Some(playing), Some(clip)) => !playing.uses(clip),
                (None, None) => false,
                _ => true,
            };
            if track != self.track || changed {
                self.reset();
                self.track = track;
                if let Some(clip) = custom {
                    self.custom = tenchu_audio::Music::new(clip.clone(), 48000, true);
                } else if let Some(path) = &self.track {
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
                            if !network {
                                g.music_finished()
                            }
                        }
                    }
                }
            }
            if let Some(player) = &mut self.custom {
                for frame in &mut pcm {
                    *frame = player.frame().unwrap_or_default();
                }
            } else if let Some(decoder) = &mut self.music {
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
                        if !network {
                            g.music_finished()
                        };
                    }
                }
            }
            let volume = f32::from(g.music_volume()) * f32::from(settings.music) / 10000.;
            let effects = f32::from(settings.effects) / 100.;
            for (dest, fx) in pcm.iter_mut().zip(g.audio()) {
                for i in 0..2 {
                    dest[i] = ((dest[i] * volume + fx[i] * effects) * master).clamp(-1., 1.);
                }
            }
        }
        if audible
            && !settings.muted
            && let Some(output) = &self.output
        {
            output.write(&pcm);
        }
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
