use super::*;
use crate::{
    netplay::protocol::Title,
    tenchu2::native::coop::{self, Match},
    window::multiplayer::Multiplayer,
};
use std::time::Duration;
use tenchu_core::tenchu2::mission::Phase;

pub(crate) struct Network {
    pub(in crate::window) room: Multiplayer,
    path: PathBuf,
    gaisen: Option<PathBuf>,
    last: Instant,
    game: Option<Match>,
    clock: GameClock,
    drawing: ContentDrawing,
    debug: crate::debug::Debug,
}

pub(crate) struct RoomFrame<'a> {
    pub settings: &'a mut Settings,
    pub store: &'a settings::Store,
    pub graphics: &'a settings::Graphics,
    pub controls: &'a mut Controls,
    pub touch: &'a mut crate::touch::Overlay,
    pub focused: bool,
    pub output: Option<&'a crate::audio::output::Output>,
}

impl Network {
    pub(in crate::window) fn playing(&self) -> bool {
        self.room.client.as_ref().is_some_and(|c| c.running())
    }

    pub(crate) fn new(
        path: PathBuf,
        gaisen: Option<PathBuf>,
        playback: &Playback<DiscSource>,
        settings: &Settings,
    ) -> Result<Box<Self>> {
        let mut room = Multiplayer::two_player(Title::Tenchu2, settings);
        room.missions = coop::areas(&path)?;
        if room.missions.is_empty() {
            return Err("No mission areas on this disc".into());
        }
        let config = &mut room.configuration;
        config.options.mission = room
            .missions
            .iter()
            .find(|(s, _)| *s == playback.run.sequence)
            .unwrap_or(&room.missions[0])
            .0;
        config.options.difficulty = playback.difficulty();
        config.randomizer = playback.randomized().map(|(run, _)| run.clone().into());
        room.open = true;
        Ok(Box::new(Self {
            room,
            path,
            gaisen,
            last: Instant::now(),
            game: None,
            clock: GameClock::default(),
            drawing: ContentDrawing::Empty,
            debug: Default::default(),
        }))
    }

    pub(crate) fn active(&self) -> bool {
        self.room.active()
    }

    pub(crate) fn key(&mut self, controls: &mut Controls, code: KeyCode, pressed: bool) {
        if pressed && (code == KeyCode::F1 || code == KeyCode::Escape) {
            self.room.open = !self.room.open;
            controls.clear();
        } else if !self.room.open {
            controls.key(code, pressed);
        }
    }

    pub(crate) fn advance(
        &mut self,
        renderer: &mut Renderer,
        frame: &mut RoomFrame<'_>,
    ) -> Result<()> {
        use crate::audio::output::Command;
        let now = Instant::now();
        let elapsed = now.duration_since(self.last);
        self.last = now;
        frame.controls.poll(frame.focused);
        let open = self.room.open;
        let settings = &mut *frame.settings;
        let graphics = frame.graphics;
        let result = (|| -> Result<()> {
            if let Some(game) = self.room.poll_pair(|config, slot| {
                Match::load(&self.path, self.gaisen.as_deref(), config, slot)
            })? {
                self.clock = GameClock::default();
                self.drawing.replace(
                    &game.playback.content,
                    game.playback.vram(),
                    graphics,
                    renderer,
                    false,
                )?;
                if let Some(audio) = frame.output {
                    audio.send(Command::Clear);
                    audio.send(Command::Pause {
                        paused: false,
                        music_while_paused: false,
                    });
                    game.playback.content.start_audio(audio);
                }
                self.game = Some(game);
                frame.controls.clear();
                self.last = Instant::now();
            }
            let Some(client) = &mut self.room.client else {
                return Ok(());
            };
            let Some(game) = &mut self.game else {
                return Ok(());
            };
            let Some(pair) = &mut client.pair else {
                return Ok(());
            };
            if !pair.running() {
                return Ok(());
            }
            self.clock.elapse(elapsed.min(Duration::from_millis(100)));
            while self
                .clock
                .step_at_rate(tenchu_core::TICKS_PER_SECOND)
                .is_some()
            {
                let active = !self.room.open && frame.focused;
                let mut buttons = if active {
                    frame.controls.buttons() & !(crate::controls::WALK | crate::controls::SHEATHE)
                } else {
                    0
                };
                if !settings.circle_action.guards(true) {
                    buttons = tenchu_core::input::swap_stance_buttons(buttons);
                }
                let pad = tenchu_rfd::Pad {
                    buttons: buttons.swap_bytes(),
                    ..Default::default()
                };
                let Some(pads) = pair.advance(pad, || game.checksum())? else {
                    self.clock.discard_host_backlog();
                    break;
                };
                let update = game.step(pads.map(|p| p.buttons))?;
                if let Some(audio) = frame.output {
                    update.play_audio(audio, graphics.weather.mode);
                }
                self.drawing.tick(&game.playback.content, graphics)?;
                if let Phase::Finished { outcome, .. } = game.session().world.mission.phase {
                    self.room.summary = if outcome.success() {
                        "Area complete"
                    } else {
                        "Mission failed"
                    }
                    .into();
                    self.room.open = true;
                    break;
                }
            }
            Ok(())
        })();
        if let Err(error) = result {
            self.room.leave();
            self.room.error = Some(error);
        }
        if self
            .room
            .client
            .as_ref()
            .is_none_or(|c| c.assignment.is_none())
            && self.game.take().is_some()
        {
            self.drawing = ContentDrawing::Empty;
            if let Some(audio) = frame.output {
                audio.send(Command::Pause {
                    paused: true,
                    music_while_paused: false,
                });
            }
        }
        if let Some(game) = &self.game {
            let content = &game.playback.content;
            self.drawing
                .update(content, renderer, &self.debug, settings)?;
            self.drawing
                .presentation_audio(content, &graphics.weather, false, frame.output)?;
        }
        if open != self.room.open {
            frame.controls.clear();
            frame.touch.clear();
        }
        Ok(())
    }

    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        clipboard: impl FnMut() -> Option<String>,
        frame: &mut RoomFrame<'_>,
    ) {
        let open = self.room.open;
        let settings = &mut *frame.settings;
        if let Some(game) = &self.game {
            self.drawing.paint(&game.playback.content, ctx);
            if !self.room.open {
                let world = &game.session().world;
                let partner = world.partner.as_ref().unwrap().index;
                let other = if world.player == 0 { partner } else { 0 };
                let name = self
                    .room
                    .client
                    .as_ref()
                    .and_then(|c| c.names.get(usize::from(other != 0)));
                egui::Area::new("partner".into())
                    .anchor(egui::Align2::RIGHT_TOP, [-12., 12.])
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.label(format!(
                                "{} · {} HP",
                                name.map_or("Partner", String::as_str),
                                world.actors[other].actor.health
                            ));
                        });
                    });
            }
        }
        let action = self.room.show(ctx, clipboard);
        frame.touch.layout(
            ctx.screen_rect(),
            settings.touch,
            crate::touch::Mode::Gameplay,
            self.room.open,
            false,
        );
        frame.touch.paint(ctx, settings.touch);
        if let Some(event) = action {
            if let Err(error) = self.room.action(event, settings, frame.store) {
                self.room.error = Some(error);
            }
            frame.controls.clear();
        }
        if open != self.room.open {
            frame.controls.clear();
            frame.touch.clear();
        }
    }

    pub(crate) fn draw(&self, renderer: &mut Renderer, target: &wgpu::TextureView) -> Result<()> {
        if let Some(game) = &self.game {
            self.drawing
                .draw(&game.playback.content, target, renderer)?;
        }
        Ok(())
    }
}

impl Application {
    pub(super) fn open_tenchu2_room(&mut self) {
        let native = self.native_tenchu2.as_mut().unwrap();
        let path = PathBuf::from(
            self.tenchu2
                .japanese_disc()
                .unwrap_or(&self.tenchu2.connected),
        );
        let mut network = match Network::new(
            path,
            Some(self.disc.clone()),
            &native.playback,
            &self.settings,
        ) {
            Ok(network) => network,
            Err(error) => {
                native.menu.notice(error);
                return;
            }
        };
        network.room.wake = self.multiplayer.wake.clone();
        native.menu.panel.open = false;
        self.controls.clear();
        self.touch.clear();
        native.network = Some(network);
        if let Some(audio) = &mut self.audio {
            audio.pause(true, false);
        }
    }

    pub(super) fn network_redraw(&mut self) -> Result<()> {
        let Some(view) = &mut self.view else {
            return Ok(());
        };
        if view.preparing() {
            return Ok(());
        }
        self.last_frame = Instant::now();
        let native = self.native_tenchu2.as_mut().unwrap();
        let online = native.network.as_mut().unwrap();
        let mut frame = RoomFrame {
            settings: &mut self.settings,
            store: &self.settings_store,
            graphics: &native.graphics,
            controls: &mut self.controls,
            touch: &mut self.touch,
            focused: self.focused,
            output: self.audio.as_ref().map(|a| a.output()),
        };
        online.advance(&mut view.renderer, &mut frame)?;
        view.overlay
            .custom_with_clipboard(&view.window, &view.renderer, |ctx, state| {
                online.show(ctx, || state.clipboard_text(), &mut frame);
            });
        view.present(|view, target| {
            online.draw(&mut view.renderer, target)?;
            view.overlay.draw(&view.renderer, target);
            Ok(())
        })?;
        if !online.active() {
            native.network = None;
            native.generation = None;
            native.transport.restored(
                &mut native.playback,
                self.audio.as_ref().map(|a| a.output()),
            );
            self.sync_pause();
        }
        Ok(())
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_DISC, X11 and GPU"]
fn native_direct_host_and_guest_restore_solo_after_rendering() -> Result<()> {
    use crate::window::multiplayer::{Connection, Event};
    use winit::platform::x11::EventLoopBuilderExtX11;
    let events = winit::event_loop::EventLoop::builder()
        .with_x11()
        .with_any_thread(true)
        .build()
        .unwrap();
    let mut apps = [
        crate::window::tests::application(Default::default()),
        crate::window::tests::application(Default::default()),
    ];
    for (slot, app) in apps.iter_mut().enumerate() {
        crate::window::tests::attach_view(app, &events);
        app.tenchu2.connected = std::env::var("TENCHU2_DISC").unwrap();
        app.settings_store.path =
            std::env::temp_dir().join(format!("t2-room-{}-{slot}.json", std::process::id()));
        app.start_native_tenchu2(Entry::Title)?;
        let disc = crate::source::open_disc(app.tenchu2.connected.as_ref())?;
        app.native_tenchu2.as_mut().unwrap().playback =
            Playback::load(disc, 9, 2, 71 + slot as u32, Some([0; 21]), None)?;
        app.paused = true;
        app.native_tenchu2_redraw()?;
        app.open_tenchu2_room();
    }
    let original = apps.each_ref().map(|app| {
        app.native_tenchu2
            .as_ref()
            .unwrap()
            .playback
            .capture_state()
            .unwrap()
    });
    fn room(app: &mut Application) -> &mut Multiplayer {
        &mut app
            .native_tenchu2
            .as_mut()
            .unwrap()
            .network
            .as_mut()
            .unwrap()
            .room
    }
    fn command(app: &mut Application, event: Event) -> Result<()> {
        app.native_tenchu2
            .as_mut()
            .unwrap()
            .network
            .as_mut()
            .unwrap()
            .room
            .action(event, &mut app.settings, &app.settings_store)
    }
    fn pump(apps: &mut [Application], ready: impl Fn(&Network) -> bool) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(50);
        loop {
            let mut done = true;
            for app in &mut *apps {
                app.native_tenchu2_redraw()?;
                let online = app
                    .native_tenchu2
                    .as_ref()
                    .unwrap()
                    .network
                    .as_ref()
                    .unwrap();
                if let Some(e) = &online.room.error {
                    return Err(e.clone());
                }
                done &= ready(online);
            }
            if done {
                return Ok(());
            }
            assert!(
                Instant::now() < deadline,
                "{:?}",
                room(&mut apps[0]).status()
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    let host = room(&mut apps[0]);
    host.host_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    host.port = 0;
    host.configuration.options.mission = 9;
    command(
        &mut apps[0],
        Event::Connect(Connection::Host { online: false }),
    )?;
    pump(&mut apps[..1], |n| {
        n.room.client.as_ref().unwrap().waiting.0 == 1
    })?;
    let code = room(&mut apps[0]).host.as_ref().unwrap().local.code();
    room(&mut apps[1]).invite = code;
    command(&mut apps[1], Event::Connect(Connection::Invite))?;
    pump(&mut apps, |n| {
        n.room.client.as_ref().unwrap().waiting.0 == 2
    })?;
    command(&mut apps[1], Event::Start)?;
    pump(&mut apps, |n| {
        n.game
            .as_ref()
            .is_some_and(|g| g.session().world.tick >= 68)
    })?;
    assert!(apps.iter().all(|app| app.paused && !app.is_suspended()));
    command(&mut apps[0], Event::Lobby)?;
    pump(&mut apps, |n| n.game.is_none() && n.room.open)?;
    for (app, saved) in apps.iter_mut().zip(original) {
        command(app, Event::Leave)?;
        command(app, Event::Close)?;
        app.native_tenchu2_redraw()?;
        let native = app.native_tenchu2.as_ref().unwrap();
        assert!(native.network.is_none());
        assert!(app.is_suspended());
        assert!(native.playback.capture_state()? == saved);
        app.native_tenchu2_redraw()?;
        let _ = std::fs::remove_file(&app.settings_store.path);
    }
    Ok(())
}
