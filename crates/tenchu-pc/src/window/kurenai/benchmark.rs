//! Fixed Kurenai workloads with their own campaign, scene textures and frame history.
use super::{Campaign, Graphics, PcmMode, Session, Settings, View, ms};
use crate::{
    debug::{camera::Camera, inspection::Scene as _},
    performance::CpuFrame,
    window::benchmark as shared,
};
use std::time::Instant;
use tenchu_assets::Result;
use tenchu_kurenai::input::Pads;

const ARTWORK: &str = "Tenchu Kurenai · Japanese PS2 disc";
const CLIPS: [(u8, u8); 4] = [(0, 0), (3, 0), (11, 0), (13, 2)];

struct Scene {
    game: Campaign,
    motion: super::super::interpolation::History,
    springs: super::super::pack_motion::Springs,
    wardrobe: super::super::wardrobe::Wardrobe,
    pads: Pads,
    start: Camera,
    pivot: f32,
}

impl Scene {
    fn load(campaign: &Campaign, episode: u8, layout: u8) -> Result<Box<Self>> {
        let mut game = campaign.benchmark(episode, layout)?;
        let mut pads = Pads::default();
        for _ in 0..120 {
            tick(&mut game, &mut pads)?;
        }
        let world = game.world().ok_or("No Kurenai benchmark world")?;
        let start = world.camera().ok_or("No Kurenai benchmark camera")?;
        let pivot = start
            .position
            .distance(world.player.actor.position - glam::Vec3::Y * 100.);
        Ok(Box::new(Self {
            game,
            motion: Default::default(),
            springs: Default::default(),
            wardrobe: Default::default(),
            pads,
            start,
            pivot,
        }))
    }

    fn camera(&self, phase: f32) -> Camera {
        let mut camera = self.start;
        // The first two starts face a wall and the far side of the bridge.
        // Swing towards the doorway and the street during the camera path.
        let (offset, sweep) = match self.game.quick_request().episode {
            0 => (-0.61, 0.26),
            3 => (-0.59, 0.50),
            _ => (-0.25, 0.50),
        };
        camera.yaw += offset + phase * sweep;
        camera.position += (self.start.forward() - camera.forward()) * self.pivot;
        camera.pitch += 0.10;
        camera
    }
}

fn tick(game: &mut Campaign, pads: &mut Pads) -> Result<()> {
    game.read(pads, [Some(Default::default()), None]);
    // Exercise the full mixer but keep the host output silent. Use the
    // fixed timer sample from render-kurenai across machines and trials.
    std::hint::black_box(game.tick(&mut pads.ports, &mut || 7)?);
    Ok(())
}

pub(super) struct Benchmarks {
    ui: shared::Benchmarks<()>,
    scene: Option<Box<Scene>>,
    graphics: Option<Box<Graphics>>,
    last: Option<Instant>,
    cancelled: Option<String>,
    pub exit: bool,
}

impl Default for Benchmarks {
    fn default() -> Self {
        let mut ui = shared::Benchmarks::new(None);
        ui.description = "Run four Kurenai camera paths with Rin and Ayame. Each frame advances the mission and mixes audio. Your campaign or randomizer stays paused.";
        ui.optimisation = "Auto-optimise starts with Modern Ultra. It can test 4× anisotropy and disabling character shadows, then checks improvements over longer runs. It saves the selected visual preset.";
        ui.gpu_note = "Kurenai measures the complete scene, including character shadows and screen effects. GPU time is unavailable without timestamp support.";
        Self {
            ui,
            scene: None,
            graphics: None,
            last: None,
            cancelled: None,
            exit: false,
        }
    }
}

impl Benchmarks {
    pub fn active(&self) -> bool {
        self.ui.open || self.running()
    }

    pub fn running(&self) -> bool {
        self.ui.run.is_some() || self.ui.pending.is_some()
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if self.ui.show(ctx) {
            self.dismiss();
        }
    }

    pub fn interrupt(&mut self, reason: &str) {
        // Some hosts send initial size and focus events before the first draw.
        if self.ui.run.is_some() {
            self.cancelled = Some(reason.into());
        }
    }

    pub fn dismiss(&mut self) {
        self.ui.open = false;
        if self.running() {
            self.cancelled = Some("Cancelled by user".into());
        }
    }

    fn start(
        &mut self,
        settings: &Settings,
        graphics: &Graphics,
        adapter: &wgpu::AdapterInfo,
        size: [u32; 2],
    ) {
        let Some(options) = self.ui.pending.take() else {
            return;
        };
        let artwork = graphics.artwork.as_ref().map_or_else(
            || ARTWORK.to_owned(),
            |art| format!("{ARTWORK} + {} local replacements", art.textures.len()),
        );
        let samples = graphics.gpu.sample_counts();
        let mut run = shared::Run::new(
            (),
            options,
            settings,
            &graphics.gpu.device,
            samples,
            adapter,
            size,
            graphics.gpu.format,
            artwork.clone(),
            CLIPS.len(),
        );
        run.kurenai(samples, graphics.gpu.post_backend.is_some());
        run.artwork = artwork;
        self.graphics = Some(Box::new(graphics.benchmark()));
        self.ui.run = Some(run);
        self.ui.open = false;
    }

    fn advance(&mut self, campaign: &Campaign, timing: &mut CpuFrame) -> Result<bool> {
        if let Some(reason) = self.cancelled.take() {
            return Err(reason);
        }
        let run = self.ui.run.as_mut().unwrap();
        if run.frame >= run.frames() {
            let (episode, layout) = CLIPS[run.scene];
            if !run.finish_scene(&format!("kurenai-{episode}-{}", layout + 1)) {
                return Err("No Kurenai benchmark frames were measured".into());
            }
            run.scene += 1;
            if run.scene == CLIPS.len() {
                if !run.next_trial() {
                    return Ok(false);
                }
                run.scene = 0;
            }
            self.scene = None;
        }
        if self.scene.is_none() {
            let (episode, layout) = CLIPS[run.scene];
            let scene = Scene::load(campaign, episode, layout)?;
            let hero = scene.game.quick_request().hero;
            run.title = format!("{hero:?} · Episode {episode} · Layout {}", layout + 1);
            run.frame = 0;
            self.scene = Some(scene);
            self.last = None;
        }
        let scene = self.scene.as_mut().unwrap();
        let start = Instant::now();
        timing.interval = self.last.replace(start).map_or(0., ms);
        run.frame += 1;
        scene.motion.capture(&scene.game, &run.settings);
        tick(&mut scene.game, &mut scene.pads)?;
        scene.motion.advance(0.5);
        scene.wardrobe.update(&scene.game, &run.settings)?;
        scene.springs.advance(
            &scene.game,
            &run.settings,
            self.graphics.as_ref().unwrap().artwork.as_ref(),
            &scene.wardrobe,
        );
        if !scene
            .game
            .world()
            .is_some_and(|w| w.gameplay() && !w.mission.game.hidden)
        {
            return Err(format!("Kurenai gameplay stopped in {}", run.title));
        }
        timing.simulation = ms(start);
        Ok(true)
    }

    fn draw(&mut self, target: &wgpu::Texture, timing: &mut CpuFrame) -> Result<()> {
        let start = Instant::now();
        let run = self.ui.run.as_ref().unwrap();
        let scene = self.scene.as_ref().unwrap();
        let graphics = self.graphics.as_mut().unwrap();
        let camera = scene.camera(run.frame as f32 / run.frames() as f32);
        graphics.options = Session::render_options(&run.settings, Some(camera));
        let alpha = scene
            .motion
            .poses(&scene.game, &run.settings, &mut graphics.poses);
        graphics.poses.dress(&scene.wardrobe, alpha);
        graphics.poses.springs =
            scene
                .springs
                .sample(&scene.game, &run.settings, graphics.artwork.as_ref(), alpha);
        scene.game.draw(graphics, target)?;
        timing.draw.submit = graphics.gpu.profile.as_ref().unwrap().submit_ms;
        timing.prepare = ms(start) - timing.draw.submit;
        Ok(())
    }

    fn record(&mut self, timing: CpuFrame) {
        let gpu = &self.graphics.as_ref().unwrap().gpu;
        let timer = gpu.profile.as_ref().unwrap().timer.as_ref();
        self.ui.run.as_mut().unwrap().record(timing, timer);
    }

    fn finish(&mut self, cancelled: Option<String>) -> shared::Finished<()> {
        self.scene = None;
        self.graphics = None;
        self.last = None;
        self.cancelled = None;
        let result = self.ui.finish(cancelled).unwrap();
        self.exit = result.options.exit;
        result
    }

    #[cfg(not(target_os = "android"))]
    fn offscreen(
        &mut self,
        campaign: &Campaign,
        settings: &Settings,
        graphics: &Graphics,
        adapter: &wgpu::AdapterInfo,
        size: [u32; 2],
    ) -> Result<()> {
        let device = &graphics.gpu.device;
        if size
            .iter()
            .any(|&d| d > device.limits().max_texture_dimension_2d)
        {
            return Err("Kurenai benchmark size exceeds GPU limits".into());
        }
        self.start(settings, graphics, adapter, size);
        let texture = self
            .ui
            .run
            .as_ref()
            .unwrap()
            .target_texture()
            .unwrap()
            .clone();
        loop {
            let mut timing = CpuFrame::default();
            if !self.advance(campaign, &mut timing)? {
                break;
            }
            self.draw(&texture, &mut timing)?;
            let wait = Instant::now();
            device.poll(wgpu::Maintain::Wait);
            timing.draw.wait = ms(wait);
            self.record(timing);
        }
        Ok(())
    }
}

impl Session {
    pub(super) fn window_size(&self) -> winit::dpi::Size {
        if let Some([w, h]) = self.benchmarks.ui.pending.as_ref().and_then(|o| o.size) {
            winit::dpi::PhysicalSize::new(w, h).into()
        } else if self.campaign.coop {
            winit::dpi::LogicalSize::new(1280., 480.).into()
        } else {
            winit::dpi::LogicalSize::new(1024., 768.).into()
        }
    }

    pub(super) fn open_benchmarks(&mut self) -> Result<()> {
        if self.multiplayer.active() {
            return Err("Leave the network room before benchmarking".into());
        }
        self.close();
        if let Some(pcm) = &mut self.audio {
            pcm.configure(PcmMode::Paused, self.settings.volume);
        }
        self.controls.xbox_feedback([[0; 2]; 4], [0.; 4]);
        self.benchmarks.ui.open = true;
        Ok(())
    }

    fn finish_benchmark(&mut self, cancelled: Option<String>) -> Result<()> {
        let result = self.benchmarks.finish(cancelled);
        self.reset_input();
        if result.options.exit {
            result.export?;
            return result.cancelled.map_or(Ok(()), Err);
        }
        if let Some(auto) = result.recommendation {
            let apply = self.presets.save_auto(auto.clone()).and_then(|_| {
                auto.visual.apply(&mut self.settings);
                self.store.write(&self.settings)
            });
            if let Err(error) = apply {
                self.notice = Some(error);
            }
        }
        Ok(())
    }
}

impl View {
    pub(super) fn benchmark(&mut self, session: &mut Session) -> Result<()> {
        if self.config.present_mode != wgpu::PresentMode::AutoNoVsync {
            self.config.present_mode = wgpu::PresentMode::AutoNoVsync;
            self.resize();
        }
        self.graphics.artwork = session.artwork.active(&session.settings);
        session.benchmarks.start(
            &session.settings,
            &self.graphics,
            &self.adapter,
            [self.config.width, self.config.height],
        );
        let cancelled = match self.benchmark_frame(session) {
            Ok(true) => return Ok(()),
            Ok(false) => None,
            Err(error) => Some(error),
        };
        session.finish_benchmark(cancelled)
    }

    fn benchmark_frame(&mut self, session: &mut Session) -> Result<bool> {
        let mut timing = CpuFrame::default();
        if !session.benchmarks.advance(&session.campaign, &mut timing)? {
            return Ok(false);
        }
        let start = Instant::now();
        let frame = self
            .surface
            .get_current_texture()
            .map_err(|e| e.to_string())?;
        timing.draw.wait = ms(start);
        session.benchmarks.draw(&frame.texture, &mut timing)?;
        let start = Instant::now();
        let output = self.panel.run(session, &self.window, &mut self.graphics);
        let gpu = &self.graphics.gpu;
        self.panel.paint(
            &self.window,
            &gpu.device,
            &gpu.queue,
            &frame.texture,
            None,
            output,
        );
        timing.overlay = ms(start);
        let start = Instant::now();
        self.window.pre_present_notify();
        frame.present();
        timing.draw.submit += ms(start);
        session.benchmarks.record(timing);
        Ok(true)
    }
}

#[cfg(not(target_os = "android"))]
pub(crate) fn command(assets: super::Disc, options: shared::Options) -> Result<()> {
    let store = super::Store::new()?;
    let mut settings = store.load()?;
    let campaign = Campaign::open(assets, super::Storage::volatile(), None, false)?;
    if options.offscreen {
        let size = options.size.unwrap_or([1024, 768]);
        let mut benchmark = Benchmarks::default();
        benchmark.ui.pending = Some(options);
        let (mut graphics, adapter) = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .ok_or("No graphics adapter for Kurenai benchmark")?;
            let graphics = Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await?;
            Ok::<_, String>((graphics, adapter.get_info()))
        })?;
        graphics.artwork = super::super::artwork::Library::configured(&settings);
        let measured = benchmark.offscreen(&campaign, &settings, &graphics, &adapter, size);
        if benchmark.ui.run.is_some() {
            benchmark.finish(measured.as_ref().err().cloned()).export?;
        }
        return measured;
    }
    if options.size.is_some() {
        settings.fullscreen = false;
    }
    let mut session = Session::with_campaign(
        campaign,
        settings,
        store,
        super::Players::Solo,
        None,
        crate::settings::library::Manager::new(crate::storage::UserFile::Presets.path()?),
    );
    session.reload_artwork();
    session.benchmarks.ui.pending = Some(options);
    let app = super::Application {
        session,
        view: None,
        error: None,
    };
    let events = winit::event_loop::EventLoop::new().map_err(|e| e.to_string())?;
    crate::window::desktop::Current::Kurenai(Box::new(app)).run(events)
}

#[cfg(test)]
#[path = "benchmark_tests.rs"]
mod tests;
