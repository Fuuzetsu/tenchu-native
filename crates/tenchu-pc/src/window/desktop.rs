//! The games share one native event loop. A title switch opens the
//! destination using its own disc and saves before closing the current view.
use super::*;
pub(super) use crate::startup::Destination;
use crate::tenchu2::native::window::Application as Tenchu2;

impl Startup {
    // winit allows one event loop per process. Reuse the chooser's loop
    // for the game window, including subsequent switches between games.
    pub(crate) fn take_events(&mut self) -> Result<EventLoop<()>> {
        self.events
            .take()
            .map_or_else(|| EventLoop::new().map_err(|e| e.to_string()), Ok)
    }
}

#[cfg(not(target_os = "android"))]
fn run_events(events: &mut EventLoop<()>, app: &mut impl ApplicationHandler) -> Result<()> {
    // The chooser exits its loop to hand control back to startup. Only
    // run_app_on_demand clears that exit request before dispatching again.
    use winit::platform::run_on_demand::EventLoopExtRunOnDemand;
    events.run_app_on_demand(app).map_err(|e| e.to_string())
}

impl Destination {
    pub(crate) fn connected(self) -> Result<Option<PathBuf>> {
        #[cfg(target_os = "android")]
        if let Some(path) = self
            .imported(crate::android::data_dir()?)
            .filter(|p| p.exists())
        {
            return Ok(Some(path));
        }
        let variable = match self {
            Self::Darkness => "TENCHU_RFD_DISC",
            Self::Kurenai => "TENCHU_KURENAI_DISC",
            Self::Taizen => "TENCHU_TAIZEN_DISC",
            Self::Gaisen => "TENCHU_DISC",
            Self::Tenchu2 => "TENCHU2_JP_DISC",
        };
        Ok(std::env::var_os(variable)
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(|| self.registered().filter(|p| p.exists())))
    }

    pub(super) fn disc(self) -> Result<Option<PathBuf>> {
        if let Some(path) = self.connected()? {
            return Ok(Some(path));
        }
        #[cfg(not(target_os = "android"))]
        return Ok(self.pick_disc());
        #[cfg(target_os = "android")]
        Err("Import this game's disc in the Android launcher first.".into())
    }
}

pub(crate) fn run_tenchu2(
    path: PathBuf,
    disc: tenchu_assets::disc::Disc<DiscSource>,
    difficulty: tenchu_core::ai::Difficulty,
    quick: bool,
    events: EventLoop<()>,
) -> Result<()> {
    let app = Tenchu2::from_disc(path.clone(), disc, difficulty, quick)?;
    crate::startup::remember(&path, Destination::Tenchu2);
    Current::Tenchu2(Box::new(app)).run(events)
}

pub(super) enum Current {
    Gaisen(Box<Application>),
    Tenchu2(Box<Tenchu2>),
    Darkness(Box<darkness::Application>),
    Kurenai(Box<kurenai::Application>),
    Taizen(Box<taizen::Application>),
}

impl Current {
    fn handler(&mut self) -> &mut dyn ApplicationHandler {
        match self {
            Self::Gaisen(app) => app.as_mut(),
            Self::Tenchu2(app) => app.as_mut(),
            Self::Darkness(app) => app.as_mut(),
            Self::Kurenai(app) => app.as_mut(),
            Self::Taizen(app) => app.as_mut(),
        }
    }
    #[cfg(not(target_os = "android"))]
    fn window(&self) -> Option<&Window> {
        match self {
            Self::Gaisen(app) => app.view.as_ref().map(|view| view.window.as_ref()),
            Self::Tenchu2(app) => app.window(),
            Self::Darkness(app) => app.window(),
            Self::Kurenai(app) => app.window(),
            Self::Taizen(app) => app.window(),
        }
    }

    fn switch(
        &mut self,
        events: &ActiveEventLoop,
        proxy: &winit::event_loop::EventLoopProxy<()>,
        target: Destination,
    ) -> Result<()> {
        let Some(path) = target.disc()? else {
            return Ok(());
        };
        let next = match target {
            Destination::Taizen => {
                let crate::startup::Game::Taizen(assets) = crate::startup::open_game(&path)? else {
                    return Err("Select Japanese Shinobi Taizen (ULJS-00018)".into());
                };
                Self::Taizen(Box::new(taizen::Application::at_title(assets)?))
            }
            Destination::Kurenai => {
                let crate::startup::Game::Kurenai(assets) = crate::startup::open_game(&path)?
                else {
                    return Err("Select Japanese Tenchu Kurenai (SLPS-25384)".into());
                };
                Self::Kurenai(Box::new(kurenai::Application::new(
                    &path,
                    *assets,
                    Default::default(),
                )?))
            }
            Destination::Darkness => {
                let app = crate::source::open_disc(&path)
                    .and_then(|disc| darkness::Application::new(path.clone(), disc, false, true))
                    .map_err(|error| format!("{}\n{error}", path.display()))?;
                Self::Darkness(Box::new(app))
            }
            Destination::Tenchu2 => {
                let crate::startup::Game::Tenchu2(disc) = crate::startup::open_game(&path)? else {
                    return Err("Select Japanese Tenchu 2 (SLPS-030.40)".into());
                };
                let app =
                    Tenchu2::from_disc(path.clone(), disc, Options::default().difficulty, false)?;
                Self::Tenchu2(Box::new(app))
            }
            Destination::Gaisen => {
                let assets = crate::startup::open(&path)?;
                let mut app = prepare(
                    assets,
                    Options::default(),
                    &path,
                    None,
                    None,
                    &mut Startup::default(),
                    true,
                )?;
                app.multiplayer.wake = Some(proxy.clone());
                Self::Gaisen(Box::new(app))
            }
        };
        crate::startup::remember(&path, target);
        #[cfg(not(target_os = "android"))]
        let previous = self.window().filter(|w| w.fullscreen().is_none()).map(|w| {
            (
                w.inner_size().to_logical::<f64>(w.scale_factor()),
                w.is_maximized(),
            )
        });
        self.handler().exiting(events);
        *self = next;
        self.handler().resumed(events);
        #[cfg(not(target_os = "android"))]
        if let Some((size, maximized)) = previous
            && let Some(window) = self.window()
            && window.fullscreen().is_none()
        {
            if maximized {
                window.set_maximized(true);
            } else if size.width > 0.
                && size.height > 0.
                && window.inner_size() != size.to_physical::<u32>(window.scale_factor())
            {
                let _ = window.request_inner_size(size);
            }
        }
        Ok(())
    }
    fn switch_error(&mut self, error: String) {
        match self {
            Self::Darkness(app) => app.switch_error(error),
            Self::Kurenai(app) => app.switch_error(error),
            Self::Taizen(app) => app.switch_error(error),
            Self::Tenchu2(app) => app.switch_error(error),
            Self::Gaisen(app) => {
                if app.menu.open {
                    app.menu.notice = error;
                    return;
                }
                if let Some(native) = &mut app.native_tenchu2 {
                    native.menu.notice(error);
                    return;
                }
                if !app.tenchu2.open && matches!(app.campaign.screen, Screen::Launcher) {
                    app.tenchu2_action(crate::tenchu2::menu::Event::Open);
                }
                if app.tenchu2.open {
                    app.tenchu2.notice = error;
                } else if let Some(frontend) = &mut app.frontend {
                    eprintln!("{error}");
                    // Disc errors start with the full path, then the reason.
                    frontend.notice = error
                        .lines()
                        .nth(1)
                        .filter(|line| !line.is_empty())
                        .unwrap_or(&error)
                        .to_owned();
                } else {
                    app.menu.notice = error;
                }
            }
        }
    }

    pub(super) fn run(self, event_loop: EventLoop<()>) -> Result<()> {
        // EGL teardown still uses the Wayland display owned by winit. Keep
        // the event loop alive until every game and GPU handle has dropped.
        #[cfg(not(target_os = "android"))]
        let mut event_loop = event_loop;
        let mut desktop = Desktop {
            current: self,
            proxy: event_loop.create_proxy(),
        };
        let result = crate::diagnostics::crash::run_app(
            &mut desktop,
            |desktop| {
                #[cfg(not(target_os = "android"))]
                run_events(&mut event_loop, desktop)?;
                #[cfg(target_os = "android")]
                event_loop
                    .run_app(&mut *desktop)
                    .map_err(|e| e.to_string())?;
                let error = match &desktop.current {
                    Self::Gaisen(app) => &app.error,
                    Self::Darkness(app) => &app.error,
                    Self::Kurenai(app) => &app.error,
                    Self::Taizen(app) => &app.error,
                    Self::Tenchu2(app) => &app.error,
                };
                error.clone().map_or(Ok(()), Err)
            },
            |desktop| match &desktop.current {
                Self::Gaisen(app) => app.diagnostic_report(),
                Self::Darkness(app) => app.crash_report(),
                Self::Kurenai(app) => app.crash_report(),
                Self::Taizen(app) => app.crash_report(),
                Self::Tenchu2(app) => app.diagnostic_report(false),
            },
        );
        if let Self::Gaisen(mut app) = desktop.current {
            app.finish_recording();
            if let Some(entry) = app.tenchu2.remove_on_exit.take() {
                drop(app);
                entry.remove()?;
            }
        }
        result
    }
}

struct Desktop {
    current: Current,
    proxy: winit::event_loop::EventLoopProxy<()>,
}

impl ApplicationHandler for Desktop {
    fn user_event(&mut self, e: &ActiveEventLoop, event: ()) {
        self.current.handler().user_event(e, event);
    }
    fn device_event(&mut self, e: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.current.handler().device_event(e, id, event);
    }
    fn resumed(&mut self, e: &ActiveEventLoop) {
        self.current.handler().resumed(e);
    }
    fn suspended(&mut self, e: &ActiveEventLoop) {
        self.current.handler().suspended(e);
    }
    fn exiting(&mut self, e: &ActiveEventLoop) {
        self.current.handler().exiting(e);
    }
    fn about_to_wait(&mut self, e: &ActiveEventLoop) {
        self.current.handler().about_to_wait(e);
    }
    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Current::Gaisen(app) = &self.current
            && app.view.as_ref().is_some_and(|v| v.window.id() != id)
        {
            return;
        }
        self.current.handler().window_event(events, id, event);
        let destination = match &mut self.current {
            Current::Gaisen(app) => app.switch_title.take(),
            Current::Darkness(app) => app.destination(),
            Current::Kurenai(app) => app.destination(),
            Current::Taizen(app) => app.destination(),
            Current::Tenchu2(app) => app.destination.take(),
        };
        if let Some(target) = destination
            && let Err(error) = self.current.switch(events, &self.proxy, target)
        {
            self.current.switch_error(error);
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use crate::storage::UserFile;
    use winit::platform::{wayland::ActiveEventLoopExtWayland, x11::EventLoopBuilderExtX11};

    struct Titles {
        current: Current,
        proxy: winit::event_loop::EventLoopProxy<()>,
        window: std::sync::Weak<winit::window::Window>,
        done: bool,
    }
    impl ApplicationHandler for Titles {
        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
        fn resumed(&mut self, events: &ActiveEventLoop) {
            assert!(
                !events.exiting(),
                "The chooser's exit request reached the game"
            );
            self.current.handler().resumed(events);
            let initial = self.current.window().unwrap();
            // A tiling Wayland compositor chooses the initial dimensions
            // and may ignore a client's resize request entirely.
            let resized = winit::dpi::PhysicalSize::new(1120, 684);
            if !events.is_wayland() {
                assert_eq!(
                    initial.inner_size(),
                    GAME_WINDOW_SIZE.to_physical::<u32>(initial.scale_factor())
                );
                let _ = initial.request_inner_size(resized);
                assert_eq!(initial.inner_size(), resized);
            }
            let kurenai = std::env::var_os("TENCHU_KURENAI_DISC").map(|_| Destination::Kurenai);
            for target in [
                Some(Destination::Gaisen),
                Some(Destination::Darkness),
                kurenai,
                std::env::var_os("TENCHU_TAIZEN_DISC").map(|_| Destination::Taizen),
                Some(Destination::Tenchu2),
                Some(Destination::Darkness),
                kurenai,
                std::env::var_os("TENCHU_TAIZEN_DISC").map(|_| Destination::Taizen),
            ]
            .into_iter()
            .flatten()
            {
                self.current.switch(events, &self.proxy, target).unwrap();
                let size = self.current.window().unwrap().inner_size();
                assert!(size.width > 0 && size.height > 0, "{target:?}");
                if !events.is_wayland() {
                    assert_eq!(size, resized, "{target:?}");
                }
                assert!(
                    self.window.upgrade().is_none(),
                    "The previous game kept its window"
                );
                assert_eq!(Destination::last_played(), Some(target));
                if target == Destination::Gaisen {
                    self.current
                        .switch_error("game.iso\nMissing SLPS-25384\n\nChoose a disc".into());
                    let Current::Gaisen(app) = &mut self.current else {
                        panic!()
                    };
                    assert!(!app.tenchu2.open);
                    assert_eq!(app.frontend.as_ref().unwrap().notice, "Missing SLPS-25384");
                    app.tenchu2_action(crate::tenchu2::menu::Event::Open);
                    self.current.switch_error("Unsupported DEFAULT.XBE".into());
                    let Current::Gaisen(app) = &mut self.current else {
                        panic!()
                    };
                    assert!(app.tenchu2.open && app.tenchu2.notice.contains("DEFAULT.XBE"));
                    app.tenchu2_action(crate::tenchu2::menu::Event::Close);
                }
                match &mut self.current {
                    Current::Gaisen(app) => {
                        assert!(app.view.is_some(), "{:?}", app.error);
                        app.controls.check_connection();
                        assert_eq!(target, Destination::Gaisen);
                        assert!(
                            app.frontend
                                .as_ref()
                                .is_some_and(|f| f.page == crate::frontend::Page::Title)
                        );
                        app.frontend_action(Action::Right);
                        assert!(app.native_tenchu2.is_some(), "{}", app.tenchu2.notice);
                        assert_eq!(Destination::last_played(), Some(Destination::Tenchu2));
                        let (_, next) = crate::startup::select(None, None, false, |_, _| {
                            panic!("Valid last game")
                        })
                        .unwrap()
                        .unwrap();
                        assert_eq!(next.destination(), Destination::Tenchu2);
                        app.back_from_native_tenchu2().unwrap();
                        assert_eq!(Destination::last_played(), Some(Destination::Gaisen));
                        app.frontend_action(Action::Left);
                        assert_eq!(app.switch_title.take(), Some(Destination::Taizen));
                        app.tenchu2_action(crate::tenchu2::menu::Event::Quick);
                        self.current
                            .switch_error("Select Japanese Tenchu Kurenai (SLPS-25384)".into());
                        let Current::Gaisen(app) = &mut self.current else {
                            panic!()
                        };
                        assert!(app.tenchu2.open && !app.tenchu2.title);
                        assert!(app.tenchu2.notice.contains("SLPS-25384"));
                        app.tenchu2_action(crate::tenchu2::menu::Event::Close);
                        assert!(matches!(app.campaign.screen, Screen::Launcher));
                    }
                    Current::Tenchu2(app) => {
                        assert_eq!(target, Destination::Tenchu2);
                        app.check_title();
                    }
                    Current::Taizen(app) => {
                        assert_eq!(target, Destination::Taizen);
                        self.window = app.check_title();
                    }
                    Current::Darkness(app) => self.window = app.check_title(),
                    Current::Kurenai(app) => {
                        assert_eq!(target, Destination::Kurenai);
                        let (saved, next) = crate::startup::select(None, None, false, |_, _| {
                            panic!("Registered Kurenai")
                        })
                        .unwrap()
                        .unwrap();
                        assert_eq!(next.destination(), target);
                        assert_eq!(Some(saved), target.registered());
                        self.window = app.check_title();
                    }
                }
            }
            self.proxy.send_event(()).unwrap();
        }
        fn user_event(&mut self, events: &ActiveEventLoop, _: ()) {
            self.done = true;
            events.exit();
        }
        fn exiting(&mut self, events: &ActiveEventLoop) {
            self.current.handler().exiting(events);
            assert!(
                self.window.upgrade().is_none(),
                "Game view outlived the event loop"
            );
        }
    }
    #[test]
    #[ignore = "requires Wayland or X11, three discs and isolated data and configuration directories"]
    fn switch_and_draw_title_menus() -> Result<()> {
        for key in [
            "TENCHU_LAST_DISC",
            "TENCHU_LAUNCH_TITLE",
            "TENCHU_RFD_CONFIG",
            "TENCHU_T2_CONFIG",
            "TENCHU_SETTINGS",
            "TENCHU_RFD_SAVE",
            "TENCHU_T2_SAVE",
            "TENCHU_SAVE",
            "TENCHU_DISC",
        ] {
            std::env::var_os(key)
                .unwrap_or_else(|| panic!("Set {key} in the private test environment"));
        }
        let mut saves = vec![
            UserFile::Progress,
            UserFile::Tenchu2Progress,
            UserFile::DarknessProgress,
        ];
        if std::env::var_os("TENCHU_KURENAI_DISC").is_some() {
            for key in ["TENCHU_KURENAI_CONFIG", "TENCHU_KURENAI_SAVE"] {
                std::env::var_os(key)
                    .unwrap_or_else(|| panic!("Set {key} in the private test environment"));
            }
            saves.push(UserFile::KurenaiProgress);
        }
        if std::env::var_os("TENCHU_TAIZEN_DISC").is_some() {
            for key in [
                "TENCHU_TAIZEN_CONFIG",
                "TENCHU_TAIZEN_SAVE",
                "TENCHU_TAIZEN_SETTINGS",
            ] {
                std::env::var_os(key)
                    .unwrap_or_else(|| panic!("Set {key} in the private test environment"));
            }
            saves.push(UserFile::TaizenProgress);
        }
        let paths: Vec<_> = saves.into_iter().map(|file| file.path().unwrap()).collect();
        let saved = || {
            paths
                .iter()
                .map(|path| std::fs::read(path).ok())
                .collect::<Vec<_>>()
        };
        let before = saved();
        crate::tenchu2::menu::connect(std::env::var_os("TENCHU2_JP_DISC").unwrap().as_ref())?;
        let mut events = EventLoop::builder()
            .with_any_thread(true)
            .build()
            .map_err(|e| e.to_string())?;
        crate::startup::chooser::check_dialog(&mut events)?;
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let app = darkness::Application::new(
            path.clone(),
            crate::source::open_disc(&path)?,
            false,
            true,
        )?;
        let mut titles = Titles {
            current: Current::Darkness(Box::new(app)),
            proxy: events.create_proxy(),
            window: Default::default(),
            done: false,
        };
        run_events(&mut events, &mut titles)?;
        assert!(titles.done);
        assert_eq!(before, saved());
        Ok(())
    }
}
