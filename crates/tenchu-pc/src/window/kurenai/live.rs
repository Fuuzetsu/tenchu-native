//! Native window and 60 Hz pad sampling for Kurenai.
use super::graphics::Graphics;
use crate::{
    controls::Controls,
    kurenai::save::Storage,
    settings::{Settings, Store},
    source::DiscSource,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tenchu_assets::{Result, kurenai::player::Hero};
use tenchu_core::clock::GameClock;
use tenchu_kurenai::{
    Assets,
    game::{Exit, Screen},
    input::{Context, Pads, START},
    mission::Mission,
    player::Control,
    save::{Save, mission_number},
    world::World,
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

type Disc = Assets<DiscSource>;

struct Session {
    assets: Disc,
    save: Save,
    layout: u8,
    world: Box<World>,
    controls: Controls,
    pads: Pads,
    settings: Settings,
    clock: GameClock,
    last: Instant,
    focused: bool,
    paused: bool,
    capture: bool,
}

fn start(assets: &Disc, save: &Save, episode: u8, layout: u8) -> Result<Box<World>> {
    let hero = Hero::for_episode(episode).ok_or("Unknown Kurenai story episode")?;
    let loadout = save.loadout(hero);
    Ok(Box::new(loadout.load_world(
        assets,
        layout,
        Mission::new(episode.into(), 1),
        save,
    )?))
}

impl Session {
    fn new(assets: Disc, episode: u8, layout: u8) -> Result<Self> {
        let settings = Store::new()?.load()?;
        let save = Storage::new()?.load()?.unwrap_or_default();
        let world = start(&assets, &save, episode, layout)?;
        Ok(Self {
            assets,
            save,
            layout,
            world,
            controls: Controls::new(),
            pads: Default::default(),
            settings,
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
        self.world = start(
            &self.assets,
            &self.save,
            self.world.stage.episode,
            self.layout,
        )?;
        self.paused = false;
        self.reset_input();
        Ok(())
    }

    fn advance(&mut self) -> Result<()> {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last);
        self.last = now;
        self.controls.poll(self.focused);
        if !self.focused {
            return Ok(());
        }
        self.clock.elapse(elapsed.min(Duration::from_millis(250)));
        while self.clock.step_at_rate(60).is_some() {
            let w = &mut self.world;
            let g = &w.mission.game;
            let scene = w.mission.in_cutscene || g.cutscene_status & 0x31 != 0;
            let context = if scene || g.stage_read_status & 2 != 0 {
                None
            } else if self.paused {
                Some(Context::Paused)
            } else {
                Some(Context::Gameplay)
            };
            let pad = self.controls.kurenai_pad();
            self.pads.read([Some(pad), None], context, &w.data.tables);
            let port = &self.pads.ports[0];
            if matches!(g.screen, Screen::Leaving(_)) {
                continue;
            }
            if !scene && g.screen == Screen::Playing && port.digital.pressed & START != 0 {
                self.paused = !self.paused;
                continue;
            }
            if self.paused {
                continue;
            }
            let control = Control {
                pad: self.save.settings.controls(),
                ..Default::default()
            };
            // TIMER0_MODE=0x83. The source resets COUNT at frame entry.
            // Host elapsed HSync periods cannot reproduce the EE cycle trace.
            let start = Instant::now();
            w.tick(port, control, &mut || {
                (start.elapsed().as_nanos() * 15734 / 1_000_000_000) as u16
            })?;
        }
        Ok(())
    }

    fn caption(&self) -> String {
        let episode = self.world.stage.episode;
        let state = if self.paused {
            " · Paused"
        } else {
            match self.world.mission.game.screen {
                Screen::Playing => "",
                Screen::GameOver | Screen::Leaving(Exit::GameOver) => " · Game over · F6 to retry",
                Screen::Continue => " · Continue? Circle / Cross",
                Screen::Leaving(Exit::ItemSelect) => " · F6 to retry",
                Screen::Leaving(Exit::Results) => " · Mission complete",
            }
        };
        format!(
            "Tenchu Native · Kurenai · Mission {} · Layout {}{state}",
            mission_number(episode),
            self.layout + 1
        )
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
                        .with_inner_size(winit::dpi::LogicalSize::new(1024., 768.))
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
        let graphics =
            Graphics::new(&adapter, config.format, &session.assets, &session.world).await?;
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
        self.graphics
            .draw(&session.assets, &session.world, &frame.texture)?;
        self.window.pre_present_notify();
        frame.present();
        if std::mem::take(&mut session.capture) {
            let target = self
                .graphics
                .gpu
                .capture_target([self.config.width, self.config.height]);
            self.graphics
                .draw(&session.assets, &session.world, &target)?;
            let gpu = &self.graphics.gpu;
            let path = crate::capture::screenshot_path("kurenai")?;
            crate::capture::read_image(&gpu.device, &gpu.queue, &target, &path)?;
        }
        Ok(())
    }
}

struct Application {
    session: Session,
    view: Option<View>,
    error: Option<String>,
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

pub(super) fn run(assets: Disc, episode: u8, layout: u8) -> Result<()> {
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    let mut app = Application {
        session: Session::new(assets, episode, layout)?,
        view: None,
        error: None,
    };
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}
