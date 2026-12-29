//! GPU assets live for the duration of a stage. A draw samples the last
//! completed tick, including the game camera, stage visibility and cast.
#[path = "actors.rs"]
mod actors;
#[path = "geometry.rs"]
mod geometry;
#[path = "gpu.rs"]
mod gpu;
#[path = "overlay.rs"]
mod overlay;
use actors::Actors;
use geometry::Mesh;
use glam::{Mat4, Vec4};
use gpu::Gpu;
use std::{ops::Range, path::Path};
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{player::Hero, scenery::Scenery},
};
use tenchu_kurenai::{Assets, mission::Mission, player::Control, save::Save, world::World};

pub(super) struct Graphics {
    pub(super) gpu: Gpu,
    scene: Scenery,
    chunks: Vec<Range<usize>>,
    stage: Mesh,
    actors: Actors,
    overlay: overlay::Overlay,
    frame: Mesh,
}

impl Graphics {
    pub async fn new(
        adapter: &wgpu::Adapter,
        format: wgpu::TextureFormat,
        assets: &Assets<impl ReadAt>,
        world: &World,
    ) -> Result<Self> {
        let mut gpu = Gpu::new(adapter, format).await?;
        let mut scene = assets.scenery(&world.stage)?;
        let (stage, chunks) = Mesh::scenery(&mut gpu, &mut scene);
        let overlay = overlay::Overlay::new(&mut gpu, assets.scene_textures(world.stage.episode)?);
        Ok(Self {
            overlay,
            gpu,
            scene,
            chunks,
            stage,
            actors: Actors::default(),
            frame: Mesh::default(),
        })
    }

    pub fn draw(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &World,
        target: &wgpu::Texture,
    ) -> Result<()> {
        let game = &world.mission.game;
        let player = world.player.actor.position.to_array();
        let cut = world.story.as_ref().map_or(0, |s| s.director.playback.cut);
        let visible = self.scene.visible_in_cut(
            &world.streaming.resident,
            &world.stage,
            player,
            game.cutscene_status,
            game.judgment,
            cut,
        );
        let fog = world.display.fog.current;
        let lens = world.projection().matrix;
        let gs_to_clip = Mat4::from_cols(
            Vec4::X / 256.,
            Vec4::NEG_Y / 112.,
            Vec4::Z / 230000000.,
            Vec4::new(-2048. / 256., 2048. / 112., 0., 1.),
        );
        let [x, y, z, w] = (gs_to_clip * lens).to_cols_array_2d();
        let [r, g, b] = fog.color.map(|c| f32::from(c) / 255.);
        let uniforms = [
            x,
            y,
            z,
            w,
            [r, g, b, fog.depth],
            [fog.rate as f32, 0., 0., 0.],
        ];
        self.frame.clear();
        if !game.hidden {
            self.frame.rect([0., 0., 512., 224.], [r, g, b, 1.]);
            self.overlay.background(&mut self.frame, world);
        }
        let background = self.frame.batches.len();
        if !game.hidden {
            self.actors.draw(
                &mut self.gpu,
                assets,
                world,
                &mut self.frame,
                &world.display.environment,
                &world.display.lights,
            )?;
        }
        let overlay = self.frame.batches.len();
        if !game.hidden && world.show_hud {
            self.overlay.hud(&mut self.frame, world);
        }
        if let Some(story) = &world.story
            && game.cutscene_status & 1 != 0
        {
            for curtain in story
                .director
                .playback
                .screen
                .curtains
                .iter()
                .flatten()
                .filter(|c| c.visible())
            {
                self.frame
                    .rect(curtain.edges.map(|n| n as f32), [0., 0., 0., 1.]);
            }
        }
        if game.fade.alpha >= 0.5 {
            let [r, g, b, _] = game.fade.color.to_le_bytes().map(|c| f32::from(c) / 255.);
            self.frame.rect(
                [0., 0., 512., 224.],
                [r, g, b, game.fade.alpha.round() / 128.],
            );
        }
        self.frame.upload(&self.gpu);
        let width = target.width() as f32;
        let height = target.height() as f32;
        let scale = (width / 4.).min(height / 3.);
        let rect = [
            (width - scale * 4.) * 0.5,
            (height - scale * 3.) * 0.5,
            scale * 4.,
            scale * 3.,
        ];
        self.gpu.draw(target, &uniforms, rect, |gpu, pass| {
            if !game.hidden {
                self.frame.bind(pass);
                gpu.batch(pass, &self.frame, 0..background);
                self.stage.bind(pass);
                let mut visible = visible.peekable();
                while let Some(i) = visible.next_if(|&i| !self.scene.chunks[i].late()) {
                    gpu.batch(pass, &self.stage, self.chunks[i].clone());
                }
                self.frame.bind(pass);
                gpu.batch(pass, &self.frame, background..overlay);
                self.stage.bind(pass);
                for i in visible {
                    gpu.batch(pass, &self.stage, self.chunks[i].clone());
                }
            }
            self.frame.bind(pass);
            gpu.batch(pass, &self.frame, overlay..self.frame.batches.len());
        });
        Ok(())
    }
}

pub(crate) fn render(
    assets: Assets<impl ReadAt>,
    path: &Path,
    episode: u8,
    ticks: u32,
) -> Result<()> {
    let save = Save::default();
    let hero = Hero::for_episode(episode).ok_or("Kurenai requires a story episode from 0 to 17")?;
    let mut world =
        save.loadout(hero)
            .load_world(&assets, 0, Mission::new(episode.into(), 1), &save)?;
    for _ in 0..ticks {
        let control = Control {
            pad: save.settings.controls(),
            ..Default::default()
        };
        world.tick(&Default::default(), control, &mut || 7)?;
    }
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .ok_or("No graphics adapter")?;
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm, &assets, &world).await
    })?;
    let image = graphics.gpu.capture_target([1024, 768]);
    graphics.draw(&assets, &world, &image)?;
    crate::capture::read_image(&graphics.gpu.device, &graphics.gpu.queue, &image, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_repeated_drawing() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let save = Save::default();
        let mut world = save
            .loadout(Hero::Rin)
            .load_world(&assets, 0, Mission::new(3, 1), &save)
            .unwrap();
        for _ in 0..120 {
            world
                .tick(&Default::default(), Default::default(), &mut || 7)
                .unwrap();
        }
        let mut graphics = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm, &assets, &world)
                .await
                .unwrap()
        });
        let target = graphics.gpu.capture_target([320, 240]);
        let mut draw = |world: &World| {
            graphics.draw(&assets, world, &target).unwrap();
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        let frame = draw(&world);
        assert!(frame.chunks_exact(4).any(|p| p[0] > 64));
        assert_eq!(frame, draw(&world));
        for _ in 0..30 {
            world
                .tick(&Default::default(), Default::default(), &mut || 7)
                .unwrap();
        }
        assert_ne!(frame, draw(&world));
    }
}
