use super::captions::Playback;
use super::raster::Canvas;
use crate::source::{DiscSource, open_disc};
use std::{
    ffi::OsStr,
    io::{Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use tenchu_assets::{
    Result,
    audio::stream::{Clip, Stream, Track},
    font::Font,
    frontend::Movie,
    game::GameAssets,
    script::Language,
    texture::Vram,
};

#[derive(Clone, Copy)]
struct Reel {
    path: &'static str,
    end: u32,
}

impl From<Movie> for Reel {
    fn from(movie: Movie) -> Self {
        Self {
            path: movie.path(),
            end: movie.last_frame(),
        }
    }
}

fn regional(movie: Movie, choices: crate::tenchu1::MenuArt) -> Option<(std::path::PathBuf, Reel)> {
    use crate::tenchu1::Opening;
    use tenchu_assets::tenchu1::Edition;
    let (edition, path, end) = match movie {
        Movie::Opening => match choices.opening {
            Opening::FollowTitle if !choices.us_title => return None,
            Opening::Gaisen => return None,
            // MENU.EXE passes 0x72b as the exclusive stop counter.
            Opening::FollowTitle | Opening::StealthAssassinsUs => {
                (Edition::StealthAssassinsUs, movie.path(), 0x72b)
            }
            // RNK plays the root-level streams through their last complete frame.
            Opening::Rittai => (Edition::Rittai, "OPEN03.STR", 1861),
        },
        Movie::Credits if choices.rnk_credits => (Edition::Rittai, "ENDING.STR", 5303),
        _ => return None,
    };
    let file = crate::tenchu1::discs::path(edition)?;
    let disc = open_disc(&file).ok()?;
    if Edition::detect(&disc).ok()? != edition {
        return None;
    }
    let entry = disc.find(path).ok()?;
    disc.xa_sector(entry.sector).ok()?;
    Some((file, Reel { path, end }))
}

struct Decoder {
    child: Option<Child>,
    frames: Option<Receiver<Result<Vec<u8>>>>,
    audio: Receiver<Result<Arc<Clip>>>,
    cancelled: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl Decoder {
    fn new(path: &Path, movie: Reel) -> Result<Self> {
        if cfg!(target_os = "android") || std::env::var_os("TENCHU_RUST_MOVIES").is_some() {
            return Self::portable(path, movie);
        }
        let configured = std::env::var_os("TENCHU_FFMPEG");
        Self::external(
            path,
            movie,
            configured
                .as_deref()
                .unwrap_or_else(|| OsStr::new("ffmpeg")),
            configured.is_none(),
        )
    }

    fn external(path: &Path, movie: Reel, ffmpeg: &OsStr, fallback: bool) -> Result<Self> {
        let disc = open_disc(path)?;
        let entry = disc.find(movie.path)?;
        disc.xa_sector(entry.sector)?;
        let audio_disc = open_disc(path)?;
        let child = Command::new(ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-nostdin",
                "-f",
                "psxstr",
                "-i",
                "pipe:0",
                "-map",
                "0:v:0",
                "-an",
                "-vf",
                "scale=320:240",
                "-pix_fmt",
                "rgba",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(error) if fallback && error.kind() == std::io::ErrorKind::NotFound => {
                return Self::portable(path, movie);
            }
            Err(error) => {
                return Err(format!(
                    "Start movie decoder {ffmpeg:?}: {error}. Check TENCHU_FFMPEG, or set TENCHU_RUST_MOVIES=1 to use the built-in decoder."
                ));
            }
        };
        let mut input = child.stdin.take().unwrap();
        let mut output = child.stdout.take().unwrap();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (send, frames) = mpsc::sync_channel(4);
        let (sound, audio) = mpsc::channel();
        let active = cancelled.clone();
        let feeder = thread::spawn(move || {
            let mut raw = [0; 2352];
            raw[1..11].fill(255);
            raw[15] = 2;
            for i in 0..entry.size.div_ceil(2048) {
                if active.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(sector) = disc.xa_sector(entry.sector + i) else {
                    break;
                };
                raw[16..].copy_from_slice(&sector);
                if input.write_all(&raw).is_err() {
                    break;
                }
            }
        });
        let reader = thread::spawn(move || {
            for frame in 1..movie.end {
                let mut bytes = vec![0; 320 * 240 * 4];
                if let Err(error) = output.read_exact(&mut bytes) {
                    let _ = send.send(Err(format!(
                        "{} ended at frame {frame}: {error}",
                        movie.path
                    )));
                    break;
                }
                if send.send(Ok(bytes)).is_err() {
                    break;
                }
            }
        });
        let audio_worker = Self::audio_worker(audio_disc, movie, cancelled.clone(), sound);
        Ok(Self {
            child: Some(child),
            frames: Some(frames),
            audio,
            cancelled,
            threads: vec![feeder, reader, audio_worker],
        })
    }
    fn audio_worker(
        audio_disc: tenchu_assets::disc::Disc<DiscSource>,
        movie: Reel,
        active: Arc<AtomicBool>,
        sound: mpsc::Sender<Result<Arc<Clip>>>,
    ) -> JoinHandle<()> {
        thread::spawn(move || {
            let result = (|| {
                let file = audio_disc.find(movie.path)?;
                let track = Track {
                    encoding: tenchu_assets::audio::stream::Encoding::Xa,
                    path: movie.path.into(),
                    channel: 1,
                    start: 0,
                    end: file.size.div_ceil(2048),
                    repeat: false,
                };
                let mut stream = Stream::open(&audio_disc, &track)?;
                let mut clip = Clip {
                    rate: 37800,
                    frames: vec![],
                };
                while !active.load(Ordering::Relaxed) {
                    let Some(sector) = stream.next(&audio_disc)? else {
                        break;
                    };
                    clip.rate = sector.rate;
                    clip.frames.extend(sector.frames);
                }
                Ok(Arc::new(clip))
            })();
            let _ = sound.send(result);
        })
    }

    fn portable(path: &Path, movie: Reel) -> Result<Self> {
        let disc = open_disc(path)?;
        let mut stream = tenchu_assets::movie::Stream::open(&disc, movie.path)?;
        let audio_disc = open_disc(path)?;
        let cancelled = Arc::new(AtomicBool::new(false));
        let active = cancelled.clone();
        let (send, frames) = mpsc::sync_channel(4);
        let reader = thread::spawn(move || {
            while !active.load(Ordering::Relaxed) {
                let frame = match stream.next(&disc) {
                    Ok(Some(frame)) => frame,
                    Ok(None) => break,
                    Err(error) => {
                        let _ = send.send(Err(error));
                        break;
                    }
                };
                if frame.number >= movie.end {
                    break;
                }
                if frame.size != [320, 240] {
                    let _ = send.send(Err("Unexpected movie dimensions".into()));
                    break;
                }
                if send.send(Ok(frame.rgba)).is_err() {
                    break;
                }
            }
        });
        let (sound, audio) = mpsc::channel();
        let audio_worker = Self::audio_worker(audio_disc, movie, cancelled.clone(), sound);
        Ok(Self {
            child: None,
            frames: Some(frames),
            audio,
            cancelled,
            threads: vec![reader, audio_worker],
        })
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
        self.frames.take();
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

pub struct Player {
    decoder: Decoder,
    movie: Movie,
    end: u32,
    captions: Option<Playback>,
    pixels: Vec<u8>,
    next: Option<Vec<u8>>,
    audio: Option<Arc<Clip>>,
    started: bool,
    frame: u32,
    elapsed: f64,
    font: Font,
    vram: Vram,
}

#[derive(Default)]
pub struct Update {
    pub changed: bool,
    pub finished: bool,
    pub audio: Option<Arc<Clip>>,
    pub voices: Vec<i16>,
}

impl Player {
    pub fn new(
        path: &Path,
        assets: &GameAssets<DiscSource>,
        movie: Movie,
        language: Language,
        choices: crate::tenchu1::MenuArt,
    ) -> Result<Self> {
        let mut vram = Vram::default();
        let font = Font::load(assets, &mut vram)?;
        let alternate = regional(movie, choices);
        let (path, reel) = alternate
            .as_ref()
            .map_or((path, movie.into()), |(file, reel)| (file.as_path(), *reel));
        Ok(Self {
            decoder: Decoder::new(path, reel)?,
            movie,
            end: reel.end,
            // Regional streams are self-contained. Gaisen's voice cues belong to its own edit.
            captions: alternate
                .is_none()
                .then(|| Playback::load(assets, movie, language))
                .transpose()?,
            pixels: vec![0; 320 * 240 * 4],
            next: None,
            audio: None,
            started: false,
            frame: 0,
            elapsed: 0.0,
            font,
            vram,
        })
    }
    pub fn subtitles(
        &mut self,
        assets: &GameAssets<DiscSource>,
        audio: Language,
        language: Option<Language>,
    ) -> Result<bool> {
        self.captions.as_mut().map_or(Ok(false), |track| {
            track.select(assets, self.movie, audio, language, self.frame)
        })
    }

    pub fn advance(&mut self, elapsed: Duration) -> Result<Update> {
        let mut update = Update::default();
        if self.next.is_none() && self.frame < self.end - 1 {
            match self.decoder.frames.as_ref().unwrap().try_recv() {
                Ok(frame) => self.next = Some(frame?),
                Err(mpsc::TryRecvError::Empty) => (),
                Err(_) => return Err("Movie decoder disconnected".into()),
            }
        }
        if !self.started {
            if self.audio.is_none() {
                match self.decoder.audio.try_recv() {
                    Ok(audio) => self.audio = Some(audio?),
                    Err(mpsc::TryRecvError::Empty) => (),
                    Err(_) => return Err("Movie audio decoder disconnected".into()),
                }
            }
            if self.next.is_none() || self.audio.is_none() {
                return Ok(update);
            }
            self.started = true;
            update.audio = self.audio.take();
            self.elapsed = 1.0 / 15.0;
        } else {
            self.elapsed += elapsed.as_secs_f64();
        }
        while self.elapsed >= 1.0 / 15.0 {
            if self.next.is_none() && self.frame < self.end - 1 {
                match self.decoder.frames.as_ref().unwrap().try_recv() {
                    Ok(frame) => self.next = Some(frame?),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(_) => return Err("Movie decoder disconnected".into()),
                }
            }
            if let Some(pixels) = self.next.take() {
                self.pixels = pixels;
                self.frame += 1;
                self.elapsed -= 1.0 / 15.0;
                update.changed = true;
                // DecodeMovieFrame returns the following STR frame's counter.
                if let Some(track) = &mut self.captions {
                    update.voices.extend(track.frame(self.frame + 1));
                }
            } else if self.frame >= self.end - 1 {
                update.finished = true;
                break;
            }
        }
        Ok(update)
    }
    pub fn paint(&mut self, canvas: &mut Canvas) {
        canvas.pixels.copy_from_slice(&self.pixels);
        if let Some(track) = &self.captions {
            super::captions::paint(canvas, track.text(), &mut self.font, &mut self.vram);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use web_time::Instant;
    #[test]
    #[ignore = "requires connected US and RNK discs plus TENCHU_DISC"]
    fn regional_movies_use_their_own_stream_endpoints_and_sound() {
        use crate::tenchu1::{MenuArt, Opening};
        let path = std::env::var_os("TENCHU_DISC").unwrap();
        let assets = GameAssets::open(open_disc(path.as_ref()).unwrap()).unwrap();
        assert!(regional(Movie::Opening, MenuArt::default()).is_none());
        assert!(
            regional(
                Movie::Opening,
                MenuArt {
                    us_title: true,
                    opening: Opening::Gaisen,
                    ..Default::default()
                }
            )
            .is_none()
        );
        for (movie, choices, end) in [
            (
                Movie::Opening,
                MenuArt {
                    us_title: true,
                    ..Default::default()
                },
                1835,
            ),
            (
                Movie::Opening,
                MenuArt {
                    opening: Opening::Rittai,
                    ..Default::default()
                },
                1861,
            ),
            (
                Movie::Credits,
                MenuArt {
                    rnk_credits: true,
                    ..Default::default()
                },
                5303,
            ),
        ] {
            assert!(regional(Movie::Ayame, choices).is_none());
            let mut player =
                Player::new(path.as_ref(), &assets, movie, Language::French, choices).unwrap();
            assert_eq!(player.end, end);
            let mut progress = Instant::now();
            let mut sound = false;
            loop {
                let update = player.advance(Duration::from_secs_f64(1.0 / 15.0)).unwrap();
                if let Some(audio) = update.audio {
                    assert_eq!(audio.rate, 37800);
                    assert!(audio.frames.len() > (end as usize - 16) * 2520);
                    sound = true;
                }
                assert!(update.voices.is_empty());
                if update.finished {
                    break;
                }
                if update.changed {
                    progress = Instant::now();
                } else {
                    thread::sleep(Duration::from_millis(1));
                }
                assert!(
                    progress.elapsed() < Duration::from_secs(15),
                    "Decoder stalled at {}",
                    player.frame
                );
            }
            assert_eq!(player.frame, end - 1);
            assert!(sound);
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; decodes every opening/training/ending frame and XA track"]
    fn all_movies_decode_to_the_source_endpoint_with_captions_and_audio() {
        let path = std::env::var_os("TENCHU_DISC").expect("Set TENCHU_DISC");
        let assets = GameAssets::open(open_disc(path.as_ref()).unwrap()).unwrap();
        for movie in [
            Movie::Opening,
            Movie::Training,
            Movie::Rikimaru,
            Movie::Ayame,
            Movie::Credits,
        ] {
            let mut player = Player::new(
                path.as_ref(),
                &assets,
                movie,
                Language::English,
                Default::default(),
            )
            .unwrap();
            let start = Instant::now();
            let mut frames = 0;
            let mut voices = Vec::new();
            let mut audio_frames = 0;
            loop {
                let update = player.advance(Duration::from_secs_f64(1.0 / 15.0)).unwrap();
                if let Some(audio) = update.audio {
                    assert_eq!(audio.rate, 37800);
                    audio_frames = audio.frames.len();
                }
                voices.extend(update.voices);
                if update.changed {
                    frames = player.frame;
                    if [60, 300, 520].contains(&frames)
                        && let Some(path) = std::env::var_os("TENCHU_FRONTEND_CAPTURE")
                    {
                        let mut canvas = Canvas::new(320);
                        player.paint(&mut canvas);
                        crate::frontend::tests::capture(
                            &canvas,
                            Path::new(&path),
                            &format!("{movie:?}-{frames}"),
                        );
                    }
                } else {
                    thread::sleep(Duration::from_millis(1));
                }
                if update.finished {
                    break;
                }
                assert!(
                    start.elapsed() < Duration::from_secs(90),
                    "{movie:?} decoder stalled at {}",
                    player.frame
                );
            }
            assert_eq!(frames, movie.last_frame() - 1);
            assert!(audio_frames as f64 / 37800.0 >= frames as f64 / 15.0);
            if movie != Movie::Opening {
                assert!(!voices.is_empty());
            }
            println!("{movie:?}: {frames} frames, {audio_frames} audio samples, voices {voices:?}");
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; compares movie cues at varied display cadences and cancels decoder workers"]
    fn display_cadence_and_early_exit_do_not_lose_movie_cues() {
        let path = std::env::var_os("TENCHU_DISC").expect("Set TENCHU_DISC");
        let assets = GameAssets::open(open_disc(path.as_ref()).unwrap()).unwrap();
        let mut reference = None;
        for hz in [60.0, 15.0, 5.0] {
            let mut player = Player::new(
                path.as_ref(),
                &assets,
                Movie::Training,
                Language::French,
                Default::default(),
            )
            .unwrap();
            let start = Instant::now();
            let mut voices = Vec::new();
            let mut tracks = 0;
            loop {
                let update = player.advance(Duration::from_secs_f64(1.0 / hz)).unwrap();
                voices.extend(update.voices);
                tracks += usize::from(update.audio.is_some());
                if update.finished {
                    break;
                }
                assert!(start.elapsed() < Duration::from_secs(30));
                if !update.changed {
                    thread::sleep(Duration::from_millis(1));
                }
            }
            let result = (
                player.frame,
                voices,
                tracks,
                player.captions.as_ref().unwrap().text().to_vec(),
            );
            if let Some(reference) = &reference {
                assert_eq!(&result, reference);
            } else {
                reference = Some(result);
            }
        }
        for _ in 0..8 {
            let player = Player::new(
                path.as_ref(),
                &assets,
                Movie::Opening,
                Language::English,
                Default::default(),
            )
            .unwrap();
            drop(player);
        }
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; missing default FFmpeg falls back, explicit paths and other startup errors remain actionable"]
    fn missing_decoder_falls_back_without_hiding_explicit_configuration_errors() {
        let path = std::env::var_os("TENCHU_DISC").expect("Set TENCHU_DISC");
        let missing = std::env::temp_dir()
            .join(format!("tenchu-missing-decoder-{}", std::process::id()))
            .join("ffmpeg.exe");
        assert!(!missing.exists());
        let decoder = Decoder::external(
            path.as_ref(),
            Movie::Training.into(),
            missing.as_os_str(),
            true,
        )
        .unwrap();
        assert!(decoder.child.is_none());
        let pixels = decoder
            .frames
            .as_ref()
            .unwrap()
            .recv_timeout(Duration::from_secs(30))
            .unwrap()
            .unwrap();
        assert_eq!(pixels.len(), 320 * 240 * 4);
        let audio = decoder
            .audio
            .recv_timeout(Duration::from_secs(30))
            .unwrap()
            .unwrap();
        assert_eq!(audio.rate, 37800);
        assert!(!audio.frames.is_empty());
        drop(decoder);
        for (program, fallback) in [(missing.as_os_str(), false), (path.as_os_str(), true)] {
            let error =
                match Decoder::external(path.as_ref(), Movie::Training.into(), program, fallback) {
                    Ok(_) => panic!("invalid configured decoder unexpectedly started"),
                    Err(error) => error,
                };
            assert!(error.contains("Check TENCHU_FFMPEG"), "{error}");
            assert!(error.contains("built-in decoder"), "{error}");
        }
    }
}
