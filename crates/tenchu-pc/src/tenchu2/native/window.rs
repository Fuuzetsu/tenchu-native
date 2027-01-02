use super::{
    campaign::{Action, Content, Playback},
    preferences,
    presentation::ContentDrawing,
    transport::{Input as PlaybackInput, Transport},
};
use crate::{
    audio::output::{Command, Output},
    controls::Controls,
    performance::{CpuFrame, Performance},
    renderer::Renderer,
    settings::{Graphics, Settings, Store},
    source::DiscSource,
    startup::Destination,
    window::tenchu2_network::{Network, RoomFrame},
};
use std::{path::PathBuf, sync::Arc, time::Instant};
use tenchu_assets::Result;

mod benchmark;
mod rewind;
mod state;

use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

struct View {
    window: Arc<Window>,
    adapter: wgpu::AdapterInfo,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    drawing: ContentDrawing,
    generation: u64,
    graphics: Graphics,
    context: egui::Context,
    state: egui_winit::State,
    overlay: egui_wgpu::Renderer,
    free: Vec<egui::TextureId>,
    performance: Performance,
    touch: crate::touch::Overlay,
    switch_games: bool,
}

impl View {
    async fn new(
        window: Arc<Window>,
        session: &Playback<DiscSource>,
        graphics: &Graphics,
        switch_games: bool,
    ) -> Result<Self> {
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
        config.present_mode = wgpu::PresentMode::AutoVsync;
        let mut renderer = Renderer::new(
            &adapter,
            config.format,
            [config.width, config.height],
            session.vram(),
        )
        .await?;
        renderer.configure(graphics);
        let drawing = ContentDrawing::new(&session.content, graphics, &mut renderer)?;
        surface.configure(&renderer.device, &config);
        let context = egui::Context::default();
        crate::fonts::install(&context);
        let state = egui_winit::State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        let mut overlay = egui_wgpu::Renderer::new(&renderer.device, config.format, None, 1, false);
        crate::frontend::gpu::register(&mut overlay, config.format);
        Ok(Self {
            window,
            adapter: adapter.get_info(),
            surface,
            config,
            renderer,
            drawing,
            generation: session.generation,
            graphics: graphics.clone(),
            context,
            state,
            overlay,
            free: Vec::new(),
            performance: Default::default(),
            touch: Default::default(),
            switch_games,
        })
    }

    fn acquire(&mut self) -> Result<Option<wgpu::SurfaceTexture>> {
        match self.surface.get_current_texture() {
            Ok(frame) => Ok(Some(frame)),
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.renderer.device, &self.config);
                Ok(None)
            }
            Err(wgpu::SurfaceError::Timeout) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn prepare_overlay(&mut self, output: egui::FullOutput) -> Vec<egui::ClippedPrimitive> {
        self.state
            .handle_platform_output(&self.window, output.platform_output);
        let jobs = self
            .context
            .tessellate(output.shapes, output.pixels_per_point);
        self.renderer.update_overlay_textures(
            &mut self.overlay,
            &mut self.free,
            output.textures_delta,
        );
        jobs
    }

    fn draw(
        &mut self,
        session: &mut Playback<DiscSource>,
        menu: &mut preferences::Menu,
        state: &mut preferences::State<'_>,
        error: Option<&str>,
        fps: f32,
        timing: &mut CpuFrame,
    ) -> Result<preferences::Action> {
        let phase = Instant::now();
        let Some(frame) = self.acquire()? else {
            return Ok(preferences::Action::default());
        };
        timing.draw.wait += phase.elapsed().as_secs_f32() * 1000.0;
        let screenshot = std::mem::take(&mut menu.screenshot);
        let phase = Instant::now();
        let target = frame.texture.create_view(&Default::default());
        self.drawing
            .draw(&session.content, &target, &mut self.renderer)?;
        timing.draw.submit += phase.elapsed().as_secs_f32() * 1000.0;
        let phase = Instant::now();
        menu.sync_campaign(session);
        let mut action = preferences::Action::default();
        let input = self.state.take_egui_input(&self.window);
        #[cfg(target_os = "android")]
        let (input, edited) = crate::android::text_input(&self.context, input);
        let output = self.context.run(input, |ctx| {
            menu.title_tools(ctx, matches!(session.content, Content::Title(_)), false);
            self.drawing.paint(&session.content, ctx);
            if !menu.panel.open && !menu.modal_open() {
                session.action = session
                    .controls(ctx, state.settings.menu_buttons(), self.switch_games)
                    .or(session.action);
                session.content.inspect(
                    ctx,
                    &session.run,
                    &mut menu.diagnostics,
                    state.paused,
                    error,
                    menu.tools.debug.photo_mode,
                );
            }
            menu.cutscene_controls(ctx, session.content.cutscene());
            if !menu.panel.open && !menu.modal_open() {
                session.death_controls(ctx, menu.tools.debug.photo_mode);
            }
            if state.settings.show_performance && !menu.tools.debug.photo_mode {
                self.performance.show(
                    ctx,
                    &mut state.settings.show_performance,
                    menu.panel.open,
                    self.renderer.timings.is_some(),
                    false,
                );
            }
            action = menu.show(ctx, state);
            #[cfg(not(target_os = "android"))]
            {
                action.randomizer = menu.show_randomizer(ctx, session);
            }
            let mode = if menu.panel.open
                || menu.modal_open()
                || menu.diagnostics
                || !matches!(session.content, Content::Gameplay(_))
            {
                crate::touch::Mode::Menus
            } else if menu.tools.debug.camera.is_some() {
                crate::touch::Mode::FreeCamera
            } else if *state.paused {
                crate::touch::Mode::Paused
            } else {
                crate::touch::Mode::Gameplay
            };
            if menu.panel.touch_controls {
                self.touch.suspend();
            } else {
                self.touch
                    .layout(ctx.screen_rect(), state.settings.touch, mode, false, false);
            }
            state.controls.touch(self.touch.sample());
            self.touch.paint(ctx, state.settings.touch);
            if state.settings.show_fps && !menu.tools.debug.photo_mode {
                egui::Area::new("native-fps".into())
                    .anchor(egui::Align2::RIGHT_TOP, [-12.0, 12.0])
                    .show(ctx, |ui| {
                        ui.label(format!("{fps:.0} FPS"));
                    });
            }
        });
        let pixels_per_point = output.pixels_per_point;
        #[cfg(target_os = "android")]
        let output = crate::android::text_output(&self.context, output, edited);
        let jobs = self.prepare_overlay(output);
        timing.overlay += phase.elapsed().as_secs_f32() * 1000.0;
        let phase = Instant::now();
        self.renderer.draw_overlay(
            &target,
            &mut self.overlay,
            &jobs,
            &egui_wgpu::ScreenDescriptor {
                size_in_pixels: [self.config.width, self.config.height],
                pixels_per_point,
            },
        );
        if screenshot {
            let result = (|| {
                let path = crate::capture::screenshot_path(&format!(
                    "tenchu2-{}-{}",
                    session.run.sequence,
                    session.content.tick()
                ))?;
                crate::capture::render_to_png(
                    &mut self.renderer,
                    [self.config.width, self.config.height],
                    self.config.format,
                    &path,
                    |renderer, target| {
                        self.drawing.draw(&session.content, target, renderer)?;
                        renderer.draw_overlay(
                            target,
                            &mut self.overlay,
                            &jobs,
                            &egui_wgpu::ScreenDescriptor {
                                size_in_pixels: [self.config.width, self.config.height],
                                pixels_per_point,
                            },
                        );
                        Ok(())
                    },
                )
            })();
            menu.screenshot_result(result);
        }
        timing.draw.submit += phase.elapsed().as_secs_f32() * 1000.0;
        let phase = Instant::now();
        self.window.pre_present_notify();
        frame.present();
        #[cfg(target_os = "android")]
        crate::android::first_frame();
        timing.draw.wait += phase.elapsed().as_secs_f32() * 1000.0;
        Ok(action)
    }
}

pub(crate) struct Application {
    path: Option<PathBuf>,
    network: Option<Box<Network>>,
    pub(crate) destination: Option<Destination>,
    session: Playback<DiscSource>,
    settings: Settings,
    store: Store,
    view: Option<View>,
    controls: Controls,
    audio: Option<Output>,
    transport: Transport,
    rewind: super::rewind::Rewind,
    last: Instant,
    paused: bool,
    focused: bool,
    menu: preferences::Menu,
    presets: crate::settings::library::Manager,
    fps: f32,
    fps_time: f32,
    fps_frames: u32,
    pub(crate) error: Option<String>,
    quit: bool,
    gallery: Option<super::models::Gallery>,
    gallery_error: Option<String>,
    report_save: crate::diagnostics::Save,
}

impl Application {
    fn switch_combat_style(&mut self) -> Result<String> {
        if self.rewind.active || self.rewind.preview || self.session.randomized().is_some() {
            return Err(
                "Combat style switching is unavailable in rewind preview and randomized runs."
                    .into(),
            );
        }
        let Content::Gameplay(session) = &mut self.session.content else {
            return Err("Combat style switching requires an active mission.".into());
        };
        if self.gallery.is_none() {
            self.gallery = Some(super::models::Gallery::remembered(
                &self.settings.model_directory,
            )?);
        }
        let gallery = self.gallery.as_mut().unwrap();
        let message = session.switch_combat_style(
            &mut self.settings,
            &mut gallery.game,
            &gallery.library,
            &gallery.bodies,
        )?;
        self.menu.actor_assets_changed = true;
        if let Err(error) = self.store.write(&self.settings) {
            return Ok(format!("{message} · could not save preference: {error}"));
        }
        Ok(message)
    }

    fn toggle_randomizer(&mut self) -> Result<()> {
        let saved = crate::storage::UserFile::LastDisc.path()?;
        let gaisen = crate::startup::remembered_path(&saved).filter(|p| p.exists());
        self.menu
            .toggle_randomizer(&mut self.session, gaisen.as_deref())?;
        self.controls.clear();
        self.controls.close_editor();
        self.transport.discard_backlog();
        self.last = Instant::now();
        Ok(())
    }

    fn configure_gameplay(&mut self) -> Result<()> {
        use tenchu_core::game::sheathing::UnarmedStyle;
        if let Content::Gameplay(session) = &mut self.session.content {
            let sheathing = self.settings.sheathing_for(session.assets.hero);
            if sheathing.unarmed_style == UnarmedStyle::Onikage && session.needs_unarmed(sheathing)
            {
                let mut load = || {
                    let saved = crate::storage::UserFile::LastDisc.path()?;
                    let path = crate::startup::remembered_path(&saved)
                    .ok_or("Open Gaisen once with play to connect its disc for Onikage attacks. Tatsumaru uses the current T2 disc.")?;
                    let assets = crate::startup::open(&path)?;
                    session.configure_onikage(&assets, sheathing)
                };
                if let Err(error) = load() {
                    self.settings.sheathing.unarmed = false;
                    self.store.write(&self.settings)?;
                    self.menu.panel.notice = error;
                }
            }
        }
        self.session.configure(&self.settings)
    }

    fn step(&mut self) -> Result<()> {
        if self.report_save.active() {
            return Ok(());
        }
        self.rewind.resume()?;
        self.controls.stop_rumble();
        self.configure_gameplay()?;
        let buttons = self.menu.tools.input(
            &mut self.session.content,
            &mut self.controls,
            &self.settings,
            self.focused && !self.menu.panel.open && !self.menu.modal_open(),
        );
        let mut view = self
            .view
            .as_mut()
            .filter(|v| v.generation == self.session.generation && !self.menu.actor_assets_changed);
        let graphics = self.settings.rendering().graphics.clone();
        self.transport.weather = graphics.weather.mode;
        let update = self.transport.frame_step(
            &mut self.session,
            buttons,
            self.audio.as_ref(),
            |playback, observed| {
                self.rewind.observed(playback, observed, &self.menu.tools);
                if !observed.replaced
                    && let Some(view) = &mut view
                {
                    view.drawing.tick(&playback.content, &graphics)?;
                    if let Some(error) = self.rewind.record(
                        playback,
                        &view.drawing,
                        &mut self.settings,
                        &self.menu.tools,
                    ) {
                        self.menu.notice(error);
                    }
                }
                Ok(())
            },
        )?;
        self.menu.tools.sync_remembered(
            &self.session.content,
            self.session.generation,
            self.settings.experiment,
        );
        self.quit |= update.quit;
        if update.settings {
            self.menu.panel.open = true;
            self.controls.clear();
        }
        if update.changed {
            self.last = Instant::now();
        }
        Ok(())
    }

    fn open_room(&mut self) -> Result<()> {
        let Some(path) = self.path.as_ref() else {
            return Err("Open Tenchu 2 through Play to start a multiplayer room.".into());
        };
        let gaisen = Destination::Gaisen.registered().filter(|p| p.exists());
        self.network = Some(Network::new(
            path.clone(),
            gaisen,
            &self.session,
            &self.settings,
        )?);
        self.menu.panel.open = false;
        self.controls.clear();
        if let Some(view) = &mut self.view {
            view.touch.clear();
        }
        if let Some(audio) = &self.audio {
            audio.send(Command::Pause {
                paused: true,
                music_while_paused: false,
            });
        }
        Ok(())
    }

    fn redraw_room(&mut self) -> Result<()> {
        let Some(view) = &mut self.view else {
            return Ok(());
        };
        let Some(surface) = view.acquire()? else {
            return Ok(());
        };
        let online = self.network.as_mut().unwrap();
        let mut frame = RoomFrame {
            settings: &mut self.settings,
            store: &self.store,
            graphics: &view.graphics,
            controls: &mut self.controls,
            touch: &mut view.touch,
            focused: self.focused,
            output: self.audio.as_ref(),
        };
        online.advance(&mut view.renderer, &mut frame)?;
        let input = view.state.take_egui_input(&view.window);
        #[cfg(target_os = "android")]
        let (input, edited) = crate::android::text_input(&view.context, input);
        let output = view.context.run(input, |ctx| {
            online.show(ctx, || view.state.clipboard_text(), &mut frame);
        });
        #[cfg(target_os = "android")]
        let output = crate::android::text_output(&view.context, output, edited);
        let target = surface.texture.create_view(&Default::default());
        online.draw(&mut view.renderer, &target)?;
        let pixels_per_point = output.pixels_per_point;
        let jobs = view.prepare_overlay(output);
        view.renderer.draw_overlay(
            &target,
            &mut view.overlay,
            &jobs,
            &egui_wgpu::ScreenDescriptor {
                size_in_pixels: [view.config.width, view.config.height],
                pixels_per_point,
            },
        );
        view.window.pre_present_notify();
        surface.present();
        if !online.active() {
            self.network = None;
            view.generation = u64::MAX;
            self.transport
                .restored(&mut self.session, self.audio.as_ref());
            self.last = Instant::now();
        }
        Ok(())
    }

    fn redraw(&mut self) -> Result<()> {
        super::diagnostics::crash_frame(
            &self.session,
            &self.transport,
            &self.settings,
            &self.store.path,
            self.paused,
            self.menu.panel.open,
            || {
                self.view.as_ref().map(|v| {
                    crate::diagnostics::renderer(&v.adapter, &v.window, &v.config, &v.renderer)
                })
            },
        );
        if self.network.is_some() {
            return self.redraw_room();
        }
        if let Some(result) = self.report_save.poll() {
            match result {
                Ok(Some(notice)) => self.menu.panel.notice = notice,
                Ok(None) => {}
                Err(error) => {
                    self.menu.panel.notice = format!("Could not save diagnostic report: {error}")
                }
            }
            self.controls.clear();
            self.transport.discard_backlog();
            self.last = Instant::now();
        }
        if self.benchmark_redraw()? {
            return Ok(());
        }
        let now = Instant::now();
        let elapsed = now.duration_since(self.last);
        self.last = now;
        let polled = self.controls.poll(self.focused);
        if polled.disconnected {
            self.paused = true;
        }
        self.menu
            .controller(polled.menu_pressed, self.settings.menu_buttons());
        if !self.menu.panel.open
            && !self.menu.modal_open()
            && self
                .session
                .controller_pause(polled.menu_pressed, self.settings.menu_buttons())
        {
            self.paused = !self.paused;
        }
        if !self.paused && self.rewind.preview {
            self.rewind.resume()?;
        }
        if !self.report_save.active() {
            self.advance_rewind(elapsed);
        }
        let paused = self.report_save.active()
            || self.paused
            || !self.focused && self.settings.pause_on_defocus
            || self.error.is_some()
            || self.menu.modal_open()
            || self.menu.panel.open && self.settings.pause_in_menu
            || self.menu.panel.combat_sounds.open
            || self.controls.editor.open
            || self.presets.open;
        if !self.rewind.preview {
            self.configure_gameplay()?;
        }
        if self.controls.take_style_switch()
            && !paused
            && self.focused
            && !self.menu.panel.open
            && !self.menu.modal_open()
            && self.menu.tools.debug.camera.is_none()
        {
            let notice = self.switch_combat_style().unwrap_or_else(|error| error);
            self.menu.notice(notice);
        }
        let input = PlaybackInput {
            buttons: if self.rewind.preview {
                0
            } else {
                self.menu.tools.input(
                    &mut self.session.content,
                    &mut self.controls,
                    &self.settings,
                    self.focused && !self.menu.panel.open && !self.menu.modal_open(),
                )
            },
            cutscene_speed: self.settings.cutscene_speed,
            simulation_speed: self.menu.tools.debug.speed,
            fast_forward: self.controls.held(KeyCode::Backspace) || self.menu.fast_forward,
            paused,
        };
        if self.path.is_some() && matches!(self.session.content, Content::Title(_)) {
            let target = match self.session.action {
                Some(Action::Quit) => Some(Destination::Gaisen),
                action => action.and_then(Action::other_game).or_else(|| {
                    (input.buttons & 0xa0 != 0)
                        .then(|| Destination::Tenchu2.adjacent(input.buttons & 0x20 != 0))
                }),
            };
            if target.is_some() {
                self.session.action = None;
                self.controls.clear();
                self.destination = target;
                return Ok(());
            }
        }
        self.session
            .content
            .interpolate(self.settings.rendering().graphics.interpolation)?;
        let mut view = self
            .view
            .as_mut()
            .filter(|v| v.generation == self.session.generation && !self.menu.actor_assets_changed);
        let graphics = self.settings.rendering().graphics.clone();
        self.transport.weather = graphics.weather.mode;
        let feedback_enabled = self.focused
            && !input.paused
            && !input.pacing(&self.session.content).1
            && self.settings.frontend.rumble;
        let update = if self.rewind.preview {
            self.transport
                .preview(&mut self.session, self.audio.as_ref());
            super::transport::Update::default()
        } else {
            self.transport.advance(
                &mut self.session,
                elapsed,
                input,
                self.audio.as_ref(),
                |playback, observed| {
                    let content = &playback.content;
                    self.rewind.observed(playback, observed, &self.menu.tools);
                    self.controls.native_feedback(
                        content.feedback(),
                        feedback_enabled,
                        &self.settings.vibration,
                    );
                    if !observed.replaced
                        && let Some(view) = &mut view
                    {
                        view.drawing.tick(content, &graphics)?;
                        if let Some(error) = self.rewind.record(
                            playback,
                            &view.drawing,
                            &mut self.settings,
                            &self.menu.tools,
                        ) {
                            self.menu.notice(error);
                        }
                    }
                    Ok(())
                },
            )?
        };
        self.controls.native_feedback(
            self.session.content.feedback(),
            feedback_enabled && !self.session.death.frozen(),
            &self.settings.vibration,
        );
        self.menu.tools.sync_remembered(
            &self.session.content,
            self.session.generation,
            self.settings.experiment,
        );
        self.quit |= update.quit;
        if update.settings {
            self.menu.panel.open = true;
            self.controls.clear();
        }
        if update.changed {
            self.last = Instant::now();
        }
        if let Some(audio) = &self.audio {
            audio.send(Command::Pause {
                paused: paused || self.session.death.frozen(),
                music_while_paused: self.settings.music_while_paused
                    && !self.rewind.preview
                    && !self.session.content.cutscene(),
            });
        }
        self.fps_time += elapsed.as_secs_f32();
        self.fps_frames += 1;
        if self.fps_time >= 0.5 {
            self.fps = self.fps_frames as f32 / self.fps_time;
            self.fps_frames = 0;
            self.fps_time = 0.0;
        }
        let rewind_cpu = std::mem::take(&mut self.rewind.cpu).as_secs_f32() * 1000.0;
        let mut timing = CpuFrame {
            simulation: (now.elapsed().as_secs_f32() * 1000.0 - rewind_cpu).max(0.0),
            rewind: rewind_cpu,
            ..Default::default()
        };
        let prepare = Instant::now();
        self.menu.tools.advance(
            &mut self.controls,
            elapsed.as_secs_f32(),
            self.focused && !self.menu.panel.open && !self.menu.modal_open(),
            &self.settings.navigation,
        );
        let randomized = self.session.randomized().is_some();
        let wants_models = !randomized
            && ((self.menu.panel.open && self.menu.panel.page.uses_models())
                || self
                    .settings
                    .combat_styles
                    .iter()
                    .flatten()
                    .any(|id| !id.is_empty())
                || !self
                    .session
                    .content
                    .current_model(self.session.run.hero, &self.settings));
        if wants_models && self.gallery.is_none() && self.gallery_error.is_none() {
            match super::models::Gallery::remembered(&self.settings.model_directory) {
                Ok(mut gallery) => {
                    if self
                        .session
                        .content
                        .current_model(self.session.run.hero, &self.settings)
                        && let Some(pack) = self.session.content.embedded_bodies()
                    {
                        gallery.bodies = pack;
                    }
                    self.gallery = Some(gallery);
                }
                Err(error) => {
                    self.menu.panel.notice = error.clone();
                    self.gallery_error = Some(error);
                }
            }
        }
        let mut models_changed = std::mem::take(&mut self.menu.actor_assets_changed);
        if randomized {
            let bodies = self
                .gallery
                .as_ref()
                .map_or_else(Arc::default, |g| g.bodies.clone());
            models_changed |= self.session.randomizer_models(&self.settings, &bodies)?;
        }
        if let (Content::Gameplay(session), Some(gallery)) =
            (&mut self.session.content, &mut self.gallery)
            && !randomized
        {
            match session.models.sync(
                &mut session.world,
                &mut session.assets,
                &mut gallery.game,
                &gallery.library,
                &gallery.bodies,
                &self.settings,
            ) {
                Ok(changed) => {
                    models_changed |= changed;
                    if changed {
                        session.reset_interpolation()?;
                    }
                }
                Err(error) => self.menu.panel.notice = error,
            }
        }
        if let (Content::Story { story, .. }, Some(gallery)) =
            (&mut self.session.content, &self.gallery)
            && !randomized
        {
            match story.models.sync(
                &story.resources,
                self.session.run.hero,
                &gallery.library,
                &gallery.bodies,
                &self.settings,
            ) {
                Ok(changed) => models_changed |= changed,
                Err(error) => self.menu.panel.notice = error,
            }
        }
        let mut save_diagnostics = false;
        let mut export_unarmed = false;
        let mut state_action = None;
        let mut rewind_action = None;
        let mut open_randomizer = false;
        let mut multiplayer = false;
        #[cfg(not(target_os = "android"))]
        let mut randomizer_action = None;
        let mut campaign_action = None;
        let previous = self.settings.clone();
        let graphics = preferences::graphics(&self.settings);
        if let Some(view) = &mut self.view {
            view.renderer.profiling = self.settings.show_performance;
            if view.window.fullscreen().is_some() != self.settings.fullscreen {
                view.window.set_fullscreen(
                    self.settings
                        .fullscreen
                        .then_some(winit::window::Fullscreen::Borderless(None)),
                );
            }
            let present_mode = if self.settings.vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            };
            if view.config.present_mode != present_mode {
                view.config.present_mode = present_mode;
                view.surface.configure(&view.renderer.device, &view.config);
            }
            if view.generation != self.session.generation
                || view.graphics != graphics
                || models_changed
            {
                view.renderer.configure(&graphics);
                let same_scene = view.generation == self.session.generation;
                if !same_scene
                    || crate::visuals::models::Options::from(&view.graphics)
                        != crate::visuals::models::Options::from(&graphics)
                    || (models_changed
                        && !view.drawing.refresh_models(
                            &self.session.content,
                            &graphics,
                            &mut view.renderer,
                        )?)
                {
                    view.drawing.replace(
                        &self.session.content,
                        self.session.vram(),
                        &graphics,
                        &mut view.renderer,
                        same_scene,
                    )?;
                }
                view.generation = self.session.generation;
                view.graphics.clone_from(&graphics);
                self.last = Instant::now();
            }
            view.drawing.interpolate(if graphics.interpolation {
                self.transport.interpolation(&self.session, input)
            } else {
                1.0
            });
            self.menu.tools.update_camera(
                &self.session.content,
                &mut view.drawing,
                &self.settings.navigation,
                elapsed.as_secs_f32(),
                &mut view.renderer,
            );
            view.drawing.update(
                &self.session.content,
                &mut view.renderer,
                &self.menu.tools.debug,
                &self.settings,
            )?;
            if let Some(error) = self.rewind.record(
                &self.session,
                &view.drawing,
                &mut self.settings,
                &self.menu.tools,
            ) {
                self.menu.notice(error);
            }
            self.rewind.sync(&mut self.menu.tools);
            let original_model = if let Content::Gameplay(session) = &self.session.content {
                session
                    .assets
                    .resources
                    .registry
                    .actor(session.world.actors[session.world.player].actor.kind)
                    .map(|a| format!("tenchu2-jp:{}", a.model))
            } else {
                None
            };
            let lights = view.drawing.light_count(&view.renderer.graphics().lighting);
            let rewind_cpu = std::mem::take(&mut self.rewind.cpu).as_secs_f32() * 1000.0;
            timing.rewind += rewind_cpu;
            timing.prepare = (prepare.elapsed().as_secs_f32() * 1000.0 - rewind_cpu).max(0.0);
            let panel_was_open = self.menu.panel.open;
            let action = view.draw(
                &mut self.session,
                &mut self.menu,
                &mut preferences::State {
                    settings: &mut self.settings,
                    paused: &mut self.paused,
                    controls: &mut self.controls,
                    presets: &mut self.presets,
                    lights,
                    samples: &view.renderer.sample_counts.clone(),
                    models: self
                        .gallery
                        .as_mut()
                        .map(|gallery| gallery.state(original_model)),
                },
                self.error.as_deref(),
                self.fps,
                &mut timing,
            )?;
            let prepare = Instant::now();
            if let Some(event) = action.combat_sound {
                self.menu
                    .panel
                    .combat_sounds
                    .apply(event, self.audio.as_ref());
                self.transport.discard_backlog();
                self.last = Instant::now();
            }
            if let Some(difficulty) = action.difficulty {
                self.session.set_difficulty(difficulty);
            }
            if let Some(enabled) = action.english_cinematics {
                self.menu
                    .notice(match self.session.set_english_cinematics(enabled) {
                    Ok(()) => {
                        "Cutscene language saved; applies to the next scene, movie or narration."
                            .into()
                    }
                    Err(error) => error,
                });
            }
            save_diagnostics = action.save_diagnostics;
            export_unarmed = action.export_unarmed;
            state_action = action.state;
            rewind_action = action.rewind;
            open_randomizer = action.open_randomizer;
            multiplayer = action.multiplayer;
            #[cfg(not(target_os = "android"))]
            {
                randomizer_action = action.randomizer;
            }
            campaign_action = action.campaign;
            if let Some(title) = action.switch_title {
                self.destination = Some(title);
            }
            if let Some(bodies) = action.models
                && let Some(gallery) = &mut self.gallery
            {
                gallery.bodies = bodies;
                gallery.picker.clear();
            }
            if let Some(request) = action.spawn {
                self.menu.apply_spawn(
                    &mut self.session,
                    request,
                    self.gallery.as_ref().map(|g| &g.library),
                );
            }
            if action.reload_artwork {
                match view.drawing.replace(
                    &self.session.content,
                    self.session.vram(),
                    &graphics,
                    &mut view.renderer,
                    true,
                ) {
                    Ok(()) => self.menu.panel.notice = "Artwork reloaded".into(),
                    Err(error) => self.menu.panel.notice = error,
                }
            }
            if action.clear_blood {
                view.drawing.clear_blood();
            }
            if let Some(seconds) = action.weather_preview {
                view.drawing
                    .seek_weather(seconds, &self.settings.graphics.weather);
            }
            if action.clear_weather || action.clear_footprints {
                view.drawing.clear_weather(!action.clear_weather);
            }
            self.menu.apply_tools(
                &mut self.session.content,
                [view.config.width, view.config.height],
            );
            self.menu.preview_audio(&self.session, self.audio.as_ref());
            let (_, accelerated) = input.pacing(&self.session.content);
            view.drawing.presentation_audio(
                &self.session.content,
                &graphics.weather,
                accelerated || self.rewind.preview,
                self.audio.as_ref(),
            )?;
            self.quit |= action.leave && self.path.is_none();
            timing.prepare += prepare.elapsed().as_secs_f32() * 1000.0;
            if action.step && self.error.is_none() {
                let phase = Instant::now();
                self.step()?;
                let rewind_cpu = std::mem::take(&mut self.rewind.cpu).as_secs_f32() * 1000.0;
                timing.rewind += rewind_cpu;
                timing.simulation += (phase.elapsed().as_secs_f32() * 1000.0 - rewind_cpu).max(0.0);
            }
            if action.select_mission || action.leave && self.path.is_some() {
                self.session.action = Some(Action::SelectMission);
                self.menu.panel.open = false;
                self.controls.clear();
                self.paused = false;
            }
            if !self.menu.panel.open
                && (panel_was_open || self.controls.editor.open || self.presets.open)
            {
                self.controls.close_editor();
                self.presets.open = false;
            }
        }
        if save_diagnostics || self.controls.take_report_request() {
            if let Err(error) = self.save_diagnostics(paused) {
                self.menu.panel.notice = error;
            }
            self.last = Instant::now();
        }
        if multiplayer && let Err(error) = self.open_room() {
            self.menu.notice(error);
        }
        if open_randomizer {
            self.toggle_randomizer()?;
        }
        if let Some(id) = campaign_action {
            match self.menu.select_campaign(&mut self.session, id) {
                Ok(()) => {
                    self.error = None;
                    self.rewind.clear();
                    self.controls.clear();
                    self.transport
                        .restored(&mut self.session, self.audio.as_ref());
                    self.paused = false;
                    self.last = Instant::now();
                }
                Err(error) => self.menu.panel.notice = error,
            }
        }
        #[cfg(not(target_os = "android"))]
        if let Some(event) = randomizer_action {
            if let Err(error) = self.menu.randomizer_action(&mut self.session, event) {
                self.menu.panel.notice = error;
            } else {
                self.error = None;
                self.rewind.clear();
                self.paused = false;
            }
            self.controls.clear();
            self.transport.discard_backlog();
            self.last = Instant::now();
        }
        if export_unarmed {
            self.menu.export_unarmed(
                &self.session,
                self.settings
                    .sheathing_for(self.session.run.hero)
                    .unarmed_style,
            );
            self.transport.discard_backlog();
            self.last = Instant::now();
        }
        if previous != self.settings {
            if let Some(audio) = &self.audio {
                audio.send(Command::Volume(self.settings.volume));
            }
            self.store.write(&self.settings)?;
        }
        if let Some(action) = rewind_action {
            self.rewind_action(action);
        }
        if let Some(save) = state_action {
            self.state_action(save);
        }
        timing.rewind += std::mem::take(&mut self.rewind.cpu).as_secs_f32() * 1000.0;
        if let Some(view) = &mut self.view {
            view.performance.record_at(
                now,
                timing,
                view.renderer.timings.as_ref().and_then(|t| t.latest),
            );
        }
        Ok(())
    }

    pub(crate) fn diagnostic_report(&self, suspended: bool) -> Result<Vec<u8>> {
        let mut report = super::diagnostics::report(
            &self.session,
            &self.transport,
            &self.menu,
            &self.settings,
            &self.controls,
        );
        report["runtime"]["paused"] = serde_json::json!(self.paused);
        report["runtime"]["suspended"] = serde_json::json!(suspended);
        report["runtime"]["focused"] = serde_json::json!(self.focused);
        report["runtime"]["error"] = serde_json::json!(self.error);
        report["runtime"]["audio_active"] = serde_json::json!(self.audio.is_some());
        if let Some(view) = &self.view {
            let mut renderer = crate::diagnostics::renderer(
                &view.adapter,
                &view.window,
                &view.config,
                &view.renderer,
            );
            renderer["lights"] =
                serde_json::json!(view.drawing.light_count(&view.graphics.lighting));
            renderer["fps"] = serde_json::json!(self.fps);
            report["runtime"]["performance"] = view.performance.diagnostic_snapshot();
            report["renderer"] = renderer;
            report["effective_graphics"] = serde_json::json!(view.renderer.graphics());
        }
        crate::diagnostics::finish(report, &self.settings, self.store.path.parent())
    }

    fn save_diagnostics(&mut self, suspended: bool) -> Result<()> {
        let bytes = self.diagnostic_report(suspended)?;
        self.report_save
            .start(super::diagnostics::filename(&self.session), bytes);
        self.controls.clear();
        self.transport.discard_backlog();
        Ok(())
    }

    fn fail(&mut self, error: String) {
        self.controls.stop_rumble();
        self.session.content.clear_feedback();
        eprintln!(
            "Native JP sequence {}, tick {}: {error}",
            self.session.run.sequence,
            self.session.content.tick()
        );
        self.error = Some(error);
        self.paused = true;
    }
}

impl Application {
    fn hotkey(&mut self, events: &ActiveEventLoop, code: KeyCode, consumed: bool) {
        match code {
            KeyCode::Backspace
                if !self.menu.panel.open
                    && !self.menu.modal_open()
                    && self.session.content.cutscene() =>
            {
                self.controls.key(code, true);
            }
            KeyCode::Escape
                if !self.menu.panel.open
                    && (self.menu.tools.debug.click_teleport
                        || self.menu.tools.debug.click_kill
                        || self.menu.tools.debug.teleport_armed
                        || self.menu.tools.debug.pick_actor_position) =>
            {
                self.menu.tools.debug.click_teleport = false;
                self.menu.tools.debug.click_kill = false;
                self.menu.tools.debug.teleport_armed = false;
                self.menu.tools.debug.pick_actor_position = false;
            }
            KeyCode::Escape
                if self.menu.panel.open || self.menu.diagnostics || self.menu.modal_open() =>
            {
                self.menu.back(&mut self.controls, &mut self.presets);
            }
            KeyCode::Escape
                if self.menu.tools.debug.camera.is_some()
                    || self.menu.tools.debug.camera_actor.is_some() =>
            {
                self.menu.tools.debug.return_camera();
                self.controls.clear();
            }
            KeyCode::Escape if self.session.back_menu() => self.controls.clear(),
            KeyCode::Escape
                if self.path.is_some() && !matches!(self.session.content, Content::Title(_)) =>
            {
                self.destination = Some(Destination::Tenchu2);
            }
            KeyCode::F6 if self.path.is_some() => {
                self.session.action = Some(Action::SelectMission);
                self.menu.panel.open = false;
                self.controls.clear();
                self.paused = false;
            }
            KeyCode::Escape | KeyCode::F6 => events.exit(),
            KeyCode::F7 => {
                if let Err(error) = self.toggle_randomizer() {
                    self.menu.panel.notice = error;
                }
            }
            KeyCode::F1 => {
                self.menu.benchmarks.ui.open = false;
                if let Some(editor) = &mut self.menu.randomizer {
                    editor.open = false;
                }
                self.menu.panel.open = !self.menu.panel.open;
                self.controls.clear();
            }
            KeyCode::F2 | KeyCode::F10 if !self.menu.panel.open => {
                let item = if code == KeyCode::F2 {
                    crate::settings::menu::Item::FreeCamera
                } else {
                    crate::settings::menu::Item::PhotoMode
                };
                if let Err(error) = self.menu.tools.change(item, 1) {
                    self.menu.panel.notice = error;
                }
                self.controls.clear();
            }
            KeyCode::F8 => {
                self.settings.retro = !self.settings.retro;
                if let Err(error) = self.store.write(&self.settings) {
                    self.fail(error);
                }
            }
            KeyCode::F9 => self.menu.request_screenshot(),
            KeyCode::F12
                if self.controls.held(KeyCode::ControlLeft)
                    || self.controls.held(KeyCode::ControlRight) =>
            {
                self.rewind_action(super::rewind::Action::Toggle);
            }
            KeyCode::F11 | KeyCode::F12 => self.state_action(code == KeyCode::F11),
            KeyCode::F3 => {
                if self.rewind.preview {
                    self.rewind_action(super::rewind::Action::Resume);
                } else {
                    self.paused = !self.paused;
                }
            }
            KeyCode::F4 if self.paused && self.error.is_none() => {
                if let Err(error) = self.step() {
                    self.fail(error);
                }
            }
            KeyCode::Enter if !self.menu.panel.open && !self.menu.modal_open() && !consumed => {
                self.session.confirm();
            }
            _ => {}
        }
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        let size: winit::dpi::Size = self
            .menu
            .benchmarks
            .ui
            .pending
            .as_ref()
            .and_then(|o| o.size)
            .map_or_else(
                || crate::window::GAME_WINDOW_SIZE.into(),
                |s| winit::dpi::PhysicalSize::new(s[0], s[1]).into(),
            );
        #[cfg(target_os = "android")]
        crate::android::preparing_graphics(true);
        let result = events
            .create_window(
                crate::app_icon::window_attributes()
                    .with_title(if self.path.is_some() {
                        "Tenchu Native — Tenchu 2 (Japan)"
                    } else {
                        "Tenchu 2 JP — native integration preview"
                    })
                    .with_inner_size(size),
            )
            .map_err(|e| e.to_string())
            .and_then(|window| {
                pollster::block_on(View::new(
                    Arc::new(window),
                    &self.session,
                    &preferences::graphics(&self.settings),
                    self.path.is_some(),
                ))
            });
        #[cfg(target_os = "android")]
        crate::android::preparing_graphics(false);
        match result {
            Ok(view) => {
                if let Some(audio) = &self.audio {
                    self.session.content.start_audio(audio);
                }
                self.view = Some(view);
                self.last = Instant::now();
            }
            Err(error) => {
                self.fail(error);
                events.exit();
            }
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.controls.clear();
        self.controls.stop_rumble();
        self.network = None;
        self.view = None;
        if let Some(output) = &self.audio {
            output.send(Command::Pause {
                paused: true,
                music_while_paused: false,
            });
        }
        self.transport.discard_backlog();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(view) = self.view.as_mut().filter(|v| v.window.id() == id) else {
            return;
        };
        if let WindowEvent::Touch(touch) = &event {
            let point = egui::pos2(touch.location.x as f32, touch.location.y as f32)
                / view.context.pixels_per_point();
            let (handled, action) = view.touch.event(touch.id, touch.phase, point);
            self.controls.touch(view.touch.sample());
            if handled {
                use crate::touch::Action;
                if let Some(action) = action {
                    let key = match action {
                        Action::Settings => KeyCode::F1,
                        Action::Pause => KeyCode::F3,
                        Action::Back => KeyCode::Escape,
                        Action::QuickMenu => KeyCode::F6,
                        Action::Recenter => return,
                    };
                    if let Some(room) = &mut self.network {
                        room.key(&mut self.controls, key, true);
                    } else {
                        self.hotkey(events, key, false);
                    }
                }
                return;
            }
        }
        if self.menu.benchmarks.event(&view.window, &event) {
            return;
        }
        if self.focused
            && let WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } = &event
            && !event.repeat
            && let PhysicalKey::Code(code) = event.physical_key
        {
            self.controls
                .observe_test_key(code, event.state == ElementState::Pressed);
        }
        let consumed = view.state.on_window_event(&view.window, &event).consumed;
        self.menu.tools.event(
            &event,
            self.focused
                && !self.menu.panel.open
                && !self.menu.diagnostics
                && !consumed
                && !view.context.is_pointer_over_area(),
            &self.settings.navigation,
        );
        match event {
            WindowEvent::CloseRequested => {
                self.controls.stop_rumble();
                events.exit();
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                view.config.width = size.width;
                view.config.height = size.height;
                view.renderer.resize([size.width, size.height]);
                view.surface.configure(&view.renderer.device, &view.config);
            }
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                if !focused {
                    view.touch.clear();
                    self.controls.clear();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let code = match event.physical_key {
                    PhysicalKey::Code(code) => code,
                    _ if event.logical_key
                        == winit::keyboard::Key::Named(winit::keyboard::NamedKey::BrowserBack) =>
                    {
                        KeyCode::Escape
                    }
                    _ => return,
                };
                let pressed = event.state == ElementState::Pressed;
                if let Some(room) = &mut self.network {
                    if !event.repeat {
                        room.key(&mut self.controls, code, pressed);
                    }
                    return;
                }
                if self.controls.editor.open {
                    if pressed {
                        self.controls.editor_key(code);
                    }
                    return;
                }
                if pressed && !event.repeat {
                    self.hotkey(events, code, consumed);
                }
                if !consumed && !self.menu.panel.open && !self.menu.modal_open() || !pressed {
                    self.controls.key(code, pressed);
                }
            }
            WindowEvent::RedrawRequested => {
                #[cfg(target_os = "android")]
                if crate::android::take_back()
                    && self.network.is_none()
                    && !self.controls.editor.open
                    && !self.menu.panel.open
                    && !self.menu.modal_open()
                    && matches!(self.session.content, Content::Title(_))
                {
                    events.exit();
                    return;
                }
                if let Err(error) = self.redraw() {
                    self.fail(error);
                }
                if self.quit {
                    events.exit();
                }
            }
            _ => {}
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.controls.stop_rumble();
        // Join egui's clipboard worker while winit still owns the Wayland display.
        self.view = None;
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(view) = &self.view {
            view.window.request_redraw();
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn run(session: Playback<DiscSource>, settings: Settings) -> Result<()> {
    run_options(session, settings, None)
}

#[cfg(not(target_os = "android"))]
pub(super) fn run_benchmark(
    session: Playback<DiscSource>,
    settings: Settings,
    options: crate::window::benchmark::Options,
) -> Result<()> {
    run_options(session, settings, Some(options))
}

#[cfg(not(target_os = "android"))]
fn run_options(
    session: Playback<DiscSource>,
    settings: Settings,
    benchmark: Option<crate::window::benchmark::Options>,
) -> Result<()> {
    let mut application = Application::new(session, settings, benchmark, None)?;
    let events = winit::event_loop::EventLoop::new().map_err(|e| e.to_string())?;
    crate::diagnostics::crash::run_app(
        &mut application,
        |app| {
            events.run_app(app).map_err(|e| e.to_string())?;
            app.error.clone().map_or(Ok(()), Err)
        },
        |app| app.diagnostic_report(false),
    )
}

impl Application {
    pub(crate) fn from_disc(
        path: PathBuf,
        disc: tenchu_assets::disc::Disc<DiscSource>,
        difficulty: tenchu_core::ai::Difficulty,
        quick: bool,
    ) -> Result<Self> {
        let save = Some(super::save::SaveFile::new()?);
        let level = match difficulty {
            tenchu_core::ai::Difficulty::Easy => 1,
            tenchu_core::ai::Difficulty::Normal => 2,
            tenchu_core::ai::Difficulty::Hard => 3,
        };
        let mut session = Playback::title(disc, level, 1, save)?;
        if quick {
            session.select_mission()?;
        }
        let settings = Store::new()?.load().unwrap_or_else(|error| {
            eprintln!("Settings: {error}. Using defaults.");
            Settings::default()
        });
        Self::new(session, settings, None, Some(path))
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn window(&self) -> Option<&winit::window::Window> {
        self.view.as_ref().map(|view| view.window.as_ref())
    }

    pub(crate) fn switch_error(&mut self, error: String) {
        self.menu.notice(error);
        self.menu.panel.open = true;
        self.last = Instant::now();
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn check_title(&mut self) {
        assert!(matches!(self.session.content, Content::Title(_)));
        assert!(self.view.is_some(), "{:?}", self.error);
        self.redraw().unwrap();
        self.controls.check_connection();
        self.check_held_movement();
        self.open_room().unwrap();
        self.redraw().unwrap();
        assert!(self.network.as_ref().is_some_and(|room| room.active()));
    }

    #[cfg(all(test, target_os = "linux"))]
    fn check_held_movement(&mut self) {
        use tenchu_core::tenchu2::input::{DOWN, UP};

        self.session.run.sequence = 1;
        self.session.load_current().unwrap();
        assert!(matches!(self.session.content, Content::Gameplay(_)));
        self.redraw().unwrap();

        let (pad, movement) = Controls::android_test_pad();
        let original = std::mem::replace(&mut self.controls, pad);
        let frame = |app: &mut Self, expected| {
            let before = app.session.content.tick();
            app.last = Instant::now() - std::time::Duration::from_millis(34);
            app.redraw().unwrap();
            assert!(app.session.content.tick() > before);
            assert_eq!(app.session.previous_buttons, expected);
        };
        for (hat, stick, expected) in [(-1., 0., UP), (1., 0., DOWN), (0., -1., UP)] {
            movement(hat, stick);
            for _ in 0..3 {
                frame(self, expected);
            }
            movement(0., 0.);
            frame(self, 0);
        }
        self.menu.panel.open = true;
        movement(1., 0.);
        self.redraw().unwrap();
        self.menu.back(&mut self.controls, &mut self.presets);
        frame(self, 0);
        movement(0., 0.);
        movement(1., 0.);
        frame(self, DOWN);
        self.controls = original;
    }

    fn new(
        session: Playback<DiscSource>,
        settings: Settings,
        benchmark: Option<crate::window::benchmark::Options>,
        path: Option<PathBuf>,
    ) -> Result<Self> {
        if benchmark.is_none() {
            crate::online::updates::UPDATES.start(settings.check_for_updates);
        }
        let audio = Output::new()
            .map_err(|error| eprintln!("Audio unavailable: {error}"))
            .ok();
        if let Some(audio) = &audio {
            audio.send(Command::Volume(settings.volume));
        }
        let mut menu = preferences::Menu::new(&settings);
        menu.benchmarks.ui.pending = benchmark;
        Ok(Self {
            path,
            destination: None,
            network: None,
            session,
            settings,
            store: Store::new()?,
            view: None,
            controls: Controls::new(crate::settings::runtime::Runtime::Tenchu2),
            audio,
            transport: Transport::default(),
            rewind: Default::default(),
            last: Instant::now(),
            paused: false,
            focused: true,
            menu,
            presets: crate::settings::library::Manager::new(
                crate::storage::UserFile::Presets.path()?,
            ),
            fps: 0.0,
            fps_time: 0.0,
            fps_frames: 0,
            error: None,
            quit: false,
            gallery: None,
            gallery_error: None,
            report_save: Default::default(),
        })
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC (Japan) and an isolated, empty startup profile"]
fn japanese_disc_alone_reopens_the_saved_campaign() -> Result<()> {
    use crate::startup::{open, remember};
    let select = |path: Option<&std::path::Path>| {
        crate::startup::select(path, None, false, |_, _| {
            panic!("Only one game is playable")
        })
    };
    use std::path::Path;
    use tenchu_core::ai::Difficulty;
    for key in [
        "TENCHU_LAST_DISC",
        "TENCHU_RFD_CONFIG",
        "TENCHU_T2_CONFIG",
        "TENCHU_LAUNCH_TITLE",
        "TENCHU_T2_SAVE",
    ] {
        let file = std::env::var_os(key).expect("Isolate all game preferences and progress");
        assert!(
            !Path::new(&file).exists(),
            "Expected an empty profile for {key}"
        );
    }
    let path = PathBuf::from(std::env::var_os("TENCHU2_DISC").unwrap());
    let (_, game) = select(Some(&path))?.ok_or("Missing Japanese Tenchu 2")?;
    assert_eq!(game.destination(), Destination::Tenchu2);
    assert_eq!(
        Destination::Tenchu2.registered(),
        None,
        "Selecting alone must leave settings untouched"
    );
    remember(&path, game.destination());
    drop(game);
    assert_eq!(Destination::Gaisen.registered(), None);
    assert_eq!(Destination::Darkness.registered(), None);
    assert!(
        open(&path).is_err(),
        "Gaisen-only modes must reject a T2 disc"
    );

    let save = super::save::SaveFile::new()?;
    let mut progress = save.load()?;
    progress.records[0][0].rank = 4;
    progress.tatsumaru_unlocked = true;
    save.write(&progress)?;
    for quick in [false, true] {
        let (previous, game) = select(None)?.ok_or("Missing remembered disc")?;
        assert_eq!(previous, std::path::absolute(&path).unwrap());
        let crate::startup::Game::Tenchu2(disc) = game else {
            panic!("Expected Tenchu 2")
        };
        let mut app = Application::from_disc(previous, disc, Difficulty::Normal, quick)?;
        assert!(app.session.run.progress.tatsumaru_unlocked);
        assert_eq!(app.session.run.progress.records[0][0].rank, 4);
        if quick {
            let Content::MissionSelection(selection) = &app.session.content else {
                panic!("Expected the mission selector")
            };
            assert!(!selection.state.all_unlocked);
        } else {
            assert!(matches!(app.session.content, Content::Title(_)));
            app.open_room()?;
            assert!(app.network.unwrap().active());
        }
    }
    assert_eq!(save.load()?.records[0][0].rank, 4);
    if let Some(europe) = std::env::var_os("TENCHU2_EU_DISC").filter(|p| !p.is_empty()) {
        let europe = crate::tenchu2::menu::connect(Path::new(&europe))?;
        assert_eq!(crate::tenchu2::menu::disc_path(), Some(europe.clone()));
        assert!(select(Some(&europe)).is_err());
        let (previous, game) = select(None)?.ok_or("Missing Japanese disc")?;
        assert_eq!(previous, std::path::absolute(path).unwrap());
        assert_eq!(game.destination(), Destination::Tenchu2);
    }
    Ok(())
}
