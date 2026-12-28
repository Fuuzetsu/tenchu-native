mod arena;
mod movesets;
mod progression;
mod reference;
mod starts;

use super::*;
use std::{
    cell::RefCell,
    fs::File,
    io::{Read, Seek, SeekFrom},
};
use tenchu_assets::disc::SectorFormat;

pub(crate) struct Source(RefCell<File>);
impl Source {
    pub(crate) fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        Ok(Self(RefCell::new(
            File::open(path).map_err(|e| e.to_string())?,
        )))
    }
}

impl ReadAt for Source {
    fn byte_len(&self) -> u64 {
        self.0.borrow().metadata().unwrap().len()
    }
    fn read_exact_at(&self, offset: u64, output: &mut [u8]) -> Result<()> {
        let mut file = self.0.borrow_mut();
        file.seek(SeekFrom::Start(offset))
            .and_then(|_| file.read_exact(output))
            .map_err(|e| e.to_string())
    }
}

pub(crate) fn event_tables() -> Result<tenchu_assets::darkness::events::Events> {
    tenchu_assets::darkness::events::Events::read(&tenchu_assets::darkness::executable(&disc()?)?)
}

pub(crate) fn files_from_disc() -> Result<files::Files<impl ReadAt>> {
    files::Files::open(disc()?)
}

pub(crate) fn disc() -> Result<Disc<Source>> {
    let path = std::env::var_os("TENCHU_RFD_DISC").ok_or("Set TENCHU_RFD_DISC")?;
    Disc::open(Source::open(path)?, SectorFormat::Iso, 0)
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn disc_identity_checks_game_tables_and_accepts_equivalent_executables() -> Result<()> {
    struct Changed(Disc<Source>, u64);
    impl ReadAt for Changed {
        fn byte_len(&self) -> u64 {
            self.0.source().byte_len()
        }

        fn read_exact_at(&self, offset: u64, output: &mut [u8]) -> Result<()> {
            self.0.source().read_exact_at(offset, output)?;
            if let Some(index) = self.1.checked_sub(offset)
                && let Some(byte) = output.get_mut(index as usize)
            {
                *byte ^= 1;
            }
            Ok(())
        }
    }
    let original = disc()?;
    verify(&original)?;
    use sha2::Digest;
    use tenchu_assets::darkness;
    let start = (original.start_sector() + u64::from(original.find("DEFAULT.XBE")?.sector)) * 2048;
    let changed = |offset| Disc::detect(Changed(disc()?, start + offset));
    // The reference disc and another compatible pressing can have different
    // file hashes even though all tables consumed by the Rust game match.
    let mut game = Game::open(changed(0x1000)?, None, Box::new(fixtures::EndMovies))?;
    game.advance_to_title()?;
    let original_hash = format!(
        "{:x}",
        sha2::Sha256::digest(darkness::executable(&original)?)
    );
    assert_ne!(game.executable_sha256(), original_hash);
    assert!(
        verify(&changed(0x184 + 8)?)
            .unwrap_err()
            .contains("41560027")
    );
    for offset in [0x370 + 12, 0x3f1000, 0x425000] {
        let disc = changed(offset)?;
        let data = darkness::executable(&disc)?;
        let error = verify(&disc).unwrap_err();
        assert!(error.contains("DEFAULT.XBE") && error.contains(darkness::GAME_DATA_SHA256));
        assert!(error.contains(&darkness::game_data_sha256(&data)?));
    }
    Ok(())
}

#[test]
fn invalid_media_and_traversal() {
    assert!(Disc::open([0; 8192], SectorFormat::Iso, 0).is_err());
    assert!(files::path("C:\\secrets").is_err());
    assert!(files::path(r"Z:\media\..\file").is_err());
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn title_to_rikimaru_prologue() -> Result<()> {
    story(false)
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn ayame_bamboo_forest() -> Result<()> {
    story(true)
}

fn story(ayame: bool) -> Result<()> {
    #[cfg(feature = "gpu")]
    let mut capture =
        std::env::var_os("TENCHU_RFD_FRAMES").map(|path| Capture::new(path.into(), ayame));
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mut bars = 0;
    fixtures::story(&mut game, ayame, |game| {
        let count = game
            .frame()
            .commands
            .iter()
            .filter(|c| matches!(c, Command::Draw(d) if d.letterbox))
            .count();
        if count > 0 {
            assert_eq!(count, 2);
            bars += 1;
        }
        #[cfg(feature = "gpu")]
        if let Some(c) = capture.as_mut() {
            c.draw(game)?;
            if !ayame && bars == 720 && count > 0 {
                c.compare_bars(game)?;
            }
        }
        Ok(())
    })?;
    if !ayame {
        assert!(bars >= 720);
    }
    Ok(())
}

#[cfg(feature = "gpu")]
pub(crate) struct Capture {
    ayame: bool,
    path: std::path::PathBuf,
    device: wgpu::Device,
    queue: wgpu::Queue,
    target: wgpu::Texture,
    renderer: crate::gpu::Renderer,
}
#[cfg(feature = "gpu")]
impl Capture {
    pub(crate) fn new(path: std::path::PathBuf, ayame: bool) -> Self {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            format,
            size: wgpu::Extent3d {
                width: 640,
                height: 480,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            view_formats: &[],
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        });
        let renderer = crate::gpu::Renderer::new(
            &device,
            &queue,
            format,
            [640, 480],
            adapter.get_info().backend == wgpu::Backend::Gl,
        );
        Self {
            path,
            ayame,
            device,
            queue,
            target,
            renderer,
        }
    }
    fn draw(&mut self, game: &Game<Source>) -> Result<()> {
        let tick = game.state().total;
        self.render(game)?;
        if self.ayame && tick == 2880 {
            self.compare_settings(game)?;
        }
        if matches!(
            tick,
            250 | 510
                | 548
                | 585
                | 1020
                | 1109
                | 1240
                | 1520
                | 1590
                | 1770
                | 1810
                | 2700
                | 2880
                | 2910
        ) {
            self.capture(&tick.to_string());
        }
        Ok(())
    }

    pub(crate) fn render(&mut self, game: &Game<Source>) -> Result<()> {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let view = self.target.create_view(&Default::default());
        let tick = game.state().total;
        self.renderer
            .draw(
                &self.device,
                &self.queue,
                game,
                &mut encoder,
                &view,
                [0., 0., 640., 480.],
            )
            .map_err(|e| format!("tick {tick}: {e}"))?;
        self.queue.submit([encoder.finish()]);
        Ok(())
    }

    pub(crate) fn options(&mut self, options: crate::gpu::Options) {
        self.renderer.configure(&self.device, [640, 480], options);
    }

    fn compare_bars(&mut self, game: &Game<Source>) -> Result<()> {
        use crate::gpu::Options;
        let original = self.capture("letterbox");
        self.renderer.configure(
            &self.device,
            [640, 480],
            Options {
                hide_cinematic_bars: true,
                ..Options::default()
            },
        );
        self.render(game)?;
        let full = self.capture("unmasked");
        let row = 640 * 4;
        assert!(original[..64 * row] != full[..64 * row]);
        assert!(original[64 * row..384 * row] == full[64 * row..384 * row]);
        assert!(original[384 * row..] != full[384 * row..]);
        self.renderer
            .configure(&self.device, [640, 480], Options::default());
        Ok(())
    }

    fn compare_settings(&mut self, game: &Game<Source>) -> Result<()> {
        use crate::gpu::Options;
        let original = self.capture("original");
        let view = game
            .frame()
            .primary_view()
            .ok_or("No camera for Bamboo Forest")?;
        let mut eye = view.view.inverse();
        eye.w_axis.y += 65.;
        let moved = view.projection * eye.inverse();
        let modern = Options {
            samples: 4,
            filtering: 6,
            magnification: 1,
            fog: false,
            ..Options::default()
        };
        for (name, options) in [
            (
                "collision",
                Options {
                    collision: crate::gpu::CollisionView::Overlay,
                    ..Options::default()
                },
            ),
            (
                "xray",
                Options {
                    collision: crate::gpu::CollisionView::Xray,
                    ..Options::default()
                },
            ),
            (
                "terrain",
                Options {
                    collision: crate::gpu::CollisionView::Only,
                    ..modern
                },
            ),
            ("filtered", modern),
            (
                "cubic",
                Options {
                    magnification: 2,
                    ..modern
                },
            ),
            (
                "pixel",
                Options {
                    magnification: 3,
                    ..modern
                },
            ),
            (
                "no-texture",
                Options {
                    textures: false,
                    ..modern
                },
            ),
            (
                "unlit",
                Options {
                    shading: false,
                    ..modern
                },
            ),
            (
                "exposure",
                Options {
                    exposure: 1.5,
                    ..modern
                },
            ),
            (
                "fog",
                Options {
                    fog_distance: 0.25,
                    fog_tint: [0.1, 0.15, 0.2],
                    haze: 0.5,
                    ..Options::default()
                },
            ),
            (
                "elevated",
                Options {
                    camera: Some(moved),
                    ..Options::default()
                },
            ),
            ("restored", Options::default()),
        ] {
            self.renderer.configure(&self.device, [640, 480], options);
            self.render(game)?;
            let data = self.capture(name);
            assert_eq!(data == original, name == "restored", "{name}");
        }
        Ok(())
    }

    pub(crate) fn capture(&self, name: &str) -> Vec<u8> {
        let dest = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 640 * 480 * 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &dest,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(640 * 4),
                    rows_per_image: None,
                },
            },
            self.target.size(),
        );
        self.queue.submit([encoder.finish()]);
        dest.slice(..)
            .map_async(wgpu::MapMode::Read, |result| result.unwrap());
        self.device.poll(wgpu::Maintain::Wait);
        let data = dest.slice(..).get_mapped_range();
        let file = File::create(self.path.join(format!(
            "rfd-{}-{name}.png",
            if self.ayame { "ayame" } else { "rikimaru" }
        )))
        .unwrap();
        let mut encoder = png::Encoder::new(file, 640, 480);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&data)
            .unwrap();
        data.to_vec()
    }
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn disc_movies() -> Result<()> {
    let disc = disc()?;
    let root = disc.find("MEDIA/MOVIE")?;
    let mut count = 0;
    let mut audible = 0;
    for dir in disc.entries(&root)?.into_iter().filter(|e| e.directory) {
        for entry in disc.entries(&dir)? {
            if !entry.name.to_ascii_lowercase().ends_with(".xmv") {
                continue;
            }
            let data = disc.file(&entry).read(0, entry.size as usize)?;
            let mut video = Xmv::default();
            let repeats = dir.name.eq_ignore_ascii_case("map");
            video.open(&entry.name, data, repeats)?;
            video.levels([0; 2]);
            let mut sound = false;
            let mut frames = 0;
            let first = video.frame(0)?.ok_or("Empty movie")?;
            for i in 1..6300 {
                let Some(picture) = video.frame(i).map_err(|e| format!("{}: {e}", entry.name))?
                else {
                    break;
                };
                let mut audio = [[0.; 2]; 1600];
                video.mix(&mut audio);
                sound |= audio.iter().any(|p| *p != [0.; 2]);
                frames = i + 1;
                if repeats && i >= 180 && picture == first {
                    break;
                }
            }
            assert!((50..6300).contains(&frames), "{}: {frames}", entry.name);
            if repeats {
                assert!((181..=191).contains(&frames), "{}: {frames}", entry.name);
            }
            video.close();
            audible += u32::from(sound);

            count += 1;
        }
    }
    assert_eq!((count, audible), (42, 3));
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn title_after_intro_movies() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::<Xmv>::default())?;
    let mut order = Vec::new();
    let mut sound = false;
    for _ in 0..16000 {
        let state = game.state();
        if state.movie > 0 && state.movie_frame >= 0 {
            if order.last() != Some(&state.movie) {
                order.push(state.movie);
            }
            sound |= game.samples().iter().flatten().any(|&s| s != 0.);
        }
        if state.title_phase == 1 {
            assert_eq!(order, [1, 4, 6, 2]);
            assert!(sound);
            assert!((13900..14000).contains(&state.total));
            return Ok(());
        }
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    Err(format!("Movie startup stalled at {:?}", game.state()))
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn options_save_and_reload() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::<Xmv>::default())?;
    game.advance_to_title()?;
    assert_eq!(game.state().auto_load, 20);
    let mut adjusted = false;
    for i in 0..1800 {
        let s = *game.state();
        let buttons = if i % 15 != 0 {
            0
        } else if s.save_phase >= 0 {
            Pad::A
        } else if s.option_phase == 3 && !adjusted {
            adjusted = true;
            Pad::RIGHT
        } else if s.option_phase == 3 {
            Pad::A
        } else if s.option_phase == 2 {
            if s.option_page == 8 || s.option_cursor == if adjusted { 5 } else { 1 } {
                Pad::A
            } else {
                Pad::DOWN
            }
        } else {
            match s.title_phase {
                1 => Pad::START,
                3 => Pad::A,
                4 if s.title_cursor == 0 => Pad::DOWN,
                4 => Pad::A,
                _ => 0,
            }
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Pad::default()
            }),
            None,
            None,
            None,
        ])?;
        if game.take_save_change() {
            let saved = game.save().ok_or("No RFD save")?.to_vec();
            assert!(valid_save(&saved));
            assert_eq!(saved[32 + 4], 2);
            drop(game);
            let mut corrupt = saved.clone();
            corrupt[36] ^= 1;
            assert!(!valid_save(&corrupt));
            let mut loaded = Game::open(disc()?, Some(saved), Box::<Xmv>::default())?;
            loaded.advance_to_title()?;
            assert_eq!(
                (loaded.state().auto_load, loaded.state().difficulty),
                (0, 2)
            );
            assert!(!loaded.take_save_change());
            drop(loaded);
            let mut damaged = Game::open(disc()?, Some(corrupt), Box::<Xmv>::default())?;
            damaged.advance_to_title()?;
            assert_eq!(damaged.state().auto_load, 10);
            assert!(!damaged.take_save_change());
            return Ok(());
        }
    }
    Err(format!("Save did not complete: {:?}", game.state()))
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn offline_accounts_return_to_title() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.advance_to_title()?;
    let saved = game.save().map(<[u8]>::to_vec);
    let mut picked = false;
    let mut entered = false;
    for tick in 0..1200 {
        let s = *game.state();
        if s.phase == 11 && s.title_phase == -1 && s.mode == 1 {
            entered = true;
        }
        if entered && s.title_phase == 1 {
            assert!(!game.exited());
            assert_eq!(game.save(), saved.as_deref());
            return Ok(());
        }
        let buttons = if picked {
            match tick {
                700 => Pad::A,
                750 | 800 | 850 => Pad::B,
                _ => 0,
            }
        } else if tick % 20 == 0 {
            match s.title_phase {
                1 => Pad::START,
                3 => Pad::A,
                4 if s.title_cursor == 0 => Pad::UP,
                4 => {
                    picked = true;
                    Pad::A
                }
                _ => 0,
            }
        } else {
            0
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Pad::default()
            }),
            None,
            None,
            None,
        ])?;
    }
    Err(format!(
        "Unable to leave offline account selection: {:?}",
        game.state()
    ))
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn local_versus() -> Result<()> {
    split_screen(false)
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn local_coop() -> Result<()> {
    split_screen(true)
}

fn split_screen(coop: bool) -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::split_screen(&mut game, coop)?;
    #[cfg(feature = "gpu")]
    if let Some(path) = std::env::var_os("TENCHU_RFD_FRAMES") {
        let mut c = Capture::new(path.into(), false);
        c.render(&game)?;
        let name = if coop { "coop" } else { "versus" };
        let original = c.capture(name);
        c.renderer.configure(
            &c.device,
            [640, 480],
            crate::gpu::Options {
                collision: crate::gpu::CollisionView::Overlay,
                ..Default::default()
            },
        );
        c.render(&game)?;
        let overlay = c.capture(&format!("{name}-overlay"));
        for start in [0, 320 * 4] {
            assert!(
                original
                    .chunks_exact(640 * 4)
                    .zip(overlay.chunks_exact(640 * 4))
                    .any(|(a, b)| a[start..start + 320 * 4] != b[start..start + 320 * 4]),
                "{name}, column {start}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn tutorial_lessons_and_training() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::<Xmv>::default())?;
    game.advance_to_title()?;
    let mut seen = [0, 0, 0, 0];
    let mut waiting = false;
    let mut page_frames = 0;
    #[cfg(feature = "gpu")]
    let mut capture =
        std::env::var_os("TENCHU_RFD_FRAMES").map(|path| Capture::new(path.into(), false));
    for i in 0..3000 {
        let s = *game.state();
        if waiting && s.tutorial_clip == 0 {
            assert_eq!(
                s.movie_frame, -1,
                "the closed clip must leave the draw queue"
            );
        }
        let buttons = if s.mode == 3 && s.stage == 28 && s.mission_time > 100 {
            #[cfg(feature = "gpu")]
            if let Some(c) = capture.as_mut() {
                c.render(&game)?;
                c.capture("training");
            }
            assert_eq!(seen, [9, 8, 8, 0]);
            assert!(page_frames > 60);
            assert_eq!(s.players[0].health, 100.);
            assert_eq!(s.player_ports, [0, -2]);
            return Ok(());
        } else if s.mode == 3 && s.stage == 28 && s.mission_flags & 0x100 != 0 {
            // stage/stage_lesson.cpp holds the timer while the first page
            // (slot 116) fades in and until the player accepts it.
            assert_eq!(s.mission_time, 0);
            if game
                .frame()
                .commands
                .iter()
                .any(|c| matches!(c,Command::Draw(d) if d.queue_slot == Some(116)))
            {
                page_frames += 1;
            }
            if page_frames == 75 {
                #[cfg(feature = "gpu")]
                if let Some(c) = capture.as_mut() {
                    c.render(&game)?;
                    c.capture("lesson");
                }
                Pad::A
            } else {
                0
            }
        } else if s.tutorial_clip != 0 {
            if s.tutorial_phase == 2 && game.host.playback.frames >= 12 && !waiting {
                assert_eq!(seen[s.tutorial_category as usize], s.tutorial_lesson);
                #[cfg(feature = "gpu")]
                if let Some(c) = capture.as_mut() {
                    c.render(&game)?;
                    if s.tutorial_category == 0 && s.tutorial_lesson == 0 {
                        c.capture("tutorial");
                    }
                }
                seen[s.tutorial_category as usize] += 1;
                waiting = true;
                Pad::B
            } else {
                0
            }
        } else if i % 10 != 0 {
            0
        } else if s.tutorial_phase >= 0 {
            waiting = false;
            let n = s.tutorial_category as usize;
            let limit = [9, 8, 8, 1][n];
            match s.tutorial_phase {
                0 if seen[n] == limit => Pad::DOWN,
                0 => Pad::A,
                1 if seen[n] == limit => Pad::B,
                1 if seen[n] > s.tutorial_lesson => Pad::DOWN,
                1 => Pad::A,
                _ => 0,
            }
        } else {
            match (s.mode, s.title_phase) {
                (1, 1) => Pad::START,
                (1, 3) => Pad::A,
                (1, 4) if s.title_cursor != 3 => Pad::DOWN,
                (1, 4) => Pad::A,
                (7 | 9, _) => Pad::A,
                (2 | 5 | 8 | 10, _) => Pad::START,
                _ => 0,
            }
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Pad::default()
            }),
            None,
            None,
            None,
        ])?;
    }
    Err(format!(
        "Could not enter training after {seen:?} lessons: {:?}",
        game.state()
    ))
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn mission_edits() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    assert!(game.move_player(0, [0.; 3]).is_err());
    fixtures::story(&mut game, true, |_| Ok(()))?;
    let state = *game.state();
    let mut counts = [Some(0); EQUIPMENT.len()];
    for (i, (code, _)) in EQUIPMENT.iter().enumerate() {
        if [3, 5, 8, 11, 12, 18].contains(code) {
            counts[i] = Some(10);
        }
    }
    game.set_inventory(0, &counts)?;
    let before = *game.state();
    assert_eq!(
        (before.total, before.rng, before.mission_time),
        (state.total, state.rng, state.mission_time)
    );
    assert_eq!(before.players[0].items[0], 1);
    assert_eq!(before.players[0].items[5], 10);
    counts[0] = Some(1);
    counts[4] = Some(25);
    assert!(game.set_inventory(0, &counts).is_err());
    assert_eq!(game.state(), &before);
    counts[2] = Some(0);
    game.set_inventory(0, &counts)?;
    assert_eq!(game.state().players[0].items[5], 25);
    assert_eq!(game.state().players[0].items[3], 0);
    let actor = *game.actors().iter().find(|a| a.sight > 0.).unwrap();
    let mut pos = actor.position;
    pos[0] += 10.;
    game.move_actor(actor.slot, pos)?;
    assert_eq!(
        game.actors()
            .iter()
            .find(|a| a.slot == actor.slot)
            .unwrap()
            .position,
        pos
    );
    game.move_actor(actor.slot, actor.position)?;
    let mut pos = state.players[0].position;
    pos[0] += 5.;
    game.move_player(0, pos)?;
    assert_eq!(game.state().players[0].position, pos);
    assert_eq!(game.state().total, state.total);
    game.set_tweaks(Tweaks {
        sight_percent: 50,
        keep_active: true,
        ..Default::default()
    });
    let pads = [Some(Pad::default()), None, None, None];
    game.tick(pads)?;
    assert_eq!(
        game.actors()
            .iter()
            .find(|a| a.slot == actor.slot)
            .unwrap()
            .sight,
        actor.sight * 0.5
    );
    game.remove_actor(actor.slot)?;
    for _ in 0..6 {
        game.tick(pads)?;
    }
    assert!(!game.actors().iter().any(|a| a.slot == actor.slot));
    let mut shuriken = [Some(0); EQUIPMENT.len()];
    shuriken[4] = Some(2);
    game.set_inventory(0, &shuriken)?;
    for i in 0..120 {
        let buttons = match i {
            0 => Pad::RIGHT,
            36 => Pad::Y,
            _ => 0,
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Pad::default()
            }),
            None,
            None,
            None,
        ])?;
    }
    assert_eq!(game.state().players[0].selected, 5);
    assert_eq!(game.state().players[0].items[5], 1);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn guard_encounter() -> Result<()> {
    // Guard 23 faces negative X on the first patrol. Move within his
    // cone, let his original attack connect, and compare the same hit.
    let encounter = |tweaks: Tweaks| -> Result<State> {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let guard = |game: &Game<Source>| *game.actors().iter().find(|a| a.id == 23).unwrap();
        let [x, y, z] = guard(&game).position;
        game.move_player(0, [x - 220., y, z])?;
        game.set_tweaks(tweaks);
        let mut visible = false;
        for _ in 0..488 {
            game.tick([Some(Pad::default()), None, None, None])?;
            if let Some(check) = game.sighting(guard(&game).slot) {
                visible |= check.result == SightResult::Visible;
            }
            if tweaks.stealth {
                assert_eq!(guard(&game).alert, 0);
            }
        }
        assert_ne!(visible, tweaks.stealth);
        Ok(*game.state())
    };
    let ordinary = encounter(Tweaks::default())?;
    let protected = encounter(Tweaks {
        armor: Some(true),
        ..Default::default()
    })?;
    let immune = encounter(Tweaks {
        god_mode: true,
        ..Default::default()
    })?;
    let hidden = encounter(Tweaks {
        stealth: true,
        ..Default::default()
    })?;
    let health = ordinary.players[0].health;
    assert!(health < 100.);
    assert_eq!(ordinary.players[0].action, 73);
    assert!((protected.players[0].health - (100. - (100. - health) * 0.7)).abs() < 0.00001);
    assert_eq!(immune.players[0].health, 100.);
    for other in [protected, immune] {
        assert_eq!(ordinary.rng, other.rng);
        assert_eq!(ordinary.players[0].action, other.players[0].action);
        assert_eq!(ordinary.players[0].position, other.players[0].position);
    }
    assert_eq!(hidden.players[0].health, 100.);
    assert_ne!(hidden.players[0].action, 73);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn mission_actor_placement() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::story(&mut game, true, |_| Ok(()))?;
    let initial = *game.state();
    let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
    let [x, y, z] = guard.position;
    let floor = game
        .floor([x, y - 400., z])?
        .ok_or("No floor under guard")?;
    let point = game
        .trace([x - 20., y - 200., z], [x + 20., y + 200., z])?
        .ok_or("No hit through guard's floor")?;
    assert_eq!(floor, guard.position);
    assert_eq!(point, guard.position);
    assert_eq!(*game.state(), initial);
    let pos = game
        .floor([x - 250., y, z])?
        .ok_or("No floor for new guard")?;
    let slot = game.spawn_actor(guard.slot, pos, 0.45)?;
    let pads = [Some(Pad::default()), None, None, None];
    game.set_tweaks(Tweaks {
        keep_active: true,
        stealth: true,
        ..Default::default()
    });
    for _ in 0..60 {
        game.tick(pads)?;
    }
    let added = *game
        .actors()
        .iter()
        .find(|a| a.slot == slot)
        .ok_or("Missing spawned guard")?;
    assert_eq!(added.position, pos);
    assert_eq!(added.heading, 0.45);
    assert!(added.height < -100.);
    assert_eq!(
        (added.id, added.model, added.maximum),
        (guard.id, guard.model, guard.maximum)
    );
    game.kill_actor(slot)?;
    assert_eq!(
        game.actors()
            .iter()
            .find(|a| a.slot == slot)
            .unwrap()
            .health,
        0.
    );
    for _ in 0..240 {
        game.tick(pads)?;
    }
    let fallen = game.actors().iter().find(|a| a.slot == slot).unwrap();
    assert_eq!(
        (fallen.action, fallen.alert, fallen.state),
        (23, 16, 0x8000)
    );
    // Missing off-screen bone evaluation used to put the fallen actor
    // more than 15,000 units from the spawn point.
    for (actual, start) in fallen.position.iter().zip(pos) {
        assert!((actual - start).abs() < 150.);
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn bonus_portal_beam_points_through_the_opening() -> Result<()> {
    let game = direct_mission(campaign::Mission {
        stage: 17,
        ..Default::default()
    })?;
    // At the starting camera the two visible cone panels run along +Z.
    let visible = game
        .frame()
        .commands
        .iter()
        .filter(|command| {
            let Command::Draw(draw) = command else {
                return false;
            };
            if draw.device.shader != 0x42 || draw.strides[0] != 16 || draw.streams[0].len() != 64 {
                return false;
            }
            draw.streams[0]
                .chunks_exact(16)
                .map(|v| f32::from_le_bytes(v[8..12].try_into().unwrap()))
                .eq([-8890., -8890., -8790., -8790.])
        })
        .count();
    assert_eq!(visible, 2);
    Ok(())
}

fn direct_mission(selection: campaign::Mission) -> Result<Game<Source>> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::enter_mission(&mut game, selection)?;
    Ok(game)
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn easy_continues_restore_the_checkpoint_and_leave_the_mission_playable() -> Result<()> {
    let mut game = direct_mission(campaign::Mission {
        hero: campaign::Hero::Rikimaru,
        stage: 0,
        layout: 0,
        difficulty: 0,
    })?;
    let mut restored = None;
    for _ in 0..2 {
        for tick in 0..114 {
            let left = if (65..104).contains(&tick) {
                [12000, 32000]
            } else {
                [0, 0]
            };
            game.tick([
                Some(Pad {
                    left,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
        }
        let before = game.state().players[0].position;
        game.defeat_player()?;
        assert_eq!(game.state().players[0].health, 0.);
        for tick in 0..420 {
            let buttons = if tick % 10 == 3 && game.state().phase == 6 {
                Pad::A
            } else {
                0
            };
            game.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            if game.state().mode == 3 && game.state().players[0].health > 0. {
                break;
            }
        }
        let s = game.state();
        let hero = s.players[0];
        assert_eq!((s.stage, s.mode, s.phase), (0, 3, 5));
        assert_eq!(hero.health, 100.);
        assert_ne!(before, hero.position);
        let pose = (hero.position, hero.heading);
        assert_eq!(*restored.get_or_insert(pose), pose);
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn closing_the_exit_prompt_still_allows_a_retry_on_each_defeat_screen() -> Result<()> {
    use campaign::Hero::*;
    for (hero, stage, layout, return_tick) in [
        (Rikimaru, 3, 2, 151),
        (Ayame, 2, 0, 149),
        (Tesshu, 3, 1, 148),
    ] {
        let mut game = direct_mission(campaign::Mission {
            hero,
            stage,
            layout,
            difficulty: 2,
        })?;
        let idle = [Some(Pad::default()), None, None, None];
        for _ in 0..10 {
            game.tick(idle)?;
        }
        game.defeat_player()?;
        for _ in 0..500 {
            if game.state().mode == 6 && game.state().phase == 33 {
                break;
            }
            game.tick(idle)?;
        }
        assert_eq!((game.state().mode, game.state().phase), (6, 33), "{hero:?}");
        let seed = game.state().rng;
        for age in 1..=160 {
            let buttons = if matches!(age, 64 | 112) {
                Pad::B
            } else if age == 160 {
                Pad::START
            } else {
                0
            };
            game.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
        }
        if hero == Tesshu {
            assert_eq!(
                game.state().rng,
                seed,
                "Tesshu does not create smoke particles"
            );
        }
        for tick in 1..=return_tick {
            assert_eq!(game.state().mode, 6, "{hero:?} at {tick}");
            game.tick(idle)?;
        }
        assert_eq!((game.state().mode, game.state().choice), (8, 2), "{hero:?}");
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn observing_death_preserves_the_retry_seed_through_item_selection() -> Result<()> {
    let mission = campaign::Mission {
        hero: campaign::Hero::Ayame,
        stage: 2,
        layout: 0,
        difficulty: 2,
    };
    let mut reference = direct_mission(mission)?;
    let mut live = direct_mission(mission)?;
    let idle = [Some(Pad::default()), None, None, None];
    for game in [&mut reference, &mut live] {
        for _ in 0..10 {
            game.tick(idle)?;
        }
        game.defeat_player()?;
        for _ in 0..400 {
            if game.death_waiting() {
                break;
            }
            game.tick(idle)?;
        }
        assert!(game.death_waiting());
    }
    assert_eq!(live.state(), reference.state());
    let before = live.state().total;
    for _ in 0..145 {
        live.observe_death()?;
        assert!(live.death_waiting());
    }
    assert_eq!(live.state().total, before + 145);
    assert_ne!(live.state().rng, reference.state().rng);
    live.finish_death();
    let mut scene = 0;
    for _ in 0..520 {
        let state = reference.state();
        if state.mode == 6 && state.phase == 34 {
            scene += 1;
        }
        let mut pads = idle;
        if scene == 160 {
            pads[0].as_mut().unwrap().buttons = Pad::START;
        }
        reference.tick(pads)?;
        live.tick(pads)?;
        let a = reference.state();
        let b = live.state();
        assert_eq!((a.mode, a.phase, a.choice), (b.mode, b.phase, b.choice));
        if a.mode == 6 || a.mode == 8 {
            assert_eq!(a.rng, b.rng);
        }
        if a.mode == 8 {
            return Ok(());
        }
    }
    Err("Retry failed to reach item selection".into())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn paired_animation_advances_while_the_action_timer_is_stationary() -> Result<()> {
    let mut game = direct_mission(campaign::Mission {
        hero: campaign::Hero::Ayame,
        stage: 1,
        layout: 0,
        difficulty: 1,
    })?;
    let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
    let [x, y, z] = guard.position;
    game.move_player(0, [x, y, z - 100.])?;
    assert_eq!(game.player_animation(1), None);
    assert_eq!(game.player_animation(2), None);
    assert_eq!(game.actor_animation(-1), None);
    for tick in 0..=74 {
        let pad = Pad {
            buttons: if tick % 20 == 10 { Pad::X } else { 0 },
            ..Default::default()
        };
        game.tick([Some(pad), None, None, None])?;
        if tick >= 72 {
            let player = game.player_animation(0).unwrap();
            let victim = game.actor_animation(guard.slot).unwrap();
            let body = game.actors().iter().find(|a| a.slot == guard.slot).unwrap();
            let ayame = &game.state().players[0];
            assert_eq!((ayame.animation, body.animation), (89, 90));
            assert_eq!((ayame.frame, body.frame), (0, 0));
            assert_eq!((player.frame, victim.frame), (tick - 10, tick - 9));
            assert!(!player.shared && victim.shared);
            let events = if tick == 74 { (1, 13) } else { (0, 8) };
            assert_eq!((player.event_index, victim.event_index), events);
        }
    }
    Ok(())
}

fn pause_button(game: &mut Game<Source>, buttons: u16) -> Result<()> {
    // Allow the animated prompt to finish opening or closing between presses.
    for tick in 0..20 {
        let pad = Pad {
            buttons: if tick == 0 { buttons } else { 0 },
            ..Default::default()
        };
        game.tick([Some(pad), None, None, None])?;
    }
    Ok(())
}

fn open_title_prompt(game: &mut Game<Source>) -> Result<()> {
    let time = game.state().mission_time;
    for button in [Pad::START, Pad::DOWN, Pad::A] {
        pause_button(game, button)?;
    }
    assert!(game.host.graphics.prompt.is_some());
    assert_eq!(game.state().mission_time, time);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn pause_title_cancel_resume_and_exit() -> Result<()> {
    let save = save::SaveData::default().encode();
    let mut game = Game::open(disc()?, Some(save.clone()), Box::new(fixtures::EndMovies))?;
    fixtures::story(&mut game, true, |_| Ok(()))?;
    let time = game.state().mission_time;
    open_title_prompt(&mut game)?;
    pause_button(&mut game, Pad::B)?;
    assert!(game.host.graphics.prompt.is_none());
    pause_button(&mut game, Pad::UP)?;
    assert_eq!(game.state().mission_time, time);
    pause_button(&mut game, Pad::A)?;
    assert!(game.state().playing());
    assert!(game.state().mission_time > time);

    open_title_prompt(&mut game)?;
    pause_button(&mut game, Pad::A)?;
    game.advance_to_title()?;
    assert!(game.host.graphics.prompt.is_none());
    assert!(!game.take_save_change());
    assert_eq!(game.save(), Some(save.as_slice()));
    fixtures::story(&mut game, true, |_| Ok(()))
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn pause_title_prologue_and_bonus() -> Result<()> {
    for stage in [26, 17] {
        let mut game = direct_mission(campaign::Mission {
            stage,
            ..Default::default()
        })?;
        open_title_prompt(&mut game)?;
        pause_button(&mut game, Pad::A)?;
        game.advance_to_title()?;
        assert!(!game.take_save_change());
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn mission_soundtrack_loops_across_pause_and_preserves_disc_position() -> Result<()> {
    use std::sync::Arc;
    let mission = campaign::Mission::default();
    let mut game = direct_mission(mission)?;
    let mut reference = direct_mission(mission)?;
    let clip = Arc::new(tenchu_assets::audio::stream::Clip {
        rate: 48000,
        frames: vec![[12000, -12000], [-12000, 12000], [12000, -12000]],
    });
    let pads = [Some(Pad::default()), None, None, None];
    for i in 0..13 {
        // The window reapplies local preferences after state or game swaps.
        game.set_mission_music(Some(&clip));
        if i == 7 {
            game.advance_paused_music()?;
            reference.advance_paused_music()?;
        } else {
            game.tick(pads)?;
            reference.tick(pads)?;
        }
        assert!(game.has_mission_music());
        assert_eq!(game.state(), reference.state());
        for (j, &[left, right]) in game.music_samples().iter().enumerate() {
            assert_eq!(left, -right);
            assert_eq!(left.signum(), if (i * 800 + j) % 3 == 1 { -1. } else { 1. });
        }
    }
    game.set_mission_music(None);
    game.tick(pads)?;
    reference.tick(pads)?;
    assert_eq!(game.music_samples(), reference.music_samples());
    assert_eq!(game.samples(), reference.samples());
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn paused_music_crosses_the_packet_queue_without_advancing_the_mission() -> Result<()> {
    let mission = campaign::Mission {
        hero: campaign::Hero::Ayame,
        stage: 1,
        layout: 0,
        difficulty: 1,
    };
    let pads = [Some(Pad::default()), None, None, None];
    let mut game = direct_mission(mission)?;
    let mut expected = Vec::new();
    for _ in 0..60 {
        game.tick(pads)?;
        expected.push(game.music_samples().to_vec());
    }
    assert!(expected.iter().flatten().flatten().any(|&s| s != 0.));
    drop(game);

    let mut paused = direct_mission(mission)?;
    let state = *paused.state();
    let mix = paused.samples().to_vec();
    let actors = paused.actors().to_vec();
    let motors = *paused.motors();
    for chunk in &expected[..59] {
        assert!(paused.has_mission_music());
        paused.advance_paused_music()?;
        assert_eq!(paused.music_samples(), chunk);
    }
    assert_eq!(*paused.state(), state);
    assert_eq!(paused.actors(), actors);
    assert_eq!(*paused.motors(), motors);
    assert_eq!(paused.samples(), mix);
    paused.tick(pads)?;
    assert_eq!(paused.music_samples(), expected[59]);

    let mut menu = pads;
    menu[0].as_mut().unwrap().buttons = Pad::START;
    paused.tick(menu)?;
    assert!(!paused.has_mission_music());
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn quick_mission() -> Result<()> {
    use campaign::{Hero, Mission};
    for (hero, stage, layout, difficulty) in [
        (Hero::Tesshu, 29, 2, 2),
        (Hero::Ayame, 30, 1, 0),
        (Hero::Rikimaru, 5, 0, 1),
    ] {
        let game = direct_mission(Mission {
            hero,
            stage,
            layout,
            difficulty,
        })?;
        assert!(!game.actors().is_empty());
        let event = game.event_state().ok_or("No active event manager")?;
        assert!(game.event_regions().iter().any(|r| r.index == event.index));
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn regions_on_other_floors() -> Result<()> {
    use campaign::{Hero, Mission};
    let game = direct_mission(Mission {
        hero: Hero::Rikimaru,
        stage: 6,
        ..Default::default()
    })?;
    let regions = game.event_regions();
    let at_door = |height| {
        regions
            .iter()
            .any(|r| r.index == 0 && r.bounds.contains([2200., height, -1000.]))
    };
    assert!(at_door(-4598.));
    assert!(!at_door(-4597.99));
    let game = direct_mission(Mission {
        hero: Hero::Tesshu,
        stage: 3,
        ..Default::default()
    })?;
    assert!(
        game.event_regions()
            .iter()
            .any(|r| r.index == 0 && r.bounds.contains([15700., -500., -5075.]))
    );
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn ambient_recordings_follow_stage_mapping_without_advancing_play() -> Result<()> {
    use campaign::{Hero, Mission};
    for (stage, count) in [(0, 12), (1, 1), (3, 6), (4, 6), (6, 1), (17, 1)] {
        let game = direct_mission(Mission {
            hero: Hero::Rikimaru,
            stage,
            layout: 0,
            difficulty: 1,
        })?;
        let time = game.state().total;
        let rng = game.host.rng.0;
        let markers = game.sound_triggers().collect::<Vec<_>>();
        assert_eq!(markers.len(), count);
        for marker in &markers {
            for id in std::iter::once(marker.sound).chain(marker.alternate) {
                let clip = game.sound_clip(id)?;
                assert!(
                    clip.frames.iter().any(|&f| f != [0; 2]),
                    "stage {stage}, sound {id}"
                );
            }
        }
        assert!(game.sound_clip(3000).is_err());
        assert_eq!(game.host.rng.0, rng);
        assert_eq!(game.state().total, time);
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn custom_sounds_resume_at_the_current_disc_sample() -> Result<()> {
    use tenchu_audio::library::{Original, Rule, Selection, Shared, valid_id};
    let mission = campaign::Mission {
        hero: campaign::Hero::Ayame,
        stage: 1,
        layout: 0,
        difficulty: 1,
    };
    let library = Shared::default();
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.set_sound_library(library.clone());
    fixtures::enter_mission(&mut game, mission)?;
    let mut original = direct_mission(mission)?;
    let shortcuts = game.audio_shortcuts();
    assert_eq!(shortcuts.len(), 69);
    assert!(shortcuts.iter().all(|sound| valid_id(&sound.id)));
    let cue = library
        .lock()
        .unwrap()
        .recent
        .iter()
        .find(|r| matches!(r.original, Original::RfdMusic(_)))
        .unwrap()
        .id
        .clone();
    let effect = shortcuts[0].id.clone();
    let pads = [Some(Pad::default()), None, None, None];
    let mute = Rule {
        clips: vec![],
        selection: Selection::First,
        gain: 1.,
        muted: true,
    };
    let mut effect_changed = false;
    for tick in 0..95 {
        match tick {
            10 => {
                library
                    .lock()
                    .unwrap()
                    .install(true, [(effect.clone(), mute.clone())].into());
                for g in [&mut game, &mut original] {
                    g.host.audio.stereo(27, Some(46), true, [16383, 8192]);
                }
                assert_eq!(library.lock().unwrap().recent.front().unwrap().id, effect);
            }
            23 => library
                .lock()
                .unwrap()
                .install(true, [(cue.clone(), mute.clone())].into()),
            40 => {
                let clip = tenchu_assets::audio::stream::Clip {
                    rate: 32000,
                    frames: vec![[16000, -16000]; 11],
                };
                let song = Rule {
                    clips: vec![std::sync::Arc::new(clip)],
                    muted: false,
                    ..mute.clone()
                };
                library
                    .lock()
                    .unwrap()
                    .install(true, [(cue.clone(), song)].into());
            }
            68 => library.lock().unwrap().install(false, Default::default()),
            _ => {}
        }
        if (30..60).contains(&tick) {
            original.advance_paused_music()?;
            game.advance_paused_music()?;
        } else {
            original.tick(pads)?;
            game.tick(pads)?;
        }
        assert_eq!(game.state(), original.state());
        match tick {
            10..23 => {
                assert_eq!(game.music_samples(), original.music_samples());
                effect_changed |= game.samples() != original.samples();
            }
            23..40 => assert!(game.music_samples().iter().all(|&s| s == [0.; 2])),
            40..68 => assert!(
                game.music_samples()
                    .iter()
                    .all(|s| s[0] > 0. && s[0] == -s[1])
            ),
            _ => {
                assert_eq!(game.music_samples(), original.music_samples());
                assert_eq!(game.samples(), original.samples());
            }
        }
    }
    assert!(effect_changed);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn repeat_detection_damage() -> Result<()> {
    fn encounter(increment: u16) -> Result<State> {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let guard = |g: &Game<Source>| *g.actors().iter().find(|a| a.id == 23).unwrap();
        let slot = guard(&game).slot;
        let back = game.state().players[0].position;
        let mut tweaks = Tweaks {
            damage_escalation: tenchu_core::ai::escalation::Settings {
                increment,
                maximum: 40,
            },
            ..Default::default()
        };
        let approach = |g: &mut Game<Source>| {
            let [x, y, z] = guard(g).position;
            g.move_player(0, [x - 220., y, z])
        };
        let pads = [Some(Pad::default()), None, None, None];
        game.set_tweaks(tweaks);
        approach(&mut game)?;
        for _ in 0..155 {
            game.tick(pads)?;
        }
        assert_eq!(guard(&game).alert, 8);
        assert_eq!(game.detections(slot), (increment != 0).then_some((1, 0)));

        // Break pursuit with the existing practice option, leaving the
        // same guard in the roster for the next detection.
        tweaks.stealth = true;
        game.set_tweaks(tweaks);
        game.move_player(0, back)?;
        for _ in 0..90 {
            game.tick(pads)?;
        }
        assert_eq!(guard(&game).alert, 0);
        tweaks.stealth = false;
        game.set_tweaks(tweaks);
        approach(&mut game)?;
        for _ in 0..1100 {
            game.tick(pads)?;
            if game.state().players[0].health < 100. {
                break;
            }
        }
        assert_eq!(game.detections(slot), (increment != 0).then_some((2, 40)));
        tweaks.damage_escalation.increment = 0;
        game.set_tweaks(tweaks);
        assert_eq!(game.detections(slot), None);
        tweaks.damage_escalation.increment = 50;
        game.set_tweaks(tweaks);
        assert_eq!(game.detections(slot), Some((0, 0)));
        Ok(*game.state())
    }
    let base = encounter(0)?;
    let raised = encounter(50)?;
    let (a, b) = (base.players[0], raised.players[0]);
    assert!(a.health < 100.);
    assert!(((100. - a.health) * 1.4 - (100. - b.health)).abs() < 0.00002);
    assert_eq!(base.rng, raised.rng);
    assert_eq!(base.mission_time, raised.mission_time);
    assert_eq!((a.action, a.position), (b.action, b.position));
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn forward_melee_assist() -> Result<()> {
    fn combat(attack_assist: bool) -> Result<Vec<(Player, i32, Actor)>> {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let guard = |game: &Game<Source>| *game.actors().iter().find(|a| a.id == 23).unwrap();
        let [x, y, z] = guard(&game).position;
        let angle = game.state().players[0].heading + 0.55;
        game.set_tweaks(Tweaks {
            attack_assist,
            ..Default::default()
        });
        game.move_player(0, [x + angle.sin() * 260., y, z + angle.cos() * 260.])?;
        let mut swings = Vec::new();
        for tick in 0..=120 {
            let pad = Pad {
                buttons: if matches!(tick, 85 | 96) { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), None, None, None])?;
            if tick >= 85 {
                swings.push((
                    game.state().players[0],
                    game.player_animation(0).unwrap().frame,
                    guard(&game),
                ));
            }
        }
        Ok(swings)
    }
    let original = combat(false)?;
    let assisted = combat(true)?;
    for ((a, t, ga), (b, u, gb)) in original.iter().zip(&assisted) {
        assert_eq!(
            (a.action, a.animation, t, ga.action, ga.health),
            (b.action, b.animation, u, gb.action, gb.health)
        );
    }
    let error = |(p, _, g): &(Player, i32, Actor)| {
        let x = p.position[0] - g.position[0];
        let z = p.position[2] - g.position[2];
        (x.atan2(z) - p.heading).abs()
    };
    assert!(error(&original[3]) > 0.15);
    assert!(error(&assisted[3]) < 0.01);
    // Once the second swing is active, even a moving guard cannot
    // turn the player through the block or during hit stop.
    let (swing, _, _) = assisted[24];
    assert_eq!(swing.animation, 118);
    assert_eq!(assisted[28].2.action, 29);
    assert!(
        assisted[24..]
            .iter()
            .all(|(p, _, _)| p.heading == swing.heading)
    );
    Ok(())
}

#[test]
#[ignore = "requires a Return from Darkness disc"]
fn multi_target_melee() -> Result<()> {
    fn attack(multi_target_attacks: bool) -> Result<[Actor; 2]> {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let guard = |g: &Game<Source>, slot| *g.actors().iter().find(|a| a.slot == slot).unwrap();
        let [x, y, z] = guard(&game, 3).position;
        let angle = game.state().players[0].heading;
        game.set_tweaks(Tweaks {
            multi_target_attacks,
            ..Default::default()
        });
        game.move_player(0, [x + angle.sin() * 230., y, z + angle.cos() * 230.])?;
        for tick in 0..=100 {
            if tick == 96 {
                game.move_actor(3, [6120., y, -19700.])?;
                game.move_actor(6, [4040., y, -19817.])?;
                game.move_actor(5, [4010., y, -19902.])?;
            }
            let pad = Pad {
                buttons: if matches!(tick, 85 | 96) { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), None, None, None])?;
            if tick == 99 {
                for slot in [5, 6] {
                    assert_eq!(guard(&game, slot).health, 35.);
                }
            }
        }
        assert_eq!(game.state().players[0].animation, 116);
        assert_eq!(game.player_animation(0).unwrap().frame, 15);
        Ok([guard(&game, 5), guard(&game, 6)])
    }
    let [first, second] = attack(false)?;
    assert_eq!(first.action, 71);
    assert!(first.health < 35.);
    assert_eq!(second.health, 35.);
    for victim in attack(true)? {
        assert_eq!(victim.action, 71);
        assert!((30.0..32.0).contains(&victim.health));
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn combat_follow_up_replaces_or_retains_the_backstep_by_guard_type() -> Result<()> {
    use crate::host::{Memory, op};
    use bytemuck::bytes_of;
    let mut host = Host::new(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mut ram = Memory(&mut [0u8; 4608]);
    let actor = 128;
    let target = 2304u32;
    let context = 16;
    ram.write(actor + 1268, bytes_of(&target))?;
    ram.write(actor + 1264, bytes_of(&200f32))?;
    ram.write(target + 40, bytes_of(&-200f32))?;
    for (id, buttons, queued, variant) in [(25, Pad::X, 0u32, 150i16), (42, Pad::DOWN, 2, 0)] {
        ram.write(actor + 1228, bytes_of(&0x80000000u32))?;
        ram.write(actor + 1276, bytes_of(&41u16))?;
        ram.write(actor + 1280, bytes_of(&40i32))?;
        ram.write(actor + 766, bytes_of(&0i16))?;
        let pressed = host.enemy(&mut ram, op::GuardFight, [actor, id, context, 1])?;
        assert_eq!(pressed, u32::from(buttons));
        assert_eq!(ram.read::<u16>(actor + 1276)?, 35);
        assert_eq!(ram.read::<i32>(actor + 1280)?, 90);
        assert_eq!(ram.read::<u32>(actor + 1196)?, queued);
        assert_eq!(ram.read::<i16>(actor + 766)?, variant);
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn watchman_finishes_the_throw_after_disabling_profiles() -> Result<()> {
    use tenchu_core::ai::profiles::{Combat, Idle, Settings};
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::story(&mut game, true, |_| Ok(()))?;
    let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
    let [x, y, z] = guard.position;
    let mut tweaks = Tweaks {
        god_mode: true,
        keep_active: true,
        behavior: Settings {
            enabled: true,
            combat: Combat::Watchman,
            idle: Idle::Lookout,
            watchman_shuriken: true,
            ..Default::default()
        },
        ..Default::default()
    };
    game.set_tweaks(tweaks);
    game.move_player(0, [x - 620., y, z])?;
    let mut released = false;
    for _ in 0..420 {
        game.tick([Some(Pad::default()), None, None, None])?;
        let actor = game.actors().iter().find(|a| a.slot == guard.slot).unwrap();
        if actor.action == 90 {
            released |= actor.animation == 104;
            if tweaks.behavior.enabled {
                assert_eq!(game.host.tools.guards.shuriken(guard.slot as u16), Some(2));
                tweaks.behavior.enabled = false;
                game.set_tweaks(tweaks);
            }
        } else if released {
            tweaks.behavior.enabled = true;
            game.set_tweaks(tweaks);
            assert_eq!(game.host.tools.guards.shuriken(guard.slot as u16), Some(2));
            return Ok(());
        }
    }
    panic!("Watchman did not complete his throw");
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn patrols_call_from_cover_after_retreat_or_a_witnessed_defeat() -> Result<()> {
    use tenchu_core::{
        ai::profiles::{Combat, Idle, Overrides, Settings},
        roster::ReinforcementCall,
    };
    for witness in [false, true] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let slots = game.state.actors;
        let start = game.state.players[0].position;
        let mut tweaks = Tweaks {
            behavior: Settings {
                enabled: true,
                combat: Combat::Original,
                idle: Idle::Lookout,
                ..Default::default()
            },
            god_mode: true,
            keep_active: true,
            reinforcement_limit: slots as u16 + 2,
            reinforcement_call: ReinforcementCall {
                count: 4,
                random: false,
                witnessed_kills: witness,
            },
            ..Default::default()
        };
        game.set_tweaks(tweaks);
        let mut guards = game
            .actors()
            .iter()
            .filter(|a| a.id == 23 && game.guard_behavior(a.slot).is_some());
        let guard = *guards.next().unwrap();
        let victim = guards.next().unwrap().slot;
        let [x, y, z] = guard.position;
        if !witness {
            game.set_guard_behavior(
                guard.slot,
                Overrides {
                    combat: Some(Combat::Coward),
                    idle: Some(Idle::Lookout),
                },
            )?;
        }
        game.move_player(0, [x - 650., y, z])?;
        if witness {
            game.move_actor(victim, [x - 300., y, z])?;
        }
        for frame in 0..330 {
            if witness && frame == 248 {
                assert_eq!(
                    game.actors()
                        .iter()
                        .find(|a| a.slot == victim)
                        .unwrap()
                        .alert,
                    8
                );
                game.kill_actor(victim)?;
            }
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        assert_eq!(game.state.actors, slots);
        let caller = *game.actors().iter().find(|a| a.slot == guard.slot).unwrap();
        assert!(caller.position[0] > x);
        game.move_player(0, start)?;
        // An otherwise concealed position remains visible to the second player.
        let second = game.state.players[1];
        game.state.players[1] = game.state.players[0];
        game.state.players[1].position = guard.position;
        game.update_calls()?;
        assert_eq!(game.state.actors, slots);
        game.state.players[1] = second;
        game.tick([Some(Pad::default()), None, None, None])?;
        assert_eq!(game.state.actors, slots + 2);
        tweaks.reinforcement_limit = 0;
        game.set_tweaks(tweaks);
        for _ in 0..35 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        assert_eq!(game.state.actors, slots + 2);
        for slot in slots..slots + 2 {
            let recruit = game.actors().iter().find(|a| a.slot == slot).unwrap();
            assert_eq!((recruit.id, recruit.alert), (guard.id, 2));
            assert!(game.guard_behavior(slot).is_none());
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn bosses_wait_for_the_blend_on_different_ticks() -> Result<()> {
    use crate::host::{Memory, op};
    use bytemuck::bytes_of;
    let mut host = Host::new(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mut ram = Memory(&mut [0u8; 4608]);
    let actor = 128;
    let target = 2304u32;
    let context = 16;
    ram.write(actor + 1268, bytes_of(&target))?;
    ram.write(actor + 1264, bytes_of(&200f32))?;
    ram.write(target + 40, bytes_of(&-200f32))?;
    ram.write(actor + 1228, bytes_of(&0x80000000u32))?;
    for (id, queue) in [(4, 4u32), (6, 2), (19, 4)] {
        ram.write(actor + 1276, bytes_of(&41u16))?;
        ram.write(actor + 1196, bytes_of(&0x20000u32))?;
        let mut update = |flags: u32| -> Result<(u16, u32)> {
            ram.write(actor + 796, bytes_of(&flags))?;
            host.enemy(&mut ram, op::BossFight, [actor, id, context, 1])?;
            Ok((ram.read(actor + 1276)?, ram.read(actor + 1196)?))
        };
        assert_eq!(update(32)?, (41, 0x20000));
        if id == 19 {
            assert_eq!(update(0)?, (42, 0x20000));
            assert_eq!(update(4)?, (42, 0x20000));
        }
        assert_eq!(update(0)?, (10, queue));
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn player_bleeding_follows_guard_damage_and_treats_from_the_item_selector() -> Result<()> {
    use tenchu_core::game::bleeding::Settings;
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::story(&mut game, true, |_| Ok(()))?;
    let [x, y, z] = game.actors().iter().find(|a| a.id == 23).unwrap().position;
    let buttons = |t| match t {
        681 => Pad::RIGHT,
        693..=726 => Pad::Y,
        _ => 0,
    };
    game.move_player(0, [x - 220., y, z])?;
    let mut tweaks = Tweaks {
        bleeding: Settings {
            enabled: true,
            chance: 100,
            damage: 3,
            ..Default::default()
        },
        ..Default::default()
    };
    game.set_tweaks(tweaks);
    let bag = game.state.players[0];
    let mut hp = 0.;
    for t in 0..765 {
        if t == 690 {
            game.set_bandages(1)?;
        }
        if t == 500 {
            game.use_bandage()?;
        }
        game.tick([
            Some(Pad {
                buttons: buttons(t),
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        let player = game.state.players[0];
        let status = game.bleeding(0).unwrap();
        assert_eq!(status.active, (487..694).contains(&t), "tick {t}");
        assert_eq!(
            status.bandages,
            match t {
                0..690 => 3,
                690..694 => 1,
                _ => 0,
            }
        );
        assert_eq!(game.bandage_selected(0), (681..694).contains(&t));
        if t >= 694 {
            assert_eq!(player.action, 0, "Use item leaked through on tick {t}");
        }
        if t == 487 {
            hp = player.health;
            assert_eq!(hp, 89.47212);
            tweaks.stealth = true;
            game.set_tweaks(tweaks);
        } else if t > 487 {
            let seconds = ((t - 487) / 60).min(3);
            assert_eq!(player.health, hp - 3. * seconds as f32, "tick {t}");
        }
    }
    assert_eq!(game.state.players[0].selected, bag.selected);
    assert_eq!(game.state.players[0].items, bag.items);
    assert!(game.use_bandage().is_err());
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn back_attack_shortcut() -> Result<()> {
    use campaign::{Hero, Mission};
    for (hero, stage, reverse) in [
        (Hero::Rikimaru, 1, 117),
        (Hero::Ayame, 1, 125),
        (Hero::Tesshu, 3, 122),
    ] {
        let opening = |trigger, back_special| -> Result<Vec<_>> {
            let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero,
                    stage,
                    layout: 0,
                    difficulty: 1,
                },
            )?;
            game.set_tweaks(Tweaks {
                back_special,
                ..Default::default()
            });
            let mut frames = Vec::new();
            for tick in 0..14 {
                let pad = Pad {
                    buttons: if trigger { Pad::RIGHT_TRIGGER } else { 0 }
                        | if tick == 0 { Pad::X } else { 0 },
                    left: [0, -32767],
                    ..Default::default()
                };
                game.tick([Some(pad), None, None, None])?;
                let p = game.state().players[0];
                frames.push((p.action, p.animation, p.phase, p.heading, p.position));
            }
            Ok(frames)
        };
        let native = opening(true, false)?;
        assert_eq!(native[2].1, reverse);
        assert_eq!(opening(false, true)?, native, "{hero:?}");
        assert_eq!(opening(false, false)?[2].1, 116);
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn title_stage_17_unlock_and_preview_timing() -> Result<()> {
    let mut save = save::SaveData::default();
    save.progress.missions[0][12].rank[0] = 1;
    let mut game = Game::open(disc()?, Some(save.encode()), Box::new(fixtures::EndMovies))?;
    game.advance_to_title()?;
    let mut scroll = 0;
    let mut voices = None;
    for _ in 0..600 {
        let state = *game.state();
        if state.phase == 100 {
            assert_eq!((state.stage, state.choice), (17, 2));
            voices = Some(state.total);
        }
        if state.mode == 10 {
            assert_eq!(voices, Some(state.total - 7));
            assert_eq!(state.phase, 0);
            return Ok(());
        }
        let buttons = match state.title_phase {
            1 => Pad::START,
            3 if state.total.is_multiple_of(12) => Pad::A,
            5 if state.title_cursor == 2 => {
                scroll += 1;
                0
            }
            4 if state.title_cursor == 4 => Pad::A,
            4 => {
                if state.title_cursor == 2 {
                    assert_eq!(scroll, 12);
                }
                Pad::DOWN
            }
            _ => 0,
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Pad::default()
            }),
            None,
            None,
            None,
        ])?;
    }
    Err("Did not reach the unlocked stage 17 preview".into())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn story_subtitle_archives() -> Result<()> {
    let mut files = files_from_disc()?;
    for (lang, expected) in [39, 39, 35, 35, 35].into_iter().enumerate() {
        let mut present = 0;
        for row in 0..17 {
            for layout in 0..3 {
                present += usize::from(files.caption_group(lang + 1, row, layout, 0)?.is_some());
            }
        }
        assert_eq!(present, expected);
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn story_subtitle_changes_during_speech_preserve_audio_and_timing() -> Result<()> {
    use tenchu_assets::darkness::events::Subtitles;
    fn font(frame: &Frame) -> Vec<&[u8]> {
        frame
            .commands
            .iter()
            .filter_map(|c| match c {
                Command::Draw(d) if d.queue_slot == Some(12) => Some(d.streams[0].as_slice()),
                _ => None,
            })
            .collect()
    }
    let start = || -> Result<_> {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.advance_to_title()?;
        game.start_mission(campaign::Mission {
            stage: 0,
            ..Default::default()
        })?;
        Ok(game)
    };
    let mut reference = start()?;
    let mut game = start()?;
    let input = [Some(Pad::default()), None, None, None];
    // Rikimaru's prologue, inside the first spoken line.
    for _ in 0..1740 {
        game.tick(input)?;
        reference.tick(input)?;
    }
    for subtitles in Subtitles::ALL.into_iter().chain([Subtitles::Original]) {
        game.set_tweaks(Tweaks {
            subtitles,
            ..Default::default()
        });
        game.tick(input)?;
        reference.tick(input)?;
        assert_eq!(
            bytemuck::bytes_of(game.state()),
            bytemuck::bytes_of(reference.state())
        );
        assert_eq!(game.samples(), reference.samples());
        let original = font(reference.frame());
        let shown = font(game.frame());
        assert!(!original.is_empty());
        match subtitles {
            Subtitles::English | Subtitles::Original => assert!(shown == original),
            Subtitles::Off => assert!(shown.is_empty()),
            _ => assert!(!shown.is_empty() && shown != original, "{subtitles:?}"),
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn camera_orbit_hands_control_to_grapple_and_manual_look() -> Result<()> {
    use std::f32::consts::PI;
    let pad = |buttons| {
        [
            Some(Pad {
                buttons,
                ..Default::default()
            }),
            None,
            None,
            None,
        ]
    };
    for align_aim in [false, true] {
        let mut game = direct_mission(campaign::Mission {
            layout: 2,
            ..Default::default()
        })?;
        let original = game.state().players[0].heading;
        let mut view = OrbitView {
            yaw: 1.75,
            pitch: -0.22,
            distance: 480.,
            align_aim,
        };
        game.set_orbit(Some(view));
        for _ in 0..5 {
            game.tick(pad(0))?;
        }
        assert!(game.orbit_visible());
        assert_eq!(game.state().players[0].heading, original);
        game.tick(pad(Pad::Y))?;
        assert_eq!(game.state().players[0].action, 90);
        assert!(!game.orbit_visible());
        let expected = if align_aim { view.yaw - PI } else { original };
        assert!((game.state().players[0].heading - expected).abs() < 1e-5);
        view.yaw = 0.47;
        game.set_orbit(Some(view));
        for _ in 0..21 {
            game.tick(pad(Pad::Y))?;
        }
        assert!((game.state().players[0].heading - expected).abs() < 1e-5);
        for _ in 0..23 {
            game.tick(pad(0))?;
        }
        assert!(game.orbit_visible());
        for _ in 0..8 {
            game.tick(pad(Pad::WHITE))?;
            assert!(game.orbit_visible());
        }
        game.tick(pad(Pad::WHITE))?;
        assert!(!game.orbit_visible());
        let expected = if align_aim { view.yaw - PI } else { original };
        assert!((game.state().players[0].heading - expected).abs() < 1e-5);
        game.tick(pad(0))?;
        assert!(game.orbit_visible());
        game.set_orbit(None);
        game.tick(pad(0))?;
        assert!(!game.orbit_visible());
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn alternate_player_bodies_preserve_combat_rng_and_the_original_passes() -> Result<()> {
    let mission = campaign::Mission {
        hero: campaign::Hero::Ayame,
        stage: 1,
        layout: 0,
        difficulty: 1,
    };
    let mut original = direct_mission(mission)?;
    let mut dressed = direct_mission(mission)?;
    let mut frames = 0;
    let mut visible = [false; WEAPON_CHOICES];
    assert!(dressed.set_player_weapon(0, WEAPON_CHOICES).is_err());
    for tick in 0..240 {
        let choice = if tick < 205 {
            (tick / 6) % WEAPON_CHOICES
        } else {
            0
        };
        dressed.set_player_weapon(0, choice)?;

        match tick {
            0 => dressed.set_player_body(0, "pl00")?,
            50 => dressed.set_player_body(0, "bs02")?,
            100 => dressed.set_player_body(0, "pl11")?,
            155 => dressed.set_player_body(0, "em03")?,
            205 => dressed.set_player_body(0, "")?,
            _ => {}
        }
        let pad = Pad {
            left: if tick < 60 { [0, 30000] } else { [0; 2] },
            buttons: if tick % 25 == 10 { Pad::X } else { 0 },
            ..Default::default()
        };
        for game in [&mut original, &mut dressed] {
            game.tick([Some(pad), None, None, None])?;
        }
        assert_eq!(dressed.state(), original.state(), "tick {tick}");
        assert_eq!(dressed.samples(), original.samples());
        let mut hands = 0;
        for weapon in dressed.weapons().iter().filter(|w| w.player == Some(0)) {
            let submitted = dressed
                .frame()
                .commands
                .iter()
                .any(|v| matches!(v,Command::Draw(d) if weapon.submitted(d)));
            if submitted {
                hands += 1;
            }
        }
        if choice == 1 {
            assert_eq!(hands, 0);
        }
        visible[choice] |= hands == if choice == 1 { 0 } else { 2 };
        let cmds = &dressed.frame().commands;
        let outfit = cmds
            .iter()
            .any(|d| matches!(d,Command::Draw(v) if v.layer==EffectLayer::Outfit));
        assert_eq!(outfit, tick < 205);
        let mut saved = cmds
            .iter()
            .filter(|d| !matches!(d,Command::Draw(v)if v.layer==EffectLayer::Outfit));
        for reference in &original.frame().commands {
            let draw = saved.next().unwrap();
            if let Command::Draw(a) = reference {
                let Command::Draw(b) = draw else {
                    panic!("missing draw at tick {tick}")
                };
                assert!(
                    a.indices == b.indices && a.streams == b.streams,
                    "geometry changed at tick {tick}"
                );
                if b.layer == EffectLayer::OriginalBody {
                    frames += 1;
                }
            }
        }
        assert!(saved.next().is_none());
    }
    assert!(visible.iter().all(|v| *v), "Ayame's two hands: {visible:?}");
    assert!(frames > 205);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn voice_overrides_only_replace_the_selected_local_players_audio() -> Result<()> {
    let mission = campaign::Mission {
        hero: campaign::Hero::Ayame,
        stage: 1,
        layout: 0,
        difficulty: 1,
    };
    let mut game = direct_mission(mission)?;
    let mut reference = direct_mission(mission)?;
    game.set_player_voice(1, 1)?;
    let mut changes = [0; 3];
    for (i, count) in changes.iter_mut().enumerate() {
        if i == 1 {
            game.set_player_voice(0, 1)?;
        }
        if i == 2 {
            game.set_player_voice(0, 0)?;
        }
        for g in [&mut game, &mut reference] {
            g.host.audio.stereo(1001, Some(1), false, [0x3fff; 2]);
        }
        for _ in 0..90 {
            for g in [&mut game, &mut reference] {
                g.tick([Some(Pad::default()), None, None, None])?;
            }
            assert_eq!(game.state(), reference.state());
            if game.samples() != reference.samples() {
                *count += 1;
            }
        }
    }
    assert_eq!(changes[0], 0);
    assert!(changes[1] > 0, "{changes:?}");
    assert_eq!(changes[2], 0, "{changes:?}");
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn borrowed_moves_keep_both_start_points_and_apply_the_fighter_equipment() -> Result<()> {
    use campaign::Hero;
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.set_tweaks(Tweaks {
        movesets: [Some(Hero::Tesshu as u32), Some(Hero::Rikimaru as u32)],
        ..Default::default()
    });
    fixtures::split_screen(&mut game, true)?;
    assert_eq!(game.state().players.map(|p| p.model), [9, 2]);
    assert!(game.allows_extra(0, 26));
    assert!(!game.allows_extra(1, 26));
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn stowing_uses_tesshus_charge_only_for_the_unarmed_player() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mut settings = Tweaks::default();
    settings.sheathing.enabled = true;
    settings.sheathing.unarmed = true;
    game.set_tweaks(settings);
    fixtures::split_screen(&mut game, false)?;
    let models = game.state().players.map(|p| p.model);
    let mut shared = false;
    let mut armed = false;
    let mut charge = false;
    let mut released = false;
    let mut restored = false;
    for i in 0..508 {
        let buttons = match i {
            10..=56 | 430..=501 if i % 4 == 2 => Pad::X,
            57..=196 => Pad::X,
            _ => 0,
        };
        let second = if i == 5 || i == 410 {
            Pad::RIGHT_THUMB
        } else {
            buttons
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Default::default()
            }),
            Some(Pad {
                buttons: second,
                ..Default::default()
            }),
            None,
            None,
        ])?;
        let [a, b] = game.state().players;
        assert_eq!([a.model, b.model], models);
        assert!(!game.weapon_stowed(0));
        if i < 300 {
            armed |= a.action == 60 && a.animation == 118;
            shared |= b.action == 60
                && b.animation == 117
                && game.player_animation(1).is_some_and(|clock| clock.shared);
            charge |= b.action == 57 && b.animation == 119 && game.weapon_stowed(1);
            released |= b.action == 57 && b.animation == 121 && game.weapon_stowed(1);
        } else if i > 410 {
            restored |= b.action == 60 && b.animation == 118 && !game.weapon_stowed(1);
        }
    }
    assert!(
        armed && shared && charge && released && restored,
        "armed {armed}, borrowed {shared}, charge {charge}, release {released}, draw {restored}"
    );
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn stowing_weapons_in_split_screen_respects_both_hands_and_guard_mapping() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::split_screen(&mut game, true)?;
    let mut settings = Tweaks {
        circle_action: tenchu_core::input::CircleAction::Crouch,
        guard_controls: true,
        ..Default::default()
    };
    settings.sheathing.enabled = true;
    settings.sheathing.double_guard = true;
    game.set_tweaks(settings);
    let hands = |g: &Game<Source>, player| {
        g.weapons()
            .iter()
            .filter(|w| {
                w.player == Some(player)
                    && g.frame()
                        .commands
                        .iter()
                        .any(|v| matches!(v,Command::Draw(d) if w.submitted(d)))
            })
            .count()
    };
    for t in 0..86 {
        let buttons = match t {
            9..=19 | 54 => Pad::RIGHT_THUMB,
            36 | 42 => Pad::BLACK,
            79 => Pad::X,
            _ => 0,
        };
        game.tick([
            Some(Pad::default()),
            Some(Pad {
                buttons,
                ..Default::default()
            }),
            None,
            None,
        ])?;
        assert!(!game.weapon_stowed(0));
        let hidden = matches!(t,9..=41|54..=78);
        assert_eq!(game.weapon_stowed(1), hidden, "frame {t}");
        if matches!(t, 4 | 22 | 50 | 62) {
            assert_eq!(hands(&game, 0), 1);
            assert_eq!(hands(&game, 1), if hidden { 0 } else { 2 });
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn stowing_leaves_the_first_thumb_click_to_the_pinwheel() -> Result<()> {
    let mut game = direct_mission(campaign::Mission {
        hero: campaign::Hero::Rikimaru,
        stage: 0,
        layout: 0,
        difficulty: 1,
    })?;
    let mut settings = Tweaks::default();
    settings.sheathing.enabled = true;
    game.set_tweaks(settings);
    let mut bag = [Some(0); EQUIPMENT.len()];
    bag[EQUIPMENT.iter().position(|&(id, _)| id == 30).unwrap()] = Some(2);
    game.set_inventory(0, &bag)?;
    for t in 0..200 {
        let buttons = match t {
            0 => Pad::RIGHT,
            36..=60 => Pad::Y,
            146 | 196 => Pad::RIGHT_THUMB,
            _ => 0,
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        if t == 146 {
            assert_eq!(game.state().players[0].items[30], 1);
        }
        assert_eq!(game.weapon_stowed(0), t >= 196);
    }
    game.set_tweaks(Tweaks::default());
    assert!(!game.weapon_stowed(0));
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn a_fallen_guards_forearm_keeps_the_wrist_on_its_side_of_the_cut() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::story(&mut game, true, |_| Ok(()))?;
    let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
    let [x, y, z] = guard.position;
    game.move_player(0, [x - 220., y, z])?;
    let mut tweaks = Tweaks::default();
    tweaks.dismemberment.enabled = true;
    tweaks.dismemberment.arms = 100;
    tweaks.dismemberment.right_arm = 100;
    game.set_tweaks(tweaks);
    let pads = [Some(Pad::default()), None, None, None];
    for _ in 0..135 {
        game.tick(pads)?;
    }
    game.kill_actor(guard.slot)?;
    let mut distance = 0f32;
    let mut seen = false;
    for _ in 0..95 {
        game.tick(pads)?;
        if let Some(cut) = game.separations().first() {
            let [wound, arm] = cut.positions();
            distance = distance.max(wound.distance(arm));
        }
        for cmd in &game.frame().commands {
            if let Command::Draw(draw) = cmd
                && draw.skin.is_some_and(|(skin, _)| skin.arm == 14)
            {
                seen = true;
            }
        }
    }
    assert!(distance > 100. && seen);
    assert_eq!(game.state().players[0].health, 100.);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn guards_can_only_execute_from_behind_and_use_the_selected_pair() -> Result<()> {
    for behind in [false, true] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        let mut tweaks = Tweaks {
            execution_animations: Some(campaign::Hero::Tesshu),
            ..Default::default()
        };
        tweaks.executions.chance = 100;
        tweaks.executions.decapitation = 100;
        game.set_tweaks(tweaks);
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
        let [x, y, z] = guard.position;
        game.move_player(0, [x - 220., y, z])?;
        let mut paired = false;
        let mut cut = false;
        for tick in 0..if behind { 810 } else { 488 } {
            if behind && tick == 410 {
                let actor = game
                    .weapons()
                    .iter()
                    .find(|w| w.player == Some(0))
                    .unwrap()
                    .actor as u32;
                let mut ram = game.runtime.memory();
                for offset in [52, 292] {
                    ram.write(
                        actor + offset,
                        bytemuck::bytes_of(&std::f32::consts::FRAC_PI_2),
                    )?;
                }
            }
            game.tick([Some(Pad::default()), None, None, None])?;
            let hero = game.state().players[0];
            paired |= hero.action == 39
                && hero.animation == 88
                && game
                    .actors()
                    .iter()
                    .any(|a| a.slot == guard.slot && a.action == 38 && a.animation == 87);
            if !cut && !game.separations().is_empty() {
                assert_eq!(tick, 736);
                cut = true;
            }
        }
        let hero = game.state().players[0];
        assert_eq!((paired, cut), (behind, behind));
        if behind {
            assert_eq!((hero.action, hero.health), (24, 0.));
            assert_eq!(
                game.actors()
                    .iter()
                    .find(|a| a.slot == guard.slot)
                    .unwrap()
                    .action,
                0
            );
        } else {
            assert!(hero.health > 0. && hero.health < 100.);
            assert_eq!(hero.action, 73);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn alternate_death_keeps_the_original_pose_clock_and_retry_seed() -> Result<()> {
    let mission = campaign::Mission {
        hero: campaign::Hero::Tesshu,
        stage: 5,
        layout: 0,
        difficulty: 2,
    };
    let mut reference = direct_mission(mission)?;
    let mut shown = direct_mission(mission)?;
    shown.set_tweaks(Tweaks {
        alternate_death_chance: 100,
        ..Default::default()
    });
    let idle = [Some(Pad::default()), None, None, None];
    let mut changed = 0;
    for tick in 0..320 {
        for game in [&mut reference, &mut shown] {
            if tick == 12 {
                game.defeat_player()?;
            }
            game.tick(idle)?;
        }
        assert_eq!(shown.state(), reference.state(), "tick {tick}");
        assert_eq!(shown.host.rng.0, reference.host.rng.0);
        assert_eq!(shown.death_waiting(), reference.death_waiting());
        if tick == 90 {
            shown.set_tweaks(Tweaks::default());
        }
        let layer = |layer| {
            shown.frame().commands.iter().find_map(|cmd| match cmd {
                Command::Draw(d) if d.layer == layer => Some(d),
                _ => None,
            })
        };
        if let Some(alt) = layer(EffectLayer::Outfit) {
            assert!(tick >= 12);
            let original = layer(EffectLayer::OriginalBody).unwrap();
            assert!(reference.frame().commands.iter().any(|cmd|matches!(cmd,
                Command::Draw(d) if d.indices==original.indices && d.device.constants==original.device.constants)));
            changed += usize::from(alt.device.constants != original.device.constants);
        }
        if shown.death_waiting() {
            break;
        }
    }
    assert!(changed > 130);
    assert!(shown.death_waiting());
    Ok(())
}
