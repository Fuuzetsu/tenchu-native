//! All three games share one native event loop. A title switch opens the
//! destination using its own disc and saves before closing the current view.
use super::*;
pub(super) use crate::startup::Destination;
use crate::tenchu2::native::window::Application as Tenchu2;

impl Destination {
    pub(super) fn connected(self) -> Result<Option<PathBuf>> {
        #[cfg(target_os = "android")]
        {
            let name = match self {
                Self::Darkness => "darkness-path.txt",
                Self::Gaisen => "disc-path.txt",
                Self::Tenchu2 => "tenchu2-japan-path.txt",
            };
            if let Ok(path) = std::fs::read_to_string(crate::android::data_dir()?.join(name)) {
                let path = PathBuf::from(path.trim());
                if path.exists() {
                    return Ok(Some(path));
                }
            }
        }
        let variable = match self {
            Self::Darkness => "TENCHU_RFD_DISC",
            Self::Gaisen => "TENCHU_DISC",
            Self::Tenchu2 => "TENCHU2_JP_DISC",
        };
        Ok(std::env::var_os(variable)
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(|| self.registered().filter(|p| p.exists())))
    }

    fn disc(self) -> Result<Option<PathBuf>> {
        if let Some(path) = self.connected()? {
            return Ok(Some(path));
        }
        #[cfg(not(target_os = "android"))]
        return Ok(rfd::FileDialog::new()
            .set_title(match self {
                Self::Darkness => "Select Return from Darkness · Xbox ISO or XISO",
                Self::Tenchu2 => "Select Tenchu 2 · Japanese SLPS-030.40",
                Self::Gaisen => "Select Shinobi Gaisen · SLPS-019.01",
            })
            .add_filter("Game disc or archive", crate::source::DISC_EXTENSIONS)
            .pick_file());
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
    let app = Tenchu2::from_disc(path, disc, difficulty, quick)?;
    Current::Tenchu2(Box::new(app)).run(events)
}

pub(super) enum Current {
    Gaisen(Box<Application>),
    Tenchu2(Box<Tenchu2>),
    Darkness(Box<darkness::Application>),
}

impl Current {
    fn handler(&mut self) -> &mut dyn ApplicationHandler {
        match self {
            Self::Gaisen(app) => app.as_mut(),
            Self::Tenchu2(app) => app.as_mut(),
            Self::Darkness(app) => app.as_mut(),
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
        if let Err(e) = crate::startup::remember(&path, target) {
            eprintln!("Could not remember the selected game. {e}");
        }
        self.handler().exiting(events);
        *self = next;
        self.handler().resumed(events);
        Ok(())
    }
    fn switch_error(&mut self, error: String) {
        match self {
            Self::Darkness(app) => app.switch_error(error),
            Self::Tenchu2(app) => app.switch_error(error),
            Self::Gaisen(app) => {
                if let Some(native) = &mut app.native_tenchu2 {
                    native.menu.notice(error);
                    return;
                }
                app.tenchu2_action(crate::tenchu2::menu::Event::Open);
                if app.tenchu2.open {
                    app.tenchu2.notice = format!(
                        "Could not start Return from Darkness. Choose another disc or close this panel to continue.\n{error}"
                    );
                } else {
                    app.menu.notice = error;
                }
            }
        }
    }

    pub(super) fn run(self, event_loop: EventLoop<()>) -> Result<()> {
        let mut desktop = Desktop {
            current: self,
            proxy: event_loop.create_proxy(),
        };
        let result = crate::diagnostics::crash::run_app(
            &mut desktop,
            |desktop| {
                event_loop.run_app(desktop).map_err(|e| e.to_string())?;
                let error = match &desktop.current {
                    Self::Gaisen(app) => &app.error,
                    Self::Darkness(app) => &app.error,
                    Self::Tenchu2(app) => &app.error,
                };
                error.clone().map_or(Ok(()), Err)
            },
            |desktop| match &desktop.current {
                Self::Gaisen(app) => app.diagnostic_report(),
                Self::Darkness(app) => app.crash_report(),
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
            Current::Gaisen(app) => {
                std::mem::take(&mut app.launch_darkness).then_some(Destination::Darkness)
            }
            Current::Darkness(app) => app.destination(),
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
    use winit::platform::x11::EventLoopBuilderExtX11;

    struct Titles {
        current: Current,
        proxy: winit::event_loop::EventLoopProxy<()>,
        window: std::sync::Weak<winit::window::Window>,
        done: bool,
    }
    impl ApplicationHandler for Titles {
        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
        fn resumed(&mut self, events: &ActiveEventLoop) {
            self.current.handler().resumed(events);
            for target in [
                Destination::Gaisen,
                Destination::Darkness,
                Destination::Tenchu2,
                Destination::Darkness,
            ] {
                self.current.switch(events, &self.proxy, target).unwrap();
                if target == Destination::Gaisen {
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
                        assert_eq!(target, Destination::Gaisen);
                        assert!(
                            app.frontend
                                .as_ref()
                                .is_some_and(|f| f.page == crate::frontend::Page::Title)
                        );
                        app.frontend_action(Action::Left);
                        assert!(app.launch_darkness);
                    }
                    Current::Tenchu2(app) => {
                        assert_eq!(target, Destination::Tenchu2);
                        app.check_title();
                    }
                    Current::Darkness(app) => self.window = app.check_title(),
                }
            }
            events.exit();
        }
        fn exiting(&mut self, events: &ActiveEventLoop) {
            self.current.handler().exiting(events);
            assert!(
                self.window.upgrade().is_none(),
                "RFD view outlived the event loop"
            );
            self.done = true;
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
        let saves = [
            UserFile::Progress,
            UserFile::Tenchu2Progress,
            UserFile::DarknessProgress,
        ]
        .map(|file| file.path().unwrap());
        let before = saves.each_ref().map(|p| std::fs::read(p).ok());
        crate::tenchu2::menu::connect(std::env::var_os("TENCHU2_JP_DISC").unwrap().as_ref())?;
        let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let app = darkness::Application::new(
            path.clone(),
            crate::source::open_disc(&path)?,
            false,
            true,
        )?;
        let events = EventLoop::builder()
            .with_any_thread(true)
            .build()
            .map_err(|e| e.to_string())?;
        let mut titles = Titles {
            current: Current::Darkness(Box::new(app)),
            proxy: events.create_proxy(),
            window: Default::default(),
            done: false,
        };
        events.run_app(&mut titles).map_err(|e| e.to_string())?;
        assert!(titles.done);
        assert_eq!(before, saves.each_ref().map(|p| std::fs::read(p).ok()));
        Ok(())
    }
}
