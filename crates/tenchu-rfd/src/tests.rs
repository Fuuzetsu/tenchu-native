use super::*;
use std::{
    cell::RefCell,
    fs::File,
    io::{Read, Seek, SeekFrom},
};
use tenchu_assets::disc::SectorFormat;

struct Source(RefCell<File>);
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

struct EndMovies;
impl Movies for EndMovies {
    fn open(&mut self, _: &str, _: Vec<u8>, _: bool) -> Result<()> {
        Ok(())
    }
    fn frame(&mut self, _: u32) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
    fn close(&mut self) {}
}

fn disc() -> Result<Disc<Source>> {
    let path = std::env::var_os("TENCHU_RFD_DISC").ok_or("Set TENCHU_RFD_DISC")?;
    Disc::open(
        Source(RefCell::new(File::open(path).map_err(|e| e.to_string())?)),
        SectorFormat::Iso,
        0,
    )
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
    let mut game = Game::open(disc()?, None, Box::new(EndMovies))?;
    let mut prompt = false;
    let mut menu = false;
    let mut cutscene = false;
    let mut analog = 0;
    let mut character_frames = 0;
    let mut preview = false;
    let mut items = false;
    for _ in 0..4200 {
        let s = *game.state();
        #[cfg(feature = "gpu")]
        if let Some(c) = capture.as_mut() {
            c.draw(&game)?;
        }
        let mut pad = Pad::default();
        match (s.mode, s.title_phase) {
            (1, 1) => {
                assert!(game.samples().iter().flatten().any(|&s| s != 0.0));
                assert!(
                    game.frame()
                        .commands
                        .iter()
                        .any(|cmd| matches!(cmd,Command::Draw(d) if d.device.textures[0]!=0))
                );
                prompt = true;
                pad.buttons = Pad::START;
            }
            (1, 3 | 4) if s.total.is_multiple_of(30) => {
                menu |= s.title_phase == 4;
                pad.buttons = Pad::A;
            }
            (7, _) if s.phase == 4 => {
                character_frames += 1;
                if ayame && character_frames == 300 {
                    pad.buttons = Pad::RIGHT;
                }
                if character_frames == 360 {
                    pad.buttons = Pad::A;
                }
            }
            (9, _) if s.total.is_multiple_of(60) => pad.buttons = Pad::A,
            (2 | 8 | 10, _) if s.total.is_multiple_of(45) => {
                preview |= s.mode == 10;
                items |= s.mode == 8;
                pad.buttons = Pad::START;
            }
            (5, _) => {
                cutscene = true;
                if s.total.is_multiple_of(10) {
                    pad.buttons = Pad::START;
                }
            }
            (3, _) if (ayame || cutscene) && s.mission_time > 90 => {
                let player = s.players[0];
                // stage/player_starts.cpp, firstPlayerStarts[16] and storyStarts[1][1].
                let (stage, hero, x, z) = if ayame {
                    (1, 1, 6998., -21307.)
                } else {
                    (26, 0, 8406., -10217.)
                };
                if analog == 0 {
                    assert!(prompt && menu);
                    if ayame {
                        assert!(preview && items);
                    }
                    assert_eq!((s.stage, s.hero, s.player_ports), (stage, hero, [0, -2]));
                    assert_eq!([player.position[0], player.position[2]], [x, z]);
                    assert_eq!(player.health, 100.);
                } else if analog == 30 {
                    assert_eq!(player.stick_speed, 2);
                    assert_ne!([player.position[0], player.position[2]], [x, z]);
                    if !ayame {
                        assert_eq!((player.action, player.animation), (5, 6));
                    }
                    return Ok(());
                }
                analog += 1;
                pad.left = [0, 30000];
            }
            _ => {}
        }
        game.tick([Some(pad), None, None, None])?;
    }
    Err(format!("Story failed to start: {:?}", game.state()))
}

#[cfg(feature = "gpu")]
struct Capture {
    ayame: bool,
    path: std::path::PathBuf,
    device: wgpu::Device,
    queue: wgpu::Queue,
    target: wgpu::Texture,
    renderer: crate::gpu::Renderer,
}
#[cfg(feature = "gpu")]
impl Capture {
    fn new(path: std::path::PathBuf, ayame: bool) -> Self {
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
        let renderer = crate::gpu::Renderer::new(&device, &queue, format, [640, 480]);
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

    fn render(&mut self, game: &Game<Source>) -> Result<()> {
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

    fn compare_settings(&mut self, game: &Game<Source>) -> Result<()> {
        use crate::gpu::Options;
        let original = self.capture("original");
        let modern = Options {
            samples: 4,
            filtering: 6,
            magnification: 1,
            fog: false,
            ..Options::default()
        };
        for (name, options) in [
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
            ("restored", Options::default()),
        ] {
            self.renderer.configure(&self.device, [640, 480], options);
            self.render(game)?;
            let data = self.capture(name);
            assert_eq!(data == original, name == "restored", "{name}");
        }
        Ok(())
    }

    fn capture(&self, name: &str) -> Vec<u8> {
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
