//! Desktop boundary for Shinobi Taizen. The UMD runs at 30 ticks per second.
use crate::{
    controls::Controls,
    dialog::View,
    performance::{CpuFrame, Performance},
    settings::{self, Settings},
    source,
    startup::{self, Destination},
    storage::{self, UserFile},
};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use tenchu_taizen::{
    Assets, Game, Input, Language, Localization, Saves,
    render::{HEIGHT, WIDTH},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, WindowId},
};

mod artwork;
use artwork::Library as Artwork;
mod command;
mod display;
#[cfg(not(target_os = "android"))]
pub(crate) use display::benchmark_command;
mod edit;
mod effects;
mod gpu;
mod history;
mod input;
mod interpolation;
mod media;
mod network;
mod panel;
mod practice;
mod state;
pub(crate) use command::{Launch, audit, command};

fn optional(path: &Path) -> Result<Option<Vec<u8>>> {
    match storage::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn import(path: &Path) -> Result<Localization> {
    let eu = Localization::open(source::open_disc(path)?)?;
    startup::save_path(&UserFile::Assassins.path()?, path)?;
    Ok(eu)
}
fn boot(
    assets: Assets,
    language: Language,
    saves: Saves,
    mission: Option<u8>,
    character: Option<u8>,
    quick: bool,
) -> Result<Game> {
    let mut game = Game::new(assets, language)?;
    game.load_saves(saves)?;
    if let Some(id) = mission {
        game.quick_mission(id, character.unwrap_or_else(|| Game::story_character(id)))?;
    } else if quick {
        game.quick_title()?;
    }
    Ok(game)
}
pub(crate) fn run_with_loop(
    path: &Path,
    assets: Assets,
    launch: Launch,
    events: EventLoop<()>,
) -> Result<()> {
    launch.validate_play()?;
    let app = Application::new(assets, launch)?;
    startup::remember(path, Destination::Taizen);
    super::desktop::Current::Taizen(Box::new(app)).run(events)
}

pub(super) struct Application {
    view: Option<View>,
    session: Session,
    next: Instant,
    focused: bool,
    pub(super) error: Option<String>,
}

struct Session {
    game: Game,
    // A practice game has its own copy of the profile and editor stages.
    practice_mission: Option<u8>,
    save_path: PathBuf,
    panel: settings::menu::Menu,
    store: settings::Store,
    debug: crate::debug::Debug,
    presets: settings::library::Manager,
    dialog: Option<panel::Dialog>,
    randomizer: panel::Shuffle,
    report_save: crate::diagnostics::Save,
    rewind: super::rewind::native::Rewind<Self>,
    performance: Performance,
    cpu: CpuFrame,
    last: Instant,
    fps: f32,
    recent: crate::diagnostics::Recent<tenchu_taizen::Input>,
    practice: practice::Tools,
    world: effects::World,
    partner_world: effects::World,
    multiplayer: super::multiplayer::Multiplayer,
    room: Option<network::Room>,
    clipboard: Option<String>,
    benchmark: display::Benchmark,
    ctrl: bool,
    paused: bool,
    step: bool,
    toast: Option<(Instant, String)>,
    fitted: Option<u8>,
    artwork: Artwork,
    controls: Controls,
    touch: crate::touch::Overlay,
    held_menu: u16,
    held_title_direction: bool,
    peer: Option<Game>,
    keyboard_first: bool,
    roster: super::roster::Roster,
    media: media::Media,
    mission_music: crate::audio::replacements::mission::Music,
    settings: Settings,
    destination: Option<Destination>,
    texture: Option<egui::TextureHandle>,
    gpu: [Option<gpu::Renderer>; 2],
    surface: Option<display::Surface>,
    viewport: display::Viewport,
    update: bool,
    mission: u8,
    character: Option<u8>,
    confirm: Option<usize>,
    close: bool,
    capture: bool,
}

const PERIOD: Duration = Duration::from_nanos(1_000_000_000 / tenchu_taizen::TICK_RATE as u64);
impl Application {
    pub(super) fn at_title(assets: Assets) -> Result<Self> {
        let mut app = Self::new(assets, Launch::default())?;
        app.session.game.quick_title()?;
        Ok(app)
    }

    pub(super) fn new(mut assets: Assets, launch: Launch) -> Result<Self> {
        let store = settings::Store::new()?;
        let mut settings = store.load_for(crate::settings::runtime::Runtime::Taizen)?;
        let mut options: settings::taizen::Options = optional(&UserFile::TaizenSettings.path()?)?
            .map(|bytes| serde_json::from_slice(&bytes))
            .transpose()
            .map_err(|e| format!("Taizen preferences: {e}"))?
            .unwrap_or_default();
        // 0.93.0 stored a reversal relative to the title screen's language.
        if let Some(swap) = options.legacy_swap.take() {
            options.cross_confirm = swap ^ (options.language != Language::Japanese);
        }
        options.slot = options.slot.min(4);
        options.resolution = options.resolution_index() as u8;
        options.music = options.music.min(100);
        options.effects = options.effects.min(100);
        options.movies = options.movies.min(100);
        if let Some(touch) = options.touch.take() {
            settings.touch = touch;
        }
        settings.taizen = options;
        let mut notice = String::new();
        if let Some(path) = launch.europe {
            assets.connect(Localization::open(source::open_disc(&path)?)?);
            if storage::launcher_data().is_some() {
                startup::save_path(&UserFile::Assassins.path()?, &path)?;
                if settings.taizen.language == Language::Japanese {
                    settings.taizen.language = Language::English;
                }
            }
        } else if let Some(path) = startup::assassins_disc() {
            match source::open_disc(&path).and_then(Localization::open) {
                Ok(eu) => assets.connect(eu),
                Err(e) => notice = format!("{}\n{e}", path.display()),
            }
        }
        settings.taizen.european = assets.languages().len() > 1;
        if !assets.languages().contains(&settings.taizen.language) {
            notice = "Reconnect Time of the Assassins in F1 to use the saved language.".into();
            settings.taizen.language = Language::Japanese;
        }
        if let Some(language) = launch.language {
            settings.taizen.language = language;
        }
        let save_path = crate::campaign_saves::Catalog::active_path(state::TITLE.path()?)?;
        let saves = state::profile(&save_path)?;
        let mut game = boot(
            assets,
            settings.taizen.language,
            saves,
            launch.mission,
            launch.character,
            launch.quick,
        )?;
        game.set_wardrobe(settings.taizen.wardrobe)?;
        if let Some(path) = launch.artwork {
            settings.taizen.artwork = Some(path);
        }
        let artwork = match artwork::load(settings.taizen.artwork.as_deref()) {
            Ok(art) => art,
            Err(e) => {
                notice = e;
                Artwork::default()
            }
        };
        let mut panel = settings::menu::Menu::indexed();
        panel.artwork_status = artwork.status();
        panel.open = !notice.is_empty();
        panel.notice = notice;
        panel.player_models.push((String::new(), "Original".into()));
        panel.player_models.extend(
            settings::taizen::NAMES
                .iter()
                .enumerate()
                .map(|(id, name)| (format!("pack:taizen/{id}"), (*name).into())),
        );
        panel.cast.loading = true;
        let mut debug = crate::debug::Debug::default();
        debug.state_slot = settings.taizen.slot;
        settings.experiment.restore_tools(&mut debug);
        if settings.experiment.remember {
            debug.god_mode = settings.experiment.god_mode;
            debug.stealth = settings.experiment.stealth;
        }
        let mut session = Session {
            artwork,
            game,
            practice_mission: launch.mission,
            save_path,
            panel,
            debug,
            store,
            presets: settings::library::Manager::new(UserFile::Presets.path()?),
            randomizer: Default::default(),
            dialog: launch.quick.then_some(panel::Dialog::Missions),
            report_save: Default::default(),
            rewind: Default::default(),
            performance: Default::default(),
            cpu: Default::default(),
            last: Instant::now(),
            fps: 0.,
            recent: Default::default(),
            practice: Default::default(),
            world: Default::default(),
            partner_world: Default::default(),
            multiplayer: Default::default(),
            room: None,
            clipboard: None,
            benchmark: Default::default(),
            ctrl: false,
            paused: false,
            step: false,
            toast: None,
            fitted: None,
            controls: Controls::taizen(),
            touch: crate::touch::Overlay::psp(),
            held_menu: 0,
            held_title_direction: false,
            peer: None,
            keyboard_first: true,
            roster: Default::default(),
            media: media::Media::new(),
            mission_music: crate::audio::replacements::mission::Music::for_taizen(
                UserFile::TaizenSettings
                    .path()?
                    .with_extension("music.json"),
            ),
            settings,
            destination: None,
            texture: None,
            gpu: [None, None],
            surface: None,
            viewport: Default::default(),
            update: true,
            mission: launch.mission.unwrap_or(0),
            character: launch.character,
            confirm: None,
            close: false,
            capture: false,
        };
        if let Err(e) = session.apply_character() {
            session.panel.notice = e;
            session.panel.open = true;
        }
        Ok(Self {
            view: None,
            session,
            next: Instant::now(),
            focused: true,
            error: None,
        })
    }
    #[cfg(not(target_os = "android"))]
    pub(crate) fn window(&self) -> Option<&winit::window::Window> {
        self.view.as_ref().map(|view| view.window.as_ref())
    }

    pub(super) fn destination(&mut self) -> Option<Destination> {
        self.session.destination.take()
    }
    pub(super) fn switch_error(&mut self, message: String) {
        self.session.panel.notice = message;
        self.session.panel.open = true;
    }
    pub(super) fn crash_report(&self) -> Result<Vec<u8>> {
        self.session.report()
    }
    fn inputs(&mut self) -> [Input; 2] {
        let s = &mut self.session;
        let walk = s.controls.kurenai_keyboard_walk();
        let pads = s.controls.kurenai_pads();
        std::array::from_fn(|i| {
            let pad = pads[i].unwrap_or_default();
            let game = if let Some(room) = &s.room {
                &room.games[room.slot]
            } else if i == 0 {
                &s.game
            } else {
                s.peer.as_ref().unwrap_or(&s.game)
            };
            let [mut x, mut y] = pad.left;
            if !game.menu_controls() {
                let stick = glam::Vec2::new(f32::from(x) - 128., f32::from(y) - 128.) / 128.;
                let magnitude = stick.length();
                let walking = s.settings.walking;
                if magnitude < f32::from(s.settings.navigation.deadzone) / 100. {
                    x = 128;
                    y = 128;
                } else if walking.enabled {
                    let speed = if i == 0 && walk
                        || pad.buttons & tenchu_kurenai::input::L3 != 0
                        || magnitude < f32::from(walking.threshold) / 100.
                    {
                        64.
                    } else {
                        128.
                    };
                    [x, y] = stick
                        .normalize_or_zero()
                        .to_array()
                        .map(|v| (128. + v * speed) as u8);
                }
            }
            let raw = pad.buttons.swap_bytes();
            // The PSP has one shoulder button per side. Accept both pairs.
            let mut bits = (raw & !0xc00) | ((raw & 0xc00) >> 2);
            // decodeController already combines stick and D-pad repeats. Synthesizing
            // a second direction here would fire twice as the stick moves outward.
            if game.menu_controls() && s.settings.taizen.cross_confirm {
                bits = (bits & !0x6000) | ((bits & 0x2000) << 1) | ((bits & 0x4000) >> 1);
            }
            Input {
                buttons: bits,
                x,
                y,
            }
        })
    }
}

impl Session {
    fn title(&self) -> bool {
        !self.paused
            && !self.multiplayer.active()
            && !self.rewind.preview
            && !self.tools_open()
            && !self.debug.photo_mode
            && self.debug.camera.is_none()
            && self.media.frame().is_none()
            && self.game.at_title()
    }

    fn persist(&mut self) -> Result<()> {
        if self.game.saves_changed() {
            if self.practice_mission.is_none() {
                let bytes =
                    postcard::to_allocvec(&*self.game.saves()).map_err(|e| e.to_string())?;
                storage::atomic_write(&self.save_path, &bytes)?;
            }
            self.game.saved();
        }
        Ok(())
    }
    fn settings_changed(&mut self) -> Result<()> {
        self.save_common()?;
        let mut psp = self.settings.taizen.clone();
        psp.language = self.game.language();
        storage::atomic_write(
            &UserFile::TaizenSettings.path()?,
            &serde_json::to_vec_pretty(&psp).map_err(|e| e.to_string())?,
        )
    }
    fn campaign_saves(&self) -> Result<Saves> {
        if self.practice_mission.is_some() {
            state::profile(&self.save_path)
        } else {
            Ok(self.game.saves().clone())
        }
    }
    fn restart(&mut self, mission: Option<u8>) -> Result<()> {
        self.persist()?;
        let saves = self.campaign_saves()?;
        let mut game = boot(
            self.game.assets().clone(),
            self.settings.taizen.language,
            saves,
            mission,
            self.character,
            true,
        )?;
        game.set_wardrobe(self.settings.taizen.wardrobe)?;
        self.replace(game, mission);
        Ok(())
    }
    fn replace(&mut self, game: Game, mission: Option<u8>) {
        self.paused = false;
        self.step = false;
        self.controls.clear();
        self.media.reset();
        self.peer = None;
        self.controls.reserve_keyboard(false);
        self.practice_mission = mission;
        self.game = game;
        self.close_tools();
        self.panel.notice.clear();
        self.reset_mission_tools();
        if let Err(e) = self.apply_character() {
            self.panel.notice = e;
            self.panel.open = true;
        }
        self.update = true;
    }
}
impl Session {
    fn paint(&mut self, ctx: &egui::Context, gpu: &egui_wgpu::RenderState) -> bool {
        let start = Instant::now();
        let screen = self.title_bar(ctx);
        self.fit_window(
            screen.size() * ctx.pixels_per_point(),
            gpu.device.limits().max_texture_dimension_2d,
        );
        self.prepare_surface(gpu);
        self.draw_game(ctx, screen);
        self.cpu.prepare = start.elapsed().as_secs_f32() * 1000.;
        let start = Instant::now();
        self.menu(ctx, screen, gpu);
        self.cpu.overlay = start.elapsed().as_secs_f32() * 1000.;
        self.close
    }
}
impl ApplicationHandler for Application {
    fn resumed(&mut self, e: &ActiveEventLoop) {
        if self.view.is_none() {
            match View::game(e, "Tenchu Shinobi Taizen · F1 Settings · F6 Missions") {
                Ok(v) => {
                    self.next = Instant::now();
                    self.session.last = self.next;
                    self.view = Some(v)
                }
                Err(err) => {
                    self.error = Some(err.to_string());
                    e.exit()
                }
            }
        }
    }
    fn exiting(&mut self, events: &ActiveEventLoop) {
        self.suspended(events);
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.session.texture = None;
        self.session.surface = None;
        self.session.gpu = [None, None];
        self.view = None;
    }
    fn about_to_wait(&mut self, e: &ActiveEventLoop) {
        let Some(view) = &self.view else {
            e.set_control_flow(ControlFlow::Wait);
            return;
        };
        let deadline = self.redraw_at(&view.window);
        if Instant::now() >= deadline {
            view.window.request_redraw();
        }
        e.set_control_flow(ControlFlow::WaitUntil(deadline));
    }
    fn window_event(&mut self, e: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(view) = self.view.as_mut().filter(|v| v.window.id() == id) else {
            return;
        };
        if let WindowEvent::Touch(t) = &event {
            use crate::touch::Action;
            let pos = egui::pos2(t.location.x as f32, t.location.y as f32)
                / view.input.egui_ctx().pixels_per_point();
            let (handled, action) = self.session.touch.event(t.id, t.phase, pos);
            self.session.controls.touch(self.session.touch.sample());
            if handled || action.is_some() {
                match action {
                    Some(Action::Settings) => self.session.toggle_settings(),
                    Some(Action::QuickMenu) => self.session.quick(),
                    Some(Action::Back) => self.session.back(),
                    Some(Action::Pause) => self.session.pause(false),
                    _ => {}
                }
                return;
            }
        }
        // egui also marks RedrawRequested as needing paint. Scheduling another
        // draw for that event would bypass the game clock indefinitely.
        if !matches!(event, WindowEvent::RedrawRequested)
            && view.input.on_window_event(&view.window, &event).repaint
        {
            view.window.request_redraw()
        }
        match event {
            WindowEvent::CloseRequested => e.exit(),
            WindowEvent::Focused(f) => {
                self.focused = f;
                self.session.ctrl = false;
                self.session.debug.looking = false;
                self.session.touch.clear();
                self.session.controls.clear();
                self.next = Instant::now();
            }
            WindowEvent::RedrawRequested => {
                let result = self.advance().and_then(|_| {
                    self.sample_animation();
                    let view = self.view.as_mut().unwrap();
                    let s = &mut self.session;
                    let win = &view.window;
                    if s.settings.fullscreen != win.fullscreen().is_some() {
                        win.set_fullscreen(
                            s.settings
                                .fullscreen
                                .then_some(Fullscreen::Borderless(None)),
                        );
                    }
                    view.set_vsync(s.settings.vsync);
                    let start = Instant::now();
                    if s.multiplayer.open {
                        s.clipboard = view.input.clipboard_text();
                    }
                    let close = view.draw(|ctx, gpu| s.paint(ctx, gpu))?;
                    s.cpu.draw.submit =
                        (start.elapsed().as_secs_f32() * 1000. - s.cpu.prepare - s.cpu.overlay)
                            .max(0.);
                    s.performance.record(s.cpu, None);
                    s.persist()?;
                    Ok(close)
                });
                match result {
                    Ok(true) => e.exit(),
                    Ok(false) => {}
                    Err(err) => {
                        self.error = Some(err);
                        e.exit()
                    }
                }
            }
            event => self.event(event),
        }
    }
}
#[cfg(test)]
impl Application {
    pub(super) fn check_title(&mut self) -> std::sync::Weak<winit::window::Window> {
        assert!(self.session.title());
        for (key, expected) in [
            (KeyCode::ArrowLeft, Destination::Kurenai),
            (KeyCode::ArrowRight, Destination::Gaisen),
            (KeyCode::KeyA, Destination::Kurenai),
            (KeyCode::KeyD, Destination::Gaisen),
        ] {
            self.session.game_key(key, true, false);
            self.next = Instant::now();
            self.advance().unwrap();
            assert_eq!(self.destination(), Some(expected));
            self.next = Instant::now();
            self.advance().unwrap();
            assert_eq!(self.destination(), None);
            self.session.game_key(key, false, false);
            self.next = Instant::now();
            self.advance().unwrap();
        }
        let view = self.view.as_mut().unwrap();
        view.draw(|ctx, gpu| self.session.paint(ctx, gpu)).unwrap();
        std::sync::Arc::downgrade(&view.window)
    }
}

pub(crate) fn connected_models(
    mut add: impl FnMut(String, tenchu_assets::darkness::characters::Character) -> Result<()>,
) -> Result<()> {
    let Some(path) = Destination::Taizen.connected()? else {
        return Ok(());
    };
    let assets = Assets::open(source::open_disc(&path)?)?;
    let game = Game::new(assets, Language::Japanese)?;
    for i in 0..33 {
        add(format!("{} · Taizen", panel::hero(i)), game.character(i)?)?;
    }
    Ok(())
}
impl Session {
    fn apply_character(&mut self) -> Result<()> {
        let id = &self.settings.taizen.imported;
        let style = &self.settings.taizen.style;
        let player = self
            .game
            .player_character()
            .or(self.character)
            .unwrap_or_else(|| Game::story_character(self.mission));
        if id.is_empty() && style.is_empty() {
            self.artwork.equip(None, id);
            self.fitted = None;
            self.game.set_imported_character(None);
            if let Some(peer) = &mut self.peer {
                peer.set_imported_character(None);
                peer.set_moveset(player, Default::default())?;
            }
            return self.game.set_moveset(player, Default::default());
        }
        let roster = self
            .roster
            .load(Destination::Taizen, true)
            .ok_or("Character library unavailable")?;
        let character = if id.is_empty() {
            None
        } else {
            let target = self.game.character(player)?.mesh.inverse_bind;
            Some(roster.fitted_model(id, target)?.1)
        };
        let clips = if style.is_empty() {
            Default::default()
        } else {
            roster.style(style, self.game.fighter(player)?)?
        };
        if let Some(peer) = &mut self.peer {
            peer.set_imported_character(character.clone());
            peer.set_moveset(player, clips.clone())?;
        }
        self.game.set_moveset(player, clips)?;
        self.artwork.equip(Some(roster), id);
        self.fitted = Some(player);
        self.game.set_imported_character(character);
        Ok(())
    }
}

impl Session {
    fn multiplayer(&mut self) -> Result<()> {
        self.persist()?;
        let new = || Game::new(self.game.assets().clone(), self.settings.taizen.language);
        let mut left = new()?;
        let mut right = new()?;
        left.set_wardrobe(self.settings.taizen.wardrobe)?;
        right.set_wardrobe(self.settings.taizen.wardrobe)?;
        let saves = self.campaign_saves()?;
        left.load_saves(saves.clone())?;
        right.load_saves(saves)?;
        Game::link_local(&mut left, &mut right);
        left.quick_multiplayer()?;
        right.quick_multiplayer()?;
        self.controls.reserve_keyboard(self.keyboard_first);
        self.media.reset();
        self.paused = false;
        self.step = false;
        self.practice_mission = None;
        self.game = left;
        self.peer = Some(right);
        self.close_tools();
        self.reset_mission_tools();
        self.update = true;
        self.apply_character()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC and TENCHU_ASSASSINS_DISC"]
    fn touch_confirm_is_stable_between_title_and_first_profile() -> Result<()> {
        use tenchu_kurenai::input as pad;
        let path = Destination::Taizen.connected()?.ok_or("Missing PSP disc")?;
        let mut launch = Launch::default();
        launch.language = Some(Language::English);
        let mut app = Application::new(Assets::open(source::open_disc(&path)?)?, launch)?;
        for (cross, confirm, back) in [
            (false, pad::CIRCLE, pad::CROSS),
            (true, pad::CROSS, pad::CIRCLE),
        ] {
            app.session.settings.taizen.cross_confirm = cross;
            app.session.game = boot(
                app.session.game.assets().clone(),
                Language::English,
                Saves::default(),
                None,
                None,
                true,
            )?;
            let press = |app: &mut Application, button: u16| {
                app.session.controls.touch(crate::touch::Sample {
                    buttons: u32::from(button),
                    ..Default::default()
                });
                app.session.controls.touch(Default::default());
                app.inputs()[0]
            };
            assert_eq!(press(&mut app, confirm).buttons, 0x2000);
            app.session.game_key(KeyCode::Enter, true, false);
            let start = app.inputs()[0];
            assert_eq!(start.buttons, 8);
            app.session.game.tick(start)?;
            for _ in 0..120 {
                app.session.game.tick(Input::default())?;
            }
            assert!(!app.session.game.at_title());
            app.session.game_key(KeyCode::Enter, true, true);
            assert_eq!(app.inputs()[0].buttons, 0);
            app.session.game_key(KeyCode::Enter, false, false);
            for (key, expected) in [(KeyCode::Enter, 0x2000), (KeyCode::Backspace, 0x4000)] {
                app.session.game_key(key, true, false);
                app.session.game_key(key, false, false);
                assert_eq!(app.inputs()[0].buttons, expected);
                assert_eq!(app.inputs()[0].buttons, 0);
            }
            assert_eq!(press(&mut app, confirm).buttons, 0x2000);
            assert_eq!(press(&mut app, back).buttons, 0x4000);
            assert_eq!(press(&mut app, pad::DOWN).buttons, 0x40);
            app.session.controls.touch(crate::touch::Sample {
                sticks: [glam::Vec2::Y, glam::Vec2::ZERO],
                ..Default::default()
            });
            let input = app.inputs()[0];
            assert_eq!(input.buttons, 0);
            assert!(input.y < 32);
            app.session.controls.touch(Default::default());
        }
        Ok(())
    }
    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC and TENCHU_KURENAI_DISC"]
    fn taizen_portraits_and_outfits_use_the_same_disc_ids() -> Result<()> {
        use settings::{menu::Item, overlay::Edit, runtime::Runtime, taizen::Control};
        let path = Destination::Taizen.connected()?.ok_or("Missing PSP disc")?;
        let mut app =
            Application::new(Assets::open(source::open_disc(&path)?)?, Launch::default())?;
        let s = &mut app.session;
        let ctx = egui::Context::default();
        s.roster
            .load(Destination::Taizen, true)
            .ok_or("No roster")?;
        s.gallery(&ctx);
        let player = Item::Taizen(Control::Player);
        s.edit(Edit::Reset(player));
        for i in 0..33 {
            let (id, name) = s.panel.player_models[i + 1].clone();
            assert_eq!(id, format!("pack:taizen/{i}"));
            assert_eq!(name, panel::hero(i as u8));
            s.panel.cast.requested = Some(id.clone());
            s.gallery(&ctx);
            s.panel.cast.portraits[&id].as_ref().map_err(Clone::clone)?;
            s.edit(Edit::Change(player, 1));
            assert_eq!(s.settings.taizen.wardrobe.player, Some(i as u8));
            assert_eq!(s.settings.taizen.model(), id);
        }
        let index = s
            .panel
            .player_models
            .iter()
            .position(|(id, _)| id.starts_with("pack:kurenai/"))
            .ok_or("Missing Kurenai model")?;
        let id = s.panel.player_models[index].0.clone();
        s.preview_model(&id)?;
        s.edit(Edit::Change(player, index as i32 - 33));
        assert_eq!(s.settings.taizen.model(), id);
        assert_eq!(s.settings.taizen.wardrobe.player, None);
        s.edit(Edit::Reset(player));
        assert!(s.settings.taizen.model().is_empty());
        crate::window::portrait::review(&mut s.panel, Runtime::Taizen, &ctx, "taizen-gallery.png")?;
        Ok(())
    }

    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC and TENCHU_KURENAI_DISC"]
    fn connected_costumes_both_directions() -> Result<()> {
        let path = Destination::Taizen.connected()?.ok_or("Missing PSP disc")?;
        let assets = Assets::open(source::open_disc(&path)?)?;
        let mut game = boot(
            assets,
            Language::Japanese,
            Saves::default(),
            Some(16),
            None,
            false,
        )?;
        let mut roster = super::super::roster::Roster::default();
        let discs = roster
            .load(Destination::Taizen, true)
            .ok_or("Missing roster")?;
        let model = discs
            .external
            .iter()
            .find(|(_, c)| c.id.starts_with("pack:kurenai/"))
            .ok_or_else(|| format!("No PS2 costume available. {:?}", discs.errors))?;
        let bind = game.character(2)?.mesh.inverse_bind;
        let (_, imported) = discs.fitted_model(&model.1.id, bind)?;
        for _ in 0..380 {
            game.tick(Input {
                buttons: if game.briefing_ready() { 8 } else { 0 },
                ..Default::default()
            })?;
        }
        assert!(game.playing());
        let original = game.render();
        game.set_imported_character(Some(imported));
        game.tick(Input::default())?;
        assert_ne!(original, game.render());
        if std::env::var_os("TENCHU_KURENAI_ASSET_PACK").is_some_and(|v| !v.is_empty()) {
            use tenchu_taizen::render::Replacements;
            let mut art = Artwork::default();
            art.equip(Some(discs), &model.1.id);
            let disc = game.render();
            assert_ne!(
                game.render_with(&art),
                disc,
                "Imported texture never reached the player"
            );
            let batches = game
                .render_batches(&art, Default::default())
                .ok_or("GPU fallback for imported body")?;
            assert!(model.1.textures.iter().any(|page| {
                let key = crate::visuals::pack::imports::key(page);
                art.imported(&key).is_some_and(|levels| {
                    batches.draws.iter().any(|draw| {
                        draw.texture
                            .as_ref()
                            .is_some_and(|texture| std::sync::Arc::ptr_eq(levels, texture))
                    })
                })
            }));
            art.equip(None, "");
            assert_eq!(game.render_with(&art), disc);
        }
        let mut other = super::super::roster::Roster::default();
        let library = other
            .load(Destination::Kurenai, true)
            .ok_or("Missing Kurenai roster")?;
        assert_eq!(
            library
                .external
                .iter()
                .filter(|(_, c)| c.id.starts_with("pack:taizen/"))
                .count(),
            33
        );
        let (_, exported) = library.fitted_model("pack:taizen/0", model.1.mesh.inverse_bind)?;
        assert!(!exported.mesh.triangles.is_empty());
        Ok(())
    }
}
