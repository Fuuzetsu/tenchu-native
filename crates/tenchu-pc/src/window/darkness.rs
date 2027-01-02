//! Desktop boundary for the original Xbox game. The source application
//! advances at 60 Hz regardless of surface acquisition or redraw cadence.
use super::desktop::{Current, Destination};
use crate::{
    audio::output::{Pcm, PcmMode},
    controls::Controls,
    debug::Debug,
    performance::{CpuFrame, Performance},
    settings::{self, Settings, Store, edit::supported_samples, library::Manager, menu::Menu},
    source::DiscSource,
    storage::{self, UserFile},
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use tenchu_core::clock::GameClock;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, WindowId},
};

mod artwork;
mod benchmark;
mod blood;
mod cast;
mod cinematic;
mod diagnostics;
mod impacts;
mod inspection;
mod interpolation;
mod launcher;
mod lighting;
mod menu;
mod motion;
mod network;
mod practice;
mod randomizer;
mod rewind;
mod roster;
mod state;
mod view;
mod weather;
mod wounds;
#[cfg(not(target_os = "android"))]
pub(crate) use view::benchmark_command;
pub(crate) use view::render;
type Disc = tenchu_assets::disc::Disc<DiscSource>;
type Game = tenchu_rfd::Game<DiscSource>;

fn ms(start: Instant) -> f32 {
    start.elapsed().as_secs_f32() * 1000.
}

fn load(path: &Path) -> Result<Option<Vec<u8>>> {
    match storage::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn store(path: &Path, save: Option<&[u8]>) -> Result<()> {
    match save {
        Some(data) if tenchu_rfd::valid_save(data) => storage::atomic_write(path, data),
        Some(_) => Err("Incomplete RFD save. Previous file preserved.".into()),
        None => match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        },
    }
}

struct Session {
    game: Game,
    path: PathBuf,
    save_path: PathBuf,
    rewind: rewind::Rewind,
    reports: diagnostics::Reports,
    benchmarks: benchmark::Benchmarks,
    control: bool,
    clock: GameClock,
    music_clock: GameClock,
    environment: weather::Environment,
    artwork: artwork::Textures,
    last: Instant,
    fps: f32,
    frames: u32,
    elapsed: f32,
    paused: bool,
    focused: bool,
    step: bool,
    screenshot: bool,
    reset_drawing: bool,
    launcher: bool,
    quick: launcher::Launcher,
    randomizer: randomizer::Randomizer,
    destination: Option<Destination>,
    controls: Controls,
    touch: crate::touch::Overlay,
    audio: Option<Pcm>,
    settings: Settings,
    samples: Vec<u32>,
    store: Store,
    performance: Performance,
    debug: Debug,
    practice: practice::Practice,
    inspection: inspection::Inspection,
    panel: Menu,
    cast: cast::Cast,
    multiplayer: super::multiplayer::Multiplayer,
    offline: Option<Box<network::Offline>>,
    presets: Manager,
    message: Option<(String, Instant)>,
    quit: bool,
}

impl weather::Environment {
    fn advance(&mut self, game: &Game, settings: &Settings, artwork: &artwork::Textures) -> bool {
        self.poses.advance(game, settings);
        let custom = if settings.graphics.asset_pack {
            artwork.motion.as_ref()
        } else {
            None
        };
        self.motion.advance(game, &settings.graphics.motion, custom);
        let motion = self.motion.frame.as_ref().filter(|_| !settings.retro);
        self.blood
            .advance_with_motion(game, &settings.graphics.blood, motion);
        self.sky.tick_at_rate(
            u64::from(game.state().unpaused),
            tenchu_rfd::TICKS_PER_SECOND,
            &settings.graphics.sky,
        );
        let options = &settings.graphics.weather;
        let weather = &mut self.weather;
        let advanced = weather.advance(game, options, None);
        self.impacts
            .advance(game, &settings.graphics, weather.sample(options));
        advanced
    }
}

impl Session {
    fn new(path: PathBuf, disc: Disc, quick: bool, title: bool) -> Result<Self> {
        let save_path =
            crate::campaign_saves::Catalog::active_path(UserFile::DarknessProgress.path()?)?;
        let mut game = Game::open(disc, load(&save_path)?, Box::<tenchu_rfd::Xmv>::default())?;
        game.set_sound_library(crate::audio::library::runtime());
        if quick || title {
            game.advance_to_title()?;
        }
        let store = Store::new()?;
        let settings = store
            .load_for(crate::settings::runtime::Runtime::Darkness)
            .unwrap_or_else(|e| {
                eprintln!("Settings unavailable, using defaults. {e}");
                Settings::default()
            });
        let audio = Pcm::new()
            .inspect_err(|e| eprintln!("Audio unavailable. {e}"))
            .ok();
        let controls = Controls::xbox(settings.rfd_keyboard_first);
        let presets = Manager::new(UserFile::Presets.path()?);
        crate::online::updates::UPDATES.start(settings.check_for_updates);
        let mut session = Self {
            path,
            game,
            save_path,
            rewind: Default::default(),
            reports: Default::default(),
            benchmarks: Default::default(),
            control: false,
            clock: GameClock::default(),
            music_clock: GameClock::default(),
            environment: Default::default(),
            artwork: Default::default(),
            last: Instant::now(),
            fps: 0.,
            frames: 0,
            elapsed: 0.,
            focused: true,
            paused: false,
            step: false,
            screenshot: false,
            reset_drawing: false,
            launcher: quick,
            quick: Default::default(),
            randomizer: randomizer::Randomizer::new()?,
            destination: None,
            settings,
            samples: vec![1],
            store,
            controls,
            touch: crate::touch::Overlay::xbox(),
            audio,
            presets,
            debug: Default::default(),
            practice: Default::default(),
            inspection: Default::default(),
            panel: Menu::indexed(),
            cast: Default::default(),
            multiplayer: Default::default(),
            offline: None,
            performance: Default::default(),
            message: None,
            quit: false,
        };
        use crate::startup::Destination;
        session.panel.combat_sounds.mission =
            Some(crate::audio::replacements::mission::Music::new(
                UserFile::DarknessMusic.path()?,
                session.path.clone(),
                Destination::Kurenai.connected().ok().flatten(),
                Destination::Gaisen.connected().ok().flatten(),
                Destination::Tenchu2.connected().ok().flatten().or_else(|| {
                    crate::tenchu2::discs::known_discs()
                        .into_iter()
                        .find_map(|(_, path)| path.exists().then_some(path))
                }),
            ));
        session.panel.player_models = menu::bodies(&session.game)?;
        session.panel.moveset_models = settings::rfd_movesets()
            .map(|name| (name.to_owned(), name.to_owned()))
            .collect();
        session.apply_players();
        session
            .practice
            .reset(&mut session.game, &session.settings, &mut session.debug);
        session.reload_artwork();
        Ok(session)
    }

    fn restart(&mut self, selection: Option<tenchu_rfd::campaign::Mission>) -> Result<()> {
        let save = load(&self.save_path)?;
        let save = if selection.is_some() {
            save.filter(|bytes| tenchu_rfd::valid_save(bytes))
        } else {
            save
        };
        let mut game = self.title_game(save)?;
        if let Some(mission) = selection {
            if self.settings.rfd_unlock_multiplayer
                && tenchu_rfd::campaign::multiplayer_stage(mission.stage).is_some()
            {
                game.start_solo_multiplayer(mission)?;
            } else {
                game.start_mission(mission)?;
            }
        }
        self.replace_game(game, selection.is_some());
        Ok(())
    }

    fn title_game(&self, save: Option<Vec<u8>>) -> Result<Game> {
        let disc = crate::source::open_disc(&self.path)?;
        let mut game = Game::open(disc, save, Box::<tenchu_rfd::Xmv>::default())?;
        game.set_sound_library(crate::audio::library::runtime());
        game.advance_to_title()?;
        Ok(game)
    }

    fn select_campaign(&mut self, id: u64) -> Result<()> {
        let path = self.panel.campaigns.path(id)?;
        let save = load(&path)?;
        if save
            .as_deref()
            .is_some_and(|bytes| !tenchu_rfd::valid_save(bytes))
        {
            return Err("Invalid Return from Darkness save".into());
        }
        let game = self.title_game(save)?;
        self.panel.campaigns.activate(id)?;
        self.save_path = path;
        self.panel.open = false;
        self.replace_game(game, false);
        Ok(())
    }

    fn replace_game(&mut self, game: Game, practice: bool) {
        self.end_randomizer();
        self.stop_preview();
        self.game = game;
        self.reset_game(practice);
    }

    fn reset_game(&mut self, practice: bool) {
        self.reports.reset();
        self.clear_history();
        self.apply_players();
        self.quick.practicing = practice;
        self.practice
            .reset(&mut self.game, &self.settings, &mut self.debug);
        self.debug.return_camera();
        self.inspection = Default::default();
        self.environment = Default::default();
        self.reset_drawing = true;
        self.paused = false;
        self.step = false;
        self.launcher = false;
        self.reset_input();
    }

    fn tick_environment(&mut self) {
        let advanced = self
            .environment
            .advance(&self.game, &self.settings, &self.artwork);
        self.inspection
            .cinematic
            .advance(&self.game, &self.settings);
        let settings = &self.settings.graphics.weather;
        let weather = &mut self.environment.weather;
        let active = !self.settings.retro
            && settings.mode != settings::WeatherMode::Original
            && matches!(self.game.state().mode, 3 | 5);
        self.game.replace_thunder(active);
        if let Some(audio) = &mut self.audio {
            let audible = active && self.game.state().flags & (1 << 31) == 0;
            let mut bed = if audible {
                weather.ambience(settings)
            } else {
                Default::default()
            };
            let volume = self.game.effects_volume();
            bed.rain *= volume;
            bed.wind *= volume;
            let cue = weather.thunder().filter(|_| advanced).map(|mut c| {
                c.strength *= volume;
                c
            });
            audio.weather(bed, audible && settings.mode.may_thunder(), cue);
        }
    }

    fn notice(&mut self, message: String) {
        if self.panel.open {
            self.panel.notice = message;
        } else {
            self.message = Some((message, Instant::now()));
        }
    }

    fn save_settings(&mut self) {
        if let Err(e) = self
            .store
            .write(&self.randomizer.persistent(&self.settings))
        {
            self.notice(e);
        }
    }

    fn reset_input(&mut self) {
        self.touch.clear();
        self.controls.touch(Default::default());
        self.debug.looking = false;
        self.controls.clear();
        self.last = Instant::now();
        self.clock.discard_host_backlog();
        self.music_clock.discard_host_backlog();
        if let Some(audio) = &mut self.audio {
            audio.configure(PcmMode::Paused, self.settings.volume);
        }
    }

    fn toggle(&mut self) {
        self.panel.touch_controls = false;
        self.panel.model_picker = false;
        self.panel.campaigns.open = false;
        self.panel.open = !self.panel.open;
        if self.panel.open {
            inspection::catalog(&self.game, &mut self.panel);
        }
        self.launcher = false;
        self.presets.open = false;
        self.controls.close_editor();
        self.reset_input();
    }

    fn title(&self) -> bool {
        !self.multiplayer.active()
            && !self.launcher
            && !self.randomizer.open()
            && !self.panel.open
            && self.game.state().mode == 1
            && self.game.state().title_phase == 1
    }

    fn holding_death(&self) -> bool {
        self.settings.wait_after_death && self.game.death_waiting()
    }

    fn finish_death(&mut self) {
        self.game.finish_death();
        self.reset_input();
    }

    #[cfg(target_os = "android")]
    fn system_back(&mut self, events: &ActiveEventLoop) {
        if self.title() {
            events.exit();
            return;
        }
        let key = if self.panel.open
            || self.randomizer.open()
            || self.launcher
            || self.benchmarks.active()
            || self.debug.camera.is_some()
        {
            KeyCode::Escape
        } else {
            KeyCode::F1
        };
        self.keyboard(key, true, false);
    }

    fn keyboard(&mut self, key: KeyCode, pressed: bool, repeat: bool) {
        if self.multiplayer.active() {
            if pressed
                && !repeat
                && (key == KeyCode::F1 || self.multiplayer.open && key == KeyCode::Escape)
            {
                self.multiplayer.open = !self.multiplayer.open;
                self.reset_input();
            } else if !self.multiplayer.open && !repeat {
                self.controls.key(key, pressed);
            }
            return;
        }
        if self.reports.dialog.active() {
            return;
        }
        if self.benchmarks.active() {
            if pressed && !repeat && matches!(key, KeyCode::Escape | KeyCode::F1) {
                self.benchmarks.cancel("Cancelled by user");
                self.reset_input();
            }
            return;
        }
        if !pressed {
            self.controls.key(key, false);
            return;
        }
        if self.controls.capturing() {
            if !repeat {
                self.controls.editor_key(key);
            }
            return;
        }
        if repeat {
            return;
        }
        if self.panel.combat_sounds.open {
            if matches!(key, KeyCode::Escape | KeyCode::F1) {
                self.close_audio();
                if key == KeyCode::F1 {
                    self.toggle();
                }
            }
            return;
        }
        match key {
            KeyCode::F7 => self.toggle_randomizer(),
            KeyCode::Escape if self.randomizer.open() => self.toggle_randomizer(),
            _ if self.randomizer.open() => {}
            KeyCode::ArrowLeft | KeyCode::ArrowRight if self.title() => {
                self.destination = Some(Destination::Darkness.adjacent(key == KeyCode::ArrowRight));
            }
            KeyCode::F1 => self.toggle(),
            KeyCode::Escape if self.panel.open => {
                if self.panel.touch_controls {
                    self.panel.touch_controls = false;
                } else if self.panel.model_picker {
                    self.panel.model_picker = false;
                } else if self.panel.campaigns.open {
                    self.panel.campaigns.open = false;
                } else if self.controls.editor.open {
                    self.controls.close_editor();
                } else if self.presets.open {
                    self.presets.open = false;
                } else if !self.panel.search.clear() {
                    self.toggle();
                }
            }
            _ if self.panel.campaigns.open => {}
            KeyCode::Escape if self.launcher => {
                self.launcher = self.quick.back_from_waves();
                self.reset_input();
            }
            KeyCode::Escape => {
                self.cancel_tool();
            }
            KeyCode::F2 => {
                if let Err(error) = self.debug.toggle_inspection_camera(&self.game) {
                    self.notice(error);
                }
                self.reset_input();
            }
            KeyCode::F12 if self.control => self.rewind_action(settings::overlay::Edit::Change(
                settings::menu::Item::Rewind,
                1,
            )),
            KeyCode::F3 => {
                if !self.resume_preview() {
                    return;
                }
                self.paused = !self.paused;
                self.reset_input();
            }
            KeyCode::F4 => {
                if !self.resume_preview() {
                    return;
                }
                self.step = true;
                self.paused = true;
            }
            KeyCode::F6 => {
                self.launcher = !self.launcher;
                self.panel.model_picker = false;
                self.panel.campaigns.open = false;
                self.controls.close_editor();
                self.presets.open = false;
                self.panel.open = false;
                self.reset_input();
            }
            KeyCode::F8 => {
                self.settings.retro = !self.settings.retro;
                self.save_settings();
            }
            KeyCode::F9 => self.screenshot = true,
            KeyCode::F11 | KeyCode::F12 => self.state_action(key == KeyCode::F11),
            KeyCode::F10 => {
                self.debug.photo_mode = !self.debug.photo_mode;
            }
            _ if self.launcher => self.quick_key(key),
            KeyCode::Enter | KeyCode::NumpadEnter if !self.panel.open && self.holding_death() => {
                self.finish_death();
            }
            _ if !self.panel.open => {
                self.controls.key(key, true);
            }
            _ => (),
        }
    }

    fn update(&mut self, now: Instant, time: &mut CpuFrame) -> Result<()> {
        if let Some(music) = &mut self.panel.combat_sounds.mission {
            music.poll();
            self.game.set_mission_music(music.clip());
        }
        if self.benchmarks.active() {
            self.last = now;
            return Ok(());
        }
        if let Some(result) = self.reports.dialog.poll() {
            match result {
                Ok(Some(notice)) => self.notice(notice),
                Ok(None) => {}
                Err(error) => self.notice(format!("Could not save diagnostic report. {error}")),
            }
            self.reset_input();
            return Ok(());
        }
        if self.reports.dialog.active() {
            return Ok(());
        }
        let elapsed = now.saturating_duration_since(self.last);
        self.last = now;
        self.elapsed += elapsed.as_secs_f32();
        self.frames += 1;
        if self.elapsed >= 0.5 {
            self.fps = self.frames as f32 / self.elapsed;
            self.frames = 0;
            self.elapsed = 0.;
        }
        let buttons = self.controls.poll(self.focused);
        if self.multiplayer.active() {
            time.gameplay = self.game.state().playing() && self.focused && !self.panel.open;
            self.update_room(elapsed);
            return Ok(());
        }
        if self.randomizer.open() {
            if let Some(crate::controls::Command::Menu(crate::campaign::Action::Back)) =
                crate::controls::gamepad_command(
                    buttons.menu_pressed,
                    false,
                    false,
                    self.settings.menu_buttons(),
                )
            {
                self.toggle_randomizer();
            }
        } else if self.panel.open {
            self.controller(buttons.menu_pressed);
        } else if self.launcher {
            self.quick_pad(buttons.menu_pressed);
        } else if self.holding_death() {
            use crate::{campaign::Action, controls};
            if let Some(controls::Command::Menu(Action::Start | Action::Confirm)) =
                controls::gamepad_command(
                    buttons.menu_pressed,
                    false,
                    false,
                    self.settings.menu_buttons(),
                )
            {
                self.finish_death();
                return Ok(());
            }
        } else if self.title() {
            use tenchu_core::input::{LEFT, RIGHT};
            if buttons.menu_pressed & (LEFT | RIGHT) != 0 {
                self.destination =
                    Some(Destination::Darkness.adjacent(buttons.menu_pressed & LEFT == 0));
            }
        }
        #[cfg(target_os = "android")]
        self.poll_recording();
        if self.update_preview(elapsed) {
            return Ok(());
        }
        self.game
            .set_multiplayer_unlocked(self.settings.rfd_unlock_multiplayer);
        let blocked = self.randomizer.open() || self.launcher || self.panel.open || !self.focused;
        let waiting = self.holding_death();
        let frozen = waiting && !self.settings.live_death_scene;
        let paused = frozen
            || self.randomizer.open()
            || self.paused
            || self.launcher
            || self.panel.campaigns.open
            || self.panel.combat_sounds.open
            || self.panel.open && self.settings.pause_in_menu
            || !self.focused && self.settings.pause_on_defocus;
        time.gameplay = self.game.state().playing() && !paused && !blocked && !waiting;
        let cinema = self.game.state().mode == 5 && !waiting;
        let loading = self.settings.rfd_fast_loading && self.game.state().loading_stage();
        let speed = if loading {
            0
        } else if cinema {
            self.settings.cutscene_speed
        } else {
            1
        };
        let factor = f64::from(self.debug.speed) * f64::from(speed) / 100.;
        let music = paused
            && !waiting
            && !self.launcher
            && !self.panel.combat_sounds.open
            && self.settings.music_while_paused
            && self.game.has_mission_music();
        let mode = if music {
            PcmMode::Music
        } else if paused || factor != 1. {
            PcmMode::Paused
        } else {
            PcmMode::Game
        };
        if let Some(audio) = &mut self.audio {
            audio.configure(mode, self.settings.volume);
        }
        let step = std::mem::take(&mut self.step) && !frozen;
        if music && !step {
            self.music_clock
                .elapse(elapsed.min(Duration::from_millis(250)));
            while self
                .music_clock
                .step_at_rate(tenchu_rfd::TICKS_PER_SECOND)
                .is_some()
            {
                self.game.advance_paused_music()?;
                if let Some(audio) = &self.audio {
                    audio.write(self.game.music_samples());
                }
            }
        } else {
            self.music_clock.discard_host_backlog();
        }
        if paused {
            self.clock.discard_host_backlog();
        } else if factor != 0. {
            self.clock
                .elapse(elapsed.min(Duration::from_millis(250)).mul_f64(factor));
        }
        self.tick_environment();
        let mut count = 0;
        while if step {
            count == 0
        } else {
            !paused
                && (factor == 0.
                    || self
                        .clock
                        .step_at_rate(tenchu_rfd::TICKS_PER_SECOND)
                        .is_some())
        } {
            if waiting {
                self.game.observe_death()?;
            } else {
                if self.settings.rfd_bleeding.enabled {
                    let held = self.controls.xbox_bandages();
                    for (player, port) in self.game.state().player_ports.into_iter().enumerate() {
                        let pressed = !(blocked || player == 0 && self.debug.camera.is_some())
                            && held.get(port as usize).copied().unwrap_or(false);
                        self.game.bandage_input(player, pressed);
                    }
                }
                let mut pads = self.controls.xbox_pads();
                let primary = self.game.state().player_ports[0] as usize;
                for (port, pad) in pads.iter_mut().enumerate() {
                    if (blocked || self.debug.camera.is_some() && primary == port)
                        && let Some(pad) = pad
                    {
                        *pad = Default::default();
                    }
                }
                self.play_camera(&pads, blocked);
                // The orbit reads physical motion above. The Xbox camera consumes
                // the emulated stick, including in the classic layout.
                if self.game.state().playing() {
                    for pad in pads.iter_mut().flatten() {
                        self.settings.navigation.xbox_camera(pad);
                    }
                }
                self.reports.record(self.game.state(), pads);
                self.game.tick(pads)?;
                if self.game.take_solo_request() {
                    self.quick.open_solo();
                    self.launcher = true;
                    self.reset_input();
                    break;
                }
            }
            self.tick_environment();
            if self.debug.show_trail && self.game.state().playing() {
                let path = &mut self.inspection.trail;
                let position = glam::Vec3::from(self.game.state().players[0].position);
                if path
                    .back()
                    .is_none_or(|last| last.distance_squared(position) > 25.)
                {
                    path.push_back(position);
                    if path.len() > 600 {
                        path.pop_front();
                    }
                }
            } else if !self.debug.show_trail {
                self.inspection.trail.clear();
            }
            if let Err(error) = self
                .practice
                .sync(&mut self.game, &self.settings, &mut self.debug)
            {
                self.notice(error);
            }
            if self.game.take_save_change() && !self.quick.practicing {
                store(&self.save_path, self.game.save())?;
            }
            let rewind = Instant::now();
            self.record_state();
            time.rewind += ms(rewind);
            if self.offer_next_roll() {
                break;
            }
            if self.quick.practicing
                && self.game.state().mode == 1
                && self.game.state().title_phase == 1
            {
                self.restart(None)?;
                break;
            }
            if let Some(audio) = &self.audio {
                audio.write(if music {
                    self.game.music_samples()
                } else {
                    self.game.samples()
                });
            }
            if self.game.exited() {
                self.quit = true;
                break;
            }
            if !waiting && self.holding_death() {
                self.reset_input();
                break;
            }
            count += 1;
            if (loading && !self.game.state().loading_stage())
                || (cinema && self.game.state().mode != 5 && speed != 1)
            {
                self.clock.discard_host_backlog();
                break;
            }
            // Loading ticks are cheap. Give them the full time slice while
            // keeping pause, focus and window events responsive.
            if (!loading && count >= 24)
                || factor == 0. && now.elapsed() >= Duration::from_millis(12)
            {
                break;
            }
        }
        self.environment.poses.alpha = if paused || step || factor == 0. || self.holding_death() {
            1.
        } else {
            self.clock
                .interpolation_at_rate(tenchu_rfd::TICKS_PER_SECOND)
        };
        self.camera_tick(elapsed.as_secs_f32(), blocked);
        let gains = if paused || blocked || self.holding_death() || !self.settings.frontend.rumble {
            [0.; 4]
        } else {
            self.game
                .pulses()
                .map(|pulse| self.settings.vibration.xbox_gain(pulse))
        };
        self.controls.xbox_feedback(*self.game.motors(), gains);
        Ok(())
    }
}

pub(super) struct Application {
    session: Session,
    view: Option<view::View>,
    pub(super) error: Option<String>,
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        #[cfg(target_os = "android")]
        crate::android::preparing_graphics(true);
        let view = pollster::block_on(view::View::new(events, &self.session.settings));
        #[cfg(target_os = "android")]
        crate::android::preparing_graphics(false);
        match view {
            Ok(view) => {
                self.session.samples.clone_from(&view.gpu.samples);
                self.view = Some(view);
                self.session.reset_input();
            }
            Err(e) => {
                self.error = Some(e);
                events.exit();
            }
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        if self.session.multiplayer.client.is_some() {
            self.session.room_action(super::multiplayer::Event::Leave);
        }
        self.session.reset_input();
        self.view = None;
    }
    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        if id != view.window.id() {
            return;
        }
        let session = &mut self.session;
        if let WindowEvent::Touch(touch) = &event
            && view.touch(session, touch)
        {
            return;
        }
        let response = view.state.on_window_event(&view.window, &event);
        if !response.consumed && !session.multiplayer.active() && !session.benchmarks.active() {
            session.camera_event(&event, view.window.inner_size().into());
        }
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::ModifiersChanged(modifiers) => {
                session.control = modifiers.state().control_key()
            }
            WindowEvent::Resized(_) if session.benchmarks.running() => {
                session.benchmarks.cancel("Window size changed");
            }
            WindowEvent::Focused(focused) => {
                if !focused && session.benchmarks.running() {
                    session.benchmarks.cancel("Window lost focus");
                }
                if !focused {
                    session.control = false;
                }
                session.focused = focused;
                session.reset_input();
            }
            // NativeActivity can deliver system Back as a key instead of
            // calling onBackPressed. The Xbox pad's Back remains a game input.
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
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    session.keyboard(key, event.state == ElementState::Pressed, event.repeat);
                }
            }
            WindowEvent::RedrawRequested => {
                #[cfg(target_os = "android")]
                if crate::android::take_back() {
                    session.system_back(events);
                    if events.exiting() {
                        return;
                    }
                }
                session.crash_frame(|| view.crash_display(session));
                let start = Instant::now();
                let mut time = CpuFrame::default();
                let result = session.update(start, &mut time).and_then(|()| {
                    time.simulation = (ms(start) - time.rewind).max(0.);
                    view.draw(session, &mut time)
                });
                session.performance.record_at(start, time, None);
                if let Err(e) = result {
                    self.error = Some(format!("RFD tick {}: {e}", session.game.state().total));
                    events.exit();
                }
                if session.quit {
                    events.exit();
                }
            }
            _ => (),
        }
    }
    fn device_event(
        &mut self,
        _: &ActiveEventLoop,
        _: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        if let winit::event::DeviceEvent::MouseMotion { delta: (dx, dy) } = event
            && !self.session.multiplayer.active()
            && !self.session.benchmarks.active()
        {
            self.session.look(dx, dy);
        }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(view) = &self.view {
            view.window.request_redraw();
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.session.reset_input();
        // Join egui's clipboard worker while winit still owns the Wayland display.
        self.view = None;
    }
}

impl Application {
    pub(super) fn new(path: PathBuf, disc: Disc, quick: bool, title: bool) -> Result<Self> {
        Ok(Self {
            session: Session::new(path, disc, quick, title)?,
            view: None,
            error: None,
        })
    }
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn check_title(&mut self) -> std::sync::Weak<winit::window::Window> {
        assert!(self.session.title());
        self.session.keyboard(KeyCode::ArrowRight, true, false);
        assert_eq!(self.destination(), Some(Destination::Kurenai));
        self.session.keyboard(KeyCode::ArrowRight, false, false);
        let view = self.view.as_mut().unwrap();
        let session = &mut self.session;
        session.controls.check_connection();
        let time = &mut CpuFrame::default();
        view.draw(session, time).unwrap();
        let tick = session.game.state().total;
        session.toggle();
        for page in settings::menu::Page::ALL {
            session.panel.select_page(page);
            if page == settings::menu::Page::PlayerModel {
                session.cast.load(&mut session.panel, true);
                view.draw(session, time).unwrap();
                session.screenshot = std::env::var_os("TENCHU_SETTINGS_REVIEW").is_some()
                    && std::env::var_os("TENCHU_SCREENSHOTS").is_some();
            }
            view.draw(session, time).unwrap();
        }
        assert_eq!(session.game.state().total, tick);
        session.toggle();
        session.toggle_randomizer();
        let setup = session.randomizer.editor.setup.clone();
        for tab in 0..=6 {
            session.randomizer.editor.stage_showcase(&setup, Some(tab));
            view.draw(session, time).unwrap();
        }
        session.toggle_randomizer();
        assert_eq!(session.game.state().total, tick);
        session.launcher = true;
        view.draw(session, time).unwrap();
        assert_eq!(session.game.state().total, tick);
        session
            .restart(Some(tenchu_rfd::campaign::Mission::default()))
            .unwrap();
        assert!(session.quick.practicing);
        assert_eq!(session.game.state().title_phase, 100);
        view.draw(session, time).unwrap();
        session.restart(None).unwrap();
        assert!(!session.quick.practicing);
        assert!(session.title());
        view.draw(session, time).unwrap();
        std::sync::Arc::downgrade(&view.window)
    }

    pub(super) fn crash_report(&self) -> Result<Vec<u8>> {
        self.session
            .diagnostic_report(self.view.as_ref().map(|v| v.crash_display(&self.session)))
    }

    pub(super) fn switch_error(&mut self, message: String) {
        self.session.notice(message);
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn window(&self) -> Option<&winit::window::Window> {
        self.view.as_ref().map(|view| view.window.as_ref())
    }

    pub(super) fn destination(&mut self) -> Option<Destination> {
        self.session.destination.take()
    }
}

pub fn run(path: PathBuf, disc: Disc, quick: bool) -> Result<()> {
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    run_with_loop(path, disc, quick, events)
}

pub(crate) fn run_with_loop(
    path: PathBuf,
    disc: Disc,
    quick: bool,
    events: EventLoop<()>,
) -> Result<()> {
    let app = Application::new(path, disc, quick, false)?;
    crate::startup::remember(&app.session.path, crate::startup::Destination::Darkness);
    Current::Darkness(Box::new(app)).run(events)
}
