//! Native window and 60 Hz pad sampling for Kurenai.
use super::{
    Launch, Players,
    campaign::{Campaign, Disc},
    graphics::Graphics,
};
use crate::{
    audio::output::{Pcm, PcmMode},
    controls::Controls,
    kurenai::save::Storage,
    settings::{Settings, Store},
    startup::Destination,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use tenchu_core::clock::GameClock;
use tenchu_kurenai::input::Pads;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

struct Session {
    campaign: Campaign,
    audio: Option<Pcm>,
    controls: Controls,
    pads: Pads,
    settings: Settings,
    store: Store,
    debug: crate::debug::Debug,
    destination: Option<Destination>,
    notice: Option<String>,
    clock: GameClock,
    last: Instant,
    focused: bool,
    paused: bool,
    capture: bool,
}

impl Session {
    fn new(assets: Disc, launch: Launch) -> Result<Self> {
        let store = Store::new()?;
        let settings = store.load()?;
        let campaign = Campaign::open(
            assets,
            Storage::new()?,
            launch.quick,
            launch.players != Players::Solo,
        )?;
        let audio = Pcm::new()
            .inspect_err(|e| eprintln!("Audio unavailable. {e}"))
            .ok();
        Ok(Self {
            campaign,
            audio,
            controls: Controls::kurenai(launch.players == Players::Keyboard),
            pads: Default::default(),
            settings,
            store,
            debug: Default::default(),
            destination: None,
            notice: None,
            clock: Default::default(),
            last: Instant::now(),
            focused: true,
            paused: false,
            capture: false,
        })
    }

    fn reset_input(&mut self) {
        self.controls.clear();
        self.pads = Pads::default();
        self.clock.discard_host_backlog();
        self.last = Instant::now();
    }

    fn retry(&mut self) -> Result<()> {
        self.campaign.retry()?;
        self.paused = false;
        self.reset_input();
        Ok(())
    }

    fn advance(&mut self) -> Result<()> {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last);
        self.last = now;
        self.controls.poll(self.focused);
        if let Some(pcm) = &mut self.audio {
            pcm.configure(
                if !self.focused || self.paused {
                    PcmMode::Paused
                } else {
                    PcmMode::Game
                },
                self.settings.volume,
            );
        }
        if !self.focused {
            return Ok(());
        }
        self.clock.elapse(elapsed.min(Duration::from_millis(250)));
        while self.clock.step_at_rate(60).is_some() {
            let samples = self.controls.kurenai_pads();
            if self.campaign.read(&mut self.pads, samples, self.paused) {
                self.paused = !self.paused;
                continue;
            }
            if self.campaign.at_title() && !self.paused {
                let pressed = self.pads.ports[0].menu_repeat;
                if pressed & tenchu_kurenai::input::LEFT != 0 {
                    self.destination = Some(Destination::Darkness);
                    break;
                }
                if pressed & tenchu_kurenai::input::RIGHT != 0 {
                    self.destination = Some(Destination::Gaisen);
                    break;
                }
            }
            if self.pads.ports[0].digital.pressed != 0 {
                self.notice = None;
            }
            if self.paused {
                continue;
            }
            // TIMER0_MODE=0x83. The source resets COUNT at frame entry.
            // Host elapsed HSync periods cannot reproduce the EE cycle trace.
            let start = Instant::now();
            let samples = self.campaign.tick(&mut self.pads.ports, &mut || {
                (start.elapsed().as_nanos() * 15734 / 1_000_000_000) as u16
            })?;
            let mut motors = [[0; 2]; 4];
            for (dst, port) in motors.iter_mut().zip(&self.pads.ports) {
                let [small, large] = port.vibration.motors;
                *dst = [
                    u16::from(large) * 257,
                    if small == 0 { 0 } else { u16::MAX },
                ];
            }
            self.controls.xbox_feedback(motors, [1.; 4]);
            if let Some(pcm) = &self.audio {
                pcm.write(&samples.map(|frame| frame.map(|s| f32::from(s) / 32768.)));
            }
        }
        Ok(())
    }

    fn caption(&self) -> String {
        let mut title = self.campaign.caption();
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
    graphics: Graphics,
    caption: String,
}

impl View {
    async fn new(events: &ActiveEventLoop, session: &Session) -> Result<Self> {
        let caption = session.caption();
        let window = Arc::new(
            events
                .create_window(
                    crate::app_icon::window_attributes()
                        .with_title(&caption)
                        .with_inner_size(if session.campaign.coop {
                            winit::dpi::LogicalSize::new(1280., 480.)
                        } else {
                            winit::dpi::LogicalSize::new(1024., 768.)
                        })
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
        let graphics = Graphics::new(&adapter, config.format).await?;
        surface.configure(&graphics.gpu.device, &config);
        Ok(Self {
            window,
            surface,
            config,
            graphics,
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
        session.advance()?;
        let caption = session.caption();
        if caption != self.caption {
            self.window.set_title(&caption);
            self.caption = caption;
        }
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.resize();
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        session.campaign.draw(&mut self.graphics, &frame.texture)?;
        self.window.pre_present_notify();
        frame.present();
        if std::mem::take(&mut session.capture) {
            let target = self
                .graphics
                .gpu
                .capture_target([self.config.width, self.config.height]);
            session.campaign.draw(&mut self.graphics, &target)?;
            let gpu = &self.graphics.gpu;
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
        match pollster::block_on(View::new(events, &self.session)) {
            Ok(view) => {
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
        let result = match event {
            WindowEvent::RedrawRequested => view.present(session),
            WindowEvent::Resized(_) => {
                view.resize();
                Ok(())
            }
            WindowEvent::CloseRequested => {
                events.exit();
                Ok(())
            }
            WindowEvent::Focused(focus) => {
                session.focused = focus;
                session.reset_input();
                Ok(())
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return;
                };
                let pressed = event.state == ElementState::Pressed;
                match (key, pressed) {
                    (KeyCode::Escape, true) => {
                        session.paused = !session.paused;
                        session.reset_input();
                    }
                    (KeyCode::F6, true) => {
                        if let Err(e) = session.retry() {
                            self.error = Some(e);
                            events.exit();
                        }
                    }
                    (KeyCode::F11, true) => view.window.set_fullscreen(
                        view.window
                            .fullscreen()
                            .is_none()
                            .then_some(Fullscreen::Borderless(None)),
                    ),
                    (KeyCode::F12, true) => session.capture = true,
                    _ => {
                        session.controls.key(key, pressed);
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(e) = result {
            self.error = Some(e);
            events.exit();
        }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(view) = &self.view {
            view.window.request_redraw();
        }
    }
}

impl Application {
    pub(in crate::window) fn new(assets: Disc, launch: Launch) -> Result<Self> {
        Ok(Self {
            session: Session::new(assets, launch)?,
            view: None,
            error: None,
        })
    }
    pub(in crate::window) fn destination(&mut self) -> Option<Destination> {
        self.session.destination.take()
    }
    pub(in crate::window) fn switch_error(&mut self, error: String) {
        eprintln!("{error}");
        self.session.notice = Some(error);
        self.session.reset_input();
    }
    pub(in crate::window) fn crash_report(&self) -> Result<Vec<u8>> {
        use crate::diagnostics;
        use serde_json::json;
        let s = &self.session;
        let mut report = diagnostics::report(&s.settings, &s.debug, &s.controls);
        report["engine"] = json!("tenchu-kurenai");
        report["disc"] = json!({"edition":"PS2 SLPS-25384","executable_sha256":tenchu_assets::kurenai::EXECUTABLE});
        report["game"] = s.campaign.diagnostic();
        report["runtime"] =
            json!({"paused":s.paused,"focused":s.focused,"audio_active":s.audio.is_some()});
        report["notes"][2] = json!("Positions use PS2 floating point world coordinates.");
        diagnostics::finish(report, &s.settings, s.store.path.parent())
    }
}
