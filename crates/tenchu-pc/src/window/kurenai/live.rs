//! Native window and 60 Hz pad sampling for Kurenai.
#[path = "benchmark.rs"]
mod benchmark;
#[cfg(not(target_os = "android"))]
pub(crate) use benchmark::command as benchmark_command;
#[path = "camera_input.rs"]
mod camera_input;
#[path = "capture.rs"]
mod capture;
pub(super) use capture::render;
#[path = "cinematic.rs"]
mod cinematic;
#[cfg(test)]
#[path = "controller_tests.rs"]
mod controller_tests;
#[path = "custom_audio.rs"]
mod custom_audio;
#[path = "death.rs"]
mod death;
#[path = "history.rs"]
mod history;
#[path = "inspection.rs"]
mod inspection;
#[path = "network.rs"]
mod network;
#[path = "panel.rs"]
mod panel;
#[path = "pick.rs"]
mod pick;
#[path = "practice.rs"]
mod practice;
#[path = "randomizer.rs"]
mod randomizer;
#[path = "report.rs"]
mod report;
#[path = "sounds.rs"]
mod sounds;
#[path = "tools.rs"]
mod tools;
#[path = "weather_audio.rs"]
mod weather_audio;

use super::{
    Launch, Players,
    campaign::{Campaign, Disc},
    graphics::Graphics,
};
use crate::{
    audio::output::{Pcm, PcmMode},
    controls::Controls,
    kurenai::save::Storage,
    performance::{CpuFrame, Performance},
    settings::{Settings, Store},
    startup::Destination,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use tenchu_core::clock::GameClock;
use tenchu_kurenai::input::{Pad, Pads};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

#[cfg(test)]
pub(super) fn high_preset(retro: bool) -> super::graphics::Options {
    let mut settings = Settings::default();
    settings.set_visual_preset(crate::settings::presets::MODERN_HIGH);
    settings.retro = retro;
    Session::render_options(&settings.rendering(), None)
}

fn ms(start: Instant) -> f32 {
    start.elapsed().as_secs_f32() * 1000.
}

#[derive(Default)]
struct MenuPad {
    layout: crate::settings::MenuButtons,
    held: u16,
    blocked: u16,
}

impl MenuPad {
    fn sample(&mut self, layout: crate::settings::MenuButtons, raw: u16) -> u16 {
        use tenchu_kurenai::input::{CIRCLE, CROSS, TRIANGLE};
        // Holding Confirm through Resume must not generate a fresh Jump.
        if self.layout != layout {
            for key in [CROSS, CIRCLE, TRIANGLE] {
                if self.layout.kurenai(key) != layout.kurenai(key) {
                    self.blocked |= self.held & key;
                }
            }
            self.layout = layout;
        }
        self.held = raw;
        self.blocked &= raw;
        layout.kurenai(raw & !self.blocked)
    }
}

struct Session {
    campaign: Campaign,
    death: death::Wait,
    cinematic: cinematic::Cameras,
    motion: super::interpolation::History,
    springs: super::pack_motion::Springs,
    wardrobe: super::wardrobe::Wardrobe,
    benchmarks: benchmark::Benchmarks,
    performance: Performance,
    artwork: super::artwork::Library,
    rewind: crate::window::rewind::native::Rewind<Session>,
    control: bool,
    multiplayer: crate::window::multiplayer::Multiplayer,
    network: network::Network,
    randomizer: randomizer::Randomizer,
    audio: Option<Pcm>,
    controls: Controls,
    mouse: camera_input::MouseCamera,
    touch: crate::touch::Overlay,
    pads: Pads,
    controls_suppressed: bool,
    menu_pads: [MenuPad; 2],
    settings: Settings,
    sample_counts: Vec<u32>,
    store: Store,
    debug: crate::debug::Debug,
    sounds: sounds::Sounds,
    orbit: crate::navigation::Orbit,
    destination: Option<Destination>,
    notice: Option<String>,
    clock: GameClock,
    music_clock: GameClock,
    last: Instant,
    focused: bool,
    paused: bool,
    capture: bool,
    panel: crate::settings::menu::Menu,
    presets: crate::settings::library::Manager,
    launcher: Option<tools::Launcher>,
    dialog: crate::diagnostics::Save,
    recent: crate::diagnostics::Recent<report::Frame>,
    fps: f32,
    cursor: Option<winit::dpi::PhysicalPosition<f64>>,
}

// TIMER0_MODE=0x83. The source resets COUNT at frame entry.
fn host_timer() -> impl FnMut() -> u16 {
    let start = Instant::now();
    move || (start.elapsed().as_nanos() * 15734 / 1_000_000_000) as u16
}

impl Session {
    fn new(assets: Disc, launch: Launch) -> Result<Self> {
        let store = Store::new()?;
        let settings = store.load_for(crate::settings::runtime::Runtime::Kurenai)?;
        let campaign = Campaign::open(
            assets,
            Storage::new()?,
            match launch.start {
                super::Start::Episode(episode, layout) => Some((episode, layout)),
                _ => None,
            },
            launch.players != Players::Solo,
        )?;
        let audio = Pcm::new()
            .inspect_err(|e| eprintln!("Audio unavailable. {e}"))
            .ok();
        let mut session = Self::with_campaign(
            campaign,
            settings,
            store,
            launch.players,
            audio,
            crate::settings::library::Manager::new(crate::storage::UserFile::Presets.path()?),
        );
        session.reload_artwork();
        if matches!(launch.start, super::Start::Launcher) {
            session.open_launcher();
        }
        Ok(session)
    }

    fn reload_artwork(&mut self) {
        self.panel.artwork_status = self.artwork.reload().unwrap_or_else(|e| {
            self.notice = Some(e.clone());
            e
        });
    }

    fn with_campaign(
        mut campaign: Campaign,
        settings: Settings,
        store: Store,
        players: Players,
        audio: Option<Pcm>,
        presets: crate::settings::library::Manager,
    ) -> Self {
        campaign.install_patrols(&settings.enemy_replacements);
        Self {
            campaign,
            benchmarks: Default::default(),
            performance: Performance::combined_gpu(),
            artwork: Default::default(),
            rewind: Default::default(),
            control: false,
            multiplayer: Default::default(),
            randomizer: Default::default(),
            network: Default::default(),
            audio,
            controls: Controls::kurenai(players == Players::Keyboard),
            pads: Default::default(),
            controls_suppressed: false,
            menu_pads: Default::default(),
            touch: crate::touch::Overlay::ps2(),
            settings,
            sample_counts: vec![1],
            store,
            debug: Default::default(),
            sounds: Default::default(),
            orbit: Default::default(),
            destination: None,
            notice: None,
            clock: Default::default(),
            music_clock: Default::default(),
            last: Instant::now(),
            focused: true,
            paused: false,
            death: Default::default(),
            cinematic: Default::default(),
            motion: Default::default(),
            springs: Default::default(),
            wardrobe: Default::default(),
            capture: false,
            panel: crate::settings::menu::Menu::indexed(),
            presets,
            launcher: None,
            dialog: Default::default(),
            recent: Default::default(),
            fps: 0.,
            cursor: None,
            mouse: Default::default(),
        }
    }

    fn reset_input(&mut self) {
        self.debug.looking = false;
        self.mouse = Default::default();
        self.touch.clear();
        self.controls.clear();
        self.controls_suppressed = true;
        self.menu_pads = Default::default();
        self.clock.discard_host_backlog();
        self.music_clock.discard_host_backlog();
        self.last = Instant::now();
    }

    fn read_local(&mut self, mut samples: [Option<Pad>; 2]) -> [Option<Pad>; 2] {
        let buttons = self.campaign.menu_buttons(self.settings.menu_buttons());
        for (state, sample) in self.menu_pads.iter_mut().zip(&mut samples) {
            if let Some(pad) = sample {
                pad.buttons = state.sample(buttons, pad.buttons);
            } else {
                *state = MenuPad::default();
            }
        }
        if std::mem::take(&mut self.controls_suppressed) {
            self.pads.rearm_after_suppression(samples);
            self.campaign.rearm_movie_input();
        }
        self.campaign.read(&mut self.pads, samples);
        samples
    }

    fn speed(&self) -> u16 {
        use tenchu_kurenai::{game::Screen, results::RoundStatus};

        if !self.campaign.playing_movie() {
            let Some(w) = self.campaign.world() else {
                return 100;
            };
            let g = &w.mission.game;
            if g.paused
                || matches!(g.screen, Screen::Continue | Screen::GameOver)
                || w.tutorial.as_ref().is_some_and(|lesson| !lesson.playing())
                || w.round.as_ref().is_some_and(|round| {
                    matches!(
                        round.status,
                        RoundStatus::Clear | RoundStatus::Defeated | RoundStatus::Timeout
                    )
                })
            {
                return 100;
            }
            if !w.mission.in_cutscene {
                return self.debug.speed;
            }
        }
        if self.controls.held(KeyCode::Backspace) {
            0
        } else {
            self.settings.cutscene_speed * self.debug.speed
        }
    }

    #[cfg(target_os = "android")]
    fn system_back(&mut self, events: &ActiveEventLoop) {
        let close = self.panel.open
            || self.benchmarks.active()
            || self.multiplayer.open
            || self.randomizer.open()
            || self.launcher.is_some()
            || self.debug.camera.is_some()
            || self.debug.camera_actor.is_some()
            || self.debug.photo_mode;
        if close {
            self.key(KeyCode::Escape, true);
        } else if self.campaign.at_title() && !self.multiplayer.active() {
            events.exit();
        } else {
            self.key(KeyCode::F1, true);
        }
    }

    #[cfg(test)]
    fn advance(&mut self) -> Result<()> {
        self.advance_timed(&mut CpuFrame::default())
    }

    fn advance_timed(&mut self, time: &mut CpuFrame) -> Result<()> {
        let before = self.weather_time();
        self.advance_game(time)?;
        self.update_weather_audio(before);
        Ok(())
    }

    fn advance_game(&mut self, time: &mut CpuFrame) -> Result<()> {
        if self.benchmarks.active() {
            self.motion = Default::default();
            return Ok(());
        }
        let now = Instant::now();
        let elapsed = now.duration_since(self.last);
        self.last = now;
        if !elapsed.is_zero() {
            let dt = elapsed.as_secs_f32();
            self.fps += (dt.recip() - self.fps) * (dt * 4.).min(1.);
        }
        if let Some(result) = self.dialog.poll() {
            let notice = match result {
                Ok(Some(path)) => format!("Saved {path}"),
                Ok(None) => String::new(),
                Err(e) => e,
            };
            self.panel.notice = notice;
            self.reset_input();
        }
        #[cfg(target_os = "android")]
        self.poll_file();
        self.refresh_audio()?;
        let update = self.controls.poll(self.focused);
        if self.multiplayer.active() {
            self.update_room(elapsed);
            time.gameplay = !self.multiplayer.open && self.focused && self.in_play();
            return Ok(());
        }
        self.sync_practice(false);
        if self.menu_active() && !self.randomizer.open() && update.menu_pressed != 0 {
            self.controller(update.menu_pressed);
        }
        let menu = self.menu_active();
        if !menu && self.focused && self.holding_death() {
            self.death_pad(update.menu_pressed);
        }
        let waiting = self.holding_death();
        let frozen = waiting && !self.settings.live_death_scene;
        let blocked = self.dialog.active()
            || self.panel.combat_sounds.open
            || self.randomizer.open()
            || self.launcher.is_some()
            || !self.focused && self.settings.pause_on_defocus
            || self.panel.open && self.settings.pause_in_menu;
        let step = self.focused
            && !self.panel.combat_sounds.open
            && !self.dialog.active()
            && !self.randomizer.open()
            && std::mem::take(&mut self.debug.frame_step);
        if !menu
            && self.focused
            && let Some(camera) = self.debug.camera.as_mut()
        {
            camera.advance(
                &self.controls,
                elapsed.as_secs_f32(),
                100. * f32::from(self.debug.flight_speed),
                &self.settings.navigation,
            );
        }
        let speed = self.speed();
        let silent =
            frozen || blocked || self.paused || self.debug.photo_mode || speed != 100 || step;
        let music = (blocked || self.paused) && !waiting && self.allow_paused_music();
        if let Some(pcm) = &mut self.audio {
            pcm.configure(
                if music {
                    PcmMode::Music
                } else if silent {
                    PcmMode::Paused
                } else {
                    PcmMode::Game
                },
                self.settings.volume,
            );
        }
        if music && !step {
            self.advance_paused_music(elapsed)?;
        } else {
            self.music_clock.discard_host_backlog();
        }
        if waiting || blocked || self.paused || self.debug.photo_mode {
            self.controls.xbox_feedback([[0; 2]; 4], [0.; 4]);
        }
        let start = Instant::now();
        let preview = self.preview(elapsed, step);
        time.rewind += ms(start);
        if preview || (frozen || blocked || self.debug.photo_mode || self.paused) && !step {
            self.motion = Default::default();
            self.clock.discard_host_backlog();
            self.follow_actor(elapsed.as_secs_f32());
            return Ok(());
        }
        time.gameplay = !step && !waiting && self.in_play();
        let rate = u32::from(speed) * 60 / 100;
        let unpaced = step || speed == 0;
        if unpaced {
            self.clock.discard_host_backlog();
        } else if speed > 100 {
            self.clock
                .elapse_bounded(elapsed, Duration::from_millis(250));
        } else {
            self.clock.elapse(elapsed.min(Duration::from_millis(250)));
        }
        // A slow movie decode at 16x must still return to the event loop.
        // Carry finite-rate time to the next redraw until the rate changes.
        let deadline = Instant::now() + Duration::from_millis(12);
        for field in 0..2048 {
            if field != 0 && (step || (unpaced || speed > 100) && Instant::now() >= deadline) {
                break;
            }
            if unpaced {
                self.clock.step_unpaced();
            } else if self.clock.step_at_rate(rate).is_none() {
                break;
            }
            if self.holding_death() {
                self.observe_death(!silent)?;
                continue;
            }
            self.restore_death()?;
            let neutral = menu || self.debug.camera.is_some() || !self.focused;
            self.bandage_input(if neutral {
                [false; 4]
            } else {
                self.controls.xbox_bandages()
            });
            let walk = !neutral && self.controls.kurenai_keyboard_walk();
            let samples = if neutral {
                [
                    (!self.controls.kurenai_disconnected()).then(Default::default),
                    self.campaign.coop.then(Default::default),
                ]
            } else {
                let mut pads = self.controls.kurenai_pads();
                if let Some(first) = &mut pads[0] {
                    self.mouse
                        .sample(first, self.campaign.world(), 0, &self.settings.navigation);
                }
                if let Some(second) = &mut pads[1] {
                    camera_input::MouseCamera::apply(
                        second,
                        self.campaign.world(),
                        1,
                        &self.settings.navigation,
                        glam::Vec2::ZERO,
                    );
                }
                pads
            };
            let samples = self.read_local(samples);
            self.pads.ports[0].walk_modifier |= walk;
            if self.campaign.at_title() && !self.paused {
                let pressed = self.pads.ports[0].menu_repeat;
                use tenchu_kurenai::input::{LEFT, RIGHT};
                if pressed & (LEFT | RIGHT) != 0 {
                    self.destination = Some(Destination::Kurenai.adjacent(pressed & LEFT == 0));
                    break;
                }
            }
            if self.pads.ports[0].digital.pressed != 0 {
                self.notice = None;
            }
            report::record(&mut self.recent, &self.campaign, &self.pads, samples);
            self.motion.capture(&self.campaign, &self.settings);
            if let Err(error) = self
                .wardrobe
                .apply_styles(&mut self.campaign, &self.settings)
            {
                self.panel.notice = error;
            }
            let previous = self.campaign.generation;
            let samples = self
                .campaign
                .tick(&mut self.pads.ports, &mut host_timer())?;
            if self.offer_next_roll() {
                break;
            }
            if previous != self.campaign.generation {
                self.cancel_pick();
                self.sync_practice(false);
                self.clear_history();
            } else {
                self.restore_round_supplies();
            }
            self.death_tick();
            self.cinematic.advance(&self.campaign, &self.settings);
            self.wardrobe.update(&self.campaign, &self.settings)?;
            self.campaign
                .advance_tracks(&self.settings.graphics, &self.wardrobe);
            self.springs.advance(
                &self.campaign,
                &self.settings,
                self.artwork.active(&self.settings).as_ref(),
                &self.wardrobe,
            );
            let rewind = Instant::now();
            self.record_state();
            time.rewind += ms(rewind);
            let mut motors = [[0; 2]; 4];
            let mut gains = [0.; 4];
            if self.settings.frontend.rumble && !step {
                for (i, port) in self.pads.ports.iter().enumerate() {
                    (motors[i], gains[i]) =
                        self.settings.vibration.kurenai_feedback(port.vibration);
                }
            }
            self.controls.xbox_feedback(motors, gains);
            if !silent {
                self.write_samples(samples);
            }
            if self.campaign.world().is_none()
                && (self.debug.camera.is_some() || self.debug.camera_actor.is_some())
            {
                self.debug.return_camera();
            }
            if step || self.speed() != speed || self.holding_death() {
                self.clock.discard_host_backlog();
                break;
            }
        }
        if unpaced || self.speed() != speed || self.paused || self.holding_death() {
            self.motion = Default::default();
        } else {
            self.motion.advance(self.clock.interpolation_at_rate(rate));
        }
        self.follow_actor(elapsed.as_secs_f32());
        Ok(())
    }

    fn in_play(&self) -> bool {
        self.campaign
            .world()
            .is_some_and(|w| w.playing() && !w.mission.game.paused)
    }

    fn caption(&self) -> String {
        let mut title = self.campaign.caption(self.settings.menu_buttons());
        if let Some(message) = &self.notice {
            title.push_str(" · ");
            title.push_str(message.lines().next().unwrap_or_default());
        }
        if self.paused {
            title.push_str(" · Paused");
        }
        title
    }
}

struct View {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    scaled: Option<crate::renderer::scale::Scaled>,
    graphics: Graphics,
    adapter: wgpu::AdapterInfo,
    caption: String,
    panel: panel::Panel,
    fullscreen: bool,
}

impl View {
    async fn new(events: &ActiveEventLoop, session: &Session) -> Result<Self> {
        let caption = session.caption();
        let window = Arc::new(
            events
                .create_window(
                    crate::app_icon::window_attributes()
                        .with_title(&caption)
                        .with_inner_size(session.window_size())
                        .with_fullscreen(
                            session
                                .settings
                                .fullscreen
                                .then_some(Fullscreen::Borderless(None)),
                        ),
                )
                .map_err(|e| e.to_string())?,
        );
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            #[cfg(target_os = "android")]
            backends: crate::android::graphics_backend(),
            ..Default::default()
        });
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .ok_or("No graphics adapter")?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("No surface configuration")?;
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(|f| !f.is_srgb())
        {
            config.format = format;
        }
        config.present_mode = if session.settings.vsync {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        let mut graphics = Graphics::new(&adapter, config.format).await?;
        match crate::kurenai::fatal_shadows::load() {
            Ok(captions) => graphics.fatal_shadows = captions,
            Err(message) => eprintln!("{message}"),
        }
        surface.configure(&graphics.gpu.device, &config);
        let panel = panel::Panel::new(&graphics.gpu.device, config.format, &window);
        Ok(Self {
            window,
            surface,
            config,
            scaled: None,
            graphics,
            adapter: adapter.get_info(),
            panel,
            fullscreen: session.settings.fullscreen,
            caption,
        })
    }

    fn resize(&mut self) {
        let size = self.window.inner_size();
        self.config.width = size.width.max(1);
        self.config.height = size.height.max(1);
        self.surface
            .configure(&self.graphics.gpu.device, &self.config);
    }

    fn present(&mut self, session: &mut Session) -> Result<()> {
        if session.benchmarks.running() {
            return self.benchmark(session);
        }
        let start = Instant::now();
        let mut time = CpuFrame::default();
        session.advance_timed(&mut time)?;
        session.crash_frame();
        time.simulation = (ms(start) - time.rewind).max(0.);
        let caption = session.caption();
        if caption != self.caption {
            self.window.set_title(&caption);
            self.caption = caption;
        }
        if self.fullscreen != session.settings.fullscreen {
            self.fullscreen = session.settings.fullscreen;
            self.window
                .set_fullscreen(self.fullscreen.then_some(Fullscreen::Borderless(None)));
        }
        let mode = if session.settings.vsync {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
            self.resize();
        }
        let wait = Instant::now();
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.resize();
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        time.draw.wait = ms(wait);
        let overlay = Instant::now();
        let output = self.panel.run(session, &self.window, &mut self.graphics);
        time.overlay = ms(overlay);
        let prepare = Instant::now();
        self.graphics
            .gpu
            .measure_frame(session.settings.show_performance);
        self.graphics.options = session.options();
        let alpha = session.motion.poses(
            &session.campaign,
            &session.settings,
            &mut self.graphics.poses,
        );
        session
            .wardrobe
            .update(&session.campaign, &session.settings)?;
        self.graphics.poses.dress(&session.wardrobe, alpha);
        self.graphics.artwork = session.artwork.active(&session.settings);
        self.graphics.poses.springs = session.springs.sample(
            &session.campaign,
            &session.settings,
            self.graphics.artwork.as_ref(),
            alpha,
        );
        let screen = [self.config.width, self.config.height];
        let gpu = &self.graphics.gpu;
        let resolution = session
            .settings
            .rendering()
            .graphics
            .render_size(screen, gpu.device.limits().max_texture_dimension_2d);
        crate::renderer::scale::Scaled::prepare(
            &mut self.scaled,
            &gpu.device,
            self.config.format,
            screen,
            resolution,
        );
        let image = self.scaled.as_ref().map_or(&frame.texture, |s| &s.texture);
        session.campaign.draw(&mut self.graphics, image)?;
        let profile = self.graphics.gpu.profile.as_ref().unwrap();
        let sample = profile.timer.as_ref().and_then(|timer| timer.latest);
        time.draw.submit = profile.submit_ms;
        time.prepare = (ms(prepare) - time.draw.submit).max(0.);
        let capture = std::mem::take(&mut session.capture).then(|| {
            self.graphics
                .gpu
                .capture_target([self.config.width, self.config.height])
        });
        if let Some(scaled) = &self.scaled {
            let gpu = &self.graphics.gpu;
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            for output in std::iter::once(&frame.texture).chain(capture.as_ref()) {
                scaled.present(
                    &gpu.device,
                    &mut encoder,
                    &output.create_view(&Default::default()),
                );
            }
            gpu.queue.submit([encoder.finish()]);
        } else if let Some(target) = &capture {
            let profile = self.graphics.gpu.profile.take();
            session.campaign.draw(&mut self.graphics, target)?;
            self.graphics.gpu.profile = profile;
        }
        let overlay = Instant::now();
        let gpu = &self.graphics.gpu;
        self.panel.paint(
            &self.window,
            &gpu.device,
            &gpu.queue,
            &frame.texture,
            capture.as_ref(),
            output,
        );
        time.overlay += ms(overlay);
        let wait = Instant::now();
        self.window.pre_present_notify();
        frame.present();
        time.draw.wait += ms(wait);
        session.performance.record_at(start, time, sample);
        #[cfg(target_os = "android")]
        crate::android::first_frame();
        if let Some(target) = capture {
            let path = crate::capture::screenshot_path("kurenai")?;
            crate::capture::read_image(&gpu.device, &gpu.queue, &target, &path)?;
        }
        Ok(())
    }
}

pub(in crate::window) struct Application {
    session: Session,
    view: Option<View>,
    pub(in crate::window) error: Option<String>,
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        #[cfg(target_os = "android")]
        crate::android::preparing_graphics(true);
        let view = pollster::block_on(View::new(events, &self.session));
        #[cfg(target_os = "android")]
        crate::android::preparing_graphics(false);
        match view {
            Ok(view) => {
                self.session.sample_counts = view.graphics.gpu.sample_counts().to_vec();
                self.session.reset_input();
                self.view = Some(view);
            }
            Err(e) => {
                self.error = Some(e);
                events.exit();
            }
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.session.silence_weather();
        self.session.benchmarks.interrupt("Cancelled on suspension");
        if self.session.multiplayer.client.is_some() {
            self.session
                .room_action(crate::window::multiplayer::Event::Leave);
        }
        self.view = None;
        self.session.reset_input();
    }
    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(view) = self.view.as_mut() else {
            return;
        };
        if view.window.id() != id {
            return;
        }
        let session = &mut self.session;
        let size = [view.config.width, view.config.height];
        if !session.benchmarks.active()
            && let WindowEvent::Touch(t) = &event
            && (view.panel.touch(session, t)
                || (t.phase == winit::event::TouchPhase::Started
                    && session.pointer(size, [t.location.x as f32, t.location.y as f32])))
        {
            return;
        }
        view.panel.event(&view.window, &event);
        let result = match event {
            #[cfg(target_os = "android")]
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.logical_key == winit::keyboard::NamedKey::BrowserBack
                || event.physical_key == KeyCode::BrowserBack =>
            {
                if event.state == ElementState::Pressed && !event.repeat {
                    session.system_back(events);
                }
                Ok(())
            }
            WindowEvent::RedrawRequested => {
                #[cfg(target_os = "android")]
                if crate::android::take_back() {
                    session.system_back(events);
                    if events.exiting() {
                        return;
                    }
                }
                view.present(session)
            }
            WindowEvent::Resized(new) => {
                if size != [new.width, new.height] {
                    session
                        .benchmarks
                        .interrupt("Cancelled because the window size changed");
                }
                view.resize();
                Ok(())
            }
            WindowEvent::CloseRequested => {
                events.exit();
                Ok(())
            }
            WindowEvent::Focused(focus) => {
                session.focused = focus;
                if !focus {
                    session
                        .benchmarks
                        .interrupt("Cancelled because the window lost focus");
                    session.control = false;
                }
                session.reset_input();
                Ok(())
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                session.control = modifiers.state().control_key();
                Ok(())
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return;
                };
                let pressed = event.state == ElementState::Pressed;
                session.key(key, pressed);
                Ok(())
            }
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Middle,
                state: ElementState::Pressed,
                ..
            } if session.focused && !session.menu_active() => {
                session.recenter_orbit();
                Ok(())
            }
            WindowEvent::MouseInput {
                button:
                    button @ (winit::event::MouseButton::Left | winit::event::MouseButton::Right),
                state,
                ..
            } => {
                if button == winit::event::MouseButton::Right {
                    session.mouse_button(state == ElementState::Pressed);
                }
                let picked = button == winit::event::MouseButton::Left
                    && state == ElementState::Pressed
                    && session
                        .cursor
                        .is_some_and(|p| session.pointer(size, [p.x as f32, p.y as f32]));
                session.debug.looking = !picked
                    && !session.menu_active()
                    && state == ElementState::Pressed
                    && (session.debug.camera.is_some() || session.debug.camera_actor.is_some());
                Ok(())
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(old) = session.cursor.replace(position)
                    && !session.menu_active()
                    && session.debug.looking
                {
                    let (dx, dy) = (position.x - old.x, position.y - old.y);
                    if let Some(camera) = &mut session.debug.camera {
                        camera.mouse_look(dx, dy, &session.settings.navigation);
                    } else if session.debug.camera_actor.is_some() {
                        session.orbit.mouse(dx, dy, &session.settings.navigation);
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(e) = result {
            self.error = Some(e);
            events.exit();
        } else if session.benchmarks.exit {
            events.exit();
        }
    }
    fn exiting(&mut self, events: &ActiveEventLoop) {
        // The clipboard worker must stop before winit releases the display.
        self.suspended(events);
    }

    fn device_event(
        &mut self,
        _: &ActiveEventLoop,
        _: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        if let winit::event::DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            self.session.mouse_motion(dx, dy);
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(view) = &self.view {
            view.window.request_redraw();
        }
    }
}

impl Application {
    pub(in crate::window) fn new(
        path: &std::path::Path,
        assets: Disc,
        launch: Launch,
    ) -> Result<Self> {
        let mut session = Session::new(assets, launch)?;
        session.connect_audio(path)?;
        Ok(Self {
            session,
            view: None,
            error: None,
        })
    }
    pub(super) fn intro(&mut self) {
        self.session.campaign.intro();
    }
    #[cfg(not(target_os = "android"))]
    pub(crate) fn window(&self) -> Option<&winit::window::Window> {
        self.view.as_ref().map(|view| view.window.as_ref())
    }

    pub(in crate::window) fn destination(&mut self) -> Option<Destination> {
        self.session.destination.take()
    }
    pub(in crate::window) fn switch_error(&mut self, error: String) {
        eprintln!("{error}");
        if self.session.panel.open {
            self.session.panel.notice = error;
        } else {
            self.session.notice = Some(error);
        }
        self.session.reset_input();
    }
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::window) fn check_title(&mut self) -> std::sync::Weak<Window> {
        let view = self.view.as_mut().expect("Kurenai window");
        let game = &mut self.session;
        game.controls.check_connection();
        // A switch performs the normal card check without the opening movie.
        let mut ports = Default::default();
        // An empty slot takes 209 fields. A successful load and its
        // full result notice reach the title on field 405.
        for _ in 0..405 {
            if game.campaign.at_title() {
                break;
            }
            game.campaign.tick(&mut ports, &mut || 0).unwrap();
        }
        assert!(game.campaign.at_title());
        view.present(game).unwrap();
        for (key, target) in [
            (KeyCode::ArrowRight, Destination::Taizen),
            (KeyCode::ArrowLeft, Destination::Darkness),
        ] {
            game.key(key, true);
            game.key(key, false);
            game.last = Instant::now() - Duration::from_millis(34);
            game.advance().unwrap();
            assert_eq!(game.destination.take(), Some(target));
        }
        game.key(KeyCode::F1, true);
        for &page in crate::settings::runtime::Runtime::Kurenai.pages() {
            game.panel.select_page(page);
            view.present(game).unwrap();
        }
        game.key(KeyCode::Escape, true);
        game.key(KeyCode::F6, true);
        assert!(game.launcher.is_some());
        view.present(game).unwrap();
        game.key(KeyCode::Escape, true);
        assert!(!game.menu_active() && game.campaign.at_title());
        std::sync::Arc::downgrade(&view.window)
    }

    pub(in crate::window) fn crash_report(&self) -> Result<Vec<u8>> {
        self.session.report()
    }
}
