use super::*;
use crate::{
    netplay::protocol::Title,
    tenchu2::native::coop::{self, Match},
    window::multiplayer::Multiplayer,
};
use std::time::Duration;
use tenchu_core::tenchu2::mission::Phase;

pub(in crate::window) struct Network {
    pub(in crate::window) room: Multiplayer,
    path: PathBuf,
    game: Option<Match>,
    clock: GameClock,
    drawing: ContentDrawing,
    debug: crate::debug::Debug,
}

impl Network {
    pub(in crate::window) fn playing(&self) -> bool {
        self.room.client.as_ref().is_some_and(|c| c.running())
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
        let mut room = Multiplayer::two_player(Title::Tenchu2, &self.settings);
        room.missions = match coop::areas(&path) {
            Ok(areas) if !areas.is_empty() => areas,
            Ok(_) => {
                native.menu.notice("No mission areas on this disc".into());
                return;
            }
            Err(e) => {
                native.menu.notice(e);
                return;
            }
        };
        let config = &mut room.configuration;
        config.options.mission = room
            .missions
            .iter()
            .find(|(s, _)| *s == native.playback.run.sequence)
            .unwrap_or(&room.missions[0])
            .0;
        config.options.difficulty = native.playback.difficulty();
        config.randomizer = native
            .playback
            .randomized()
            .map(|(run, _)| run.clone().into());
        room.open = true;
        room.wake = self.multiplayer.wake.clone();
        native.menu.panel.open = false;
        self.controls.clear();
        self.touch.clear();
        native.network = Some(Box::new(Network {
            room,
            path,
            game: None,
            clock: GameClock::default(),
            drawing: ContentDrawing::Empty,
            debug: Default::default(),
        }));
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
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_frame);
        self.last_frame = now;
        self.controls.poll(self.focused);
        let native = self.native_tenchu2.as_mut().unwrap();
        let online = native.network.as_mut().unwrap();
        let open = online.room.open;
        let settings = &mut self.settings;
        let graphics = &native.graphics;
        let result = (|| -> Result<()> {
            if let Some(game) = online.room.poll_pair(|config, slot| {
                Match::load(&online.path, Some(&self.disc), config, slot)
            })? {
                online.clock = GameClock::default();
                online.drawing.replace(
                    &game.playback.content,
                    game.playback.vram(),
                    graphics,
                    &mut view.renderer,
                    false,
                )?;
                if let Some(audio) = &mut self.audio {
                    audio.begin_tenchu2();
                    audio.pause(false, false);
                    game.playback.content.start_audio(audio.output());
                }
                online.game = Some(game);
                self.controls.clear();
                self.last_frame = Instant::now();
            }
            let Some(client) = &mut online.room.client else {
                return Ok(());
            };
            let Some(game) = &mut online.game else {
                return Ok(());
            };
            let Some(pair) = &mut client.pair else {
                return Ok(());
            };
            if !pair.running() {
                return Ok(());
            }
            online.clock.elapse(elapsed.min(Duration::from_millis(100)));
            while online
                .clock
                .step_at_rate(tenchu_core::TICKS_PER_SECOND)
                .is_some()
            {
                let active = !online.room.open && self.focused;
                let mut buttons = if active {
                    self.controls.buttons() & !(crate::controls::WALK | crate::controls::SHEATHE)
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
                    online.clock.discard_host_backlog();
                    break;
                };
                let update = game.step(pads.map(|p| p.buttons))?;
                if let Some(audio) = &self.audio {
                    update.play_audio(audio.output(), graphics.weather.mode);
                }
                online.drawing.tick(&game.playback.content, graphics)?;
                if let Phase::Finished { outcome, .. } = game.session().world.mission.phase {
                    online.room.summary = if outcome.success() {
                        "Area complete"
                    } else {
                        "Mission failed"
                    }
                    .into();
                    online.room.open = true;
                    break;
                }
            }
            Ok(())
        })();
        if let Err(error) = result {
            online.room.leave();
            online.room.error = Some(error);
        }
        if online
            .room
            .client
            .as_ref()
            .is_none_or(|c| c.assignment.is_none())
            && online.game.take().is_some()
        {
            online.drawing = ContentDrawing::Empty;
            if let Some(audio) = &mut self.audio {
                audio.pause(true, false);
            }
        }
        if let Some(game) = &online.game {
            let content = &game.playback.content;
            online
                .drawing
                .update(content, &mut view.renderer, &online.debug, settings)?;
            online.drawing.presentation_audio(
                content,
                &graphics.weather,
                false,
                self.audio.as_ref().map(|a| a.output()),
            )?;
        }
        let mut action = None;
        view.overlay
            .custom_with_clipboard(&view.window, &view.renderer, |ctx, state| {
                if let Some(game) = &online.game {
                    online.drawing.paint(&game.playback.content, ctx);
                    if !online.room.open {
                        let world = &game.session().world;
                        let partner = world.partner.as_ref().unwrap().index;
                        let other = if world.player == 0 { partner } else { 0 };
                        let name = online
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
                action = online.room.show(ctx, || state.clipboard_text());
                self.touch.layout(
                    ctx.screen_rect(),
                    settings.touch,
                    crate::touch::Mode::Gameplay,
                    online.room.open,
                    false,
                );
                self.touch.paint(ctx, settings.touch);
            });
        if let Some(event) = action {
            if let Err(error) = online.room.action(event, settings, &self.settings_store) {
                online.room.error = Some(error);
            }
            self.controls.clear();
        }
        if open != online.room.open {
            self.controls.clear();
            self.touch.clear();
        }
        view.present(|view, target| {
            if let Some(game) = &online.game {
                online
                    .drawing
                    .draw(&game.playback.content, target, &mut view.renderer)?;
            }
            view.overlay.draw(&view.renderer, target);
            Ok(())
        })?;
        if !online.room.active() {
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
