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

fn open() -> Result<Game<Source>> {
    let path = std::env::var_os("TENCHU_RFD_DISC").ok_or("Set TENCHU_RFD_DISC")?;
    let disc = Disc::open(
        Source(RefCell::new(File::open(path).map_err(|e| e.to_string())?)),
        SectorFormat::Iso,
        0,
    )?;
    Game::open(disc, None, Box::new(EndMovies))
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
    let mut game = open()?;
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
                "rfd-{}-{tick}.png",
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
        }
        Ok(())
    }
}
