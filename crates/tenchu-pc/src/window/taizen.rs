//! Desktop boundary for Shinobi Taizen. The UMD runs at 30 ticks per second.
use crate::{
    controls::Controls,
    dialog::{Content, View},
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
    render::{Artwork, HEIGHT, WIDTH},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, WindowId},
};

mod artwork;
mod command;
mod media;
mod panel;
mod state;
pub(crate) use command::{Launch, audit, command};

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Settings {
    language: Language,
    slot: u8,
    smooth: bool,
    swap: bool,
    touch: crate::touch::Settings,
    muted: bool,
    wardrobe: tenchu_taizen::Wardrobe,
    imported: String,
    artwork: Option<PathBuf>,
    tracks: std::collections::BTreeMap<String, PathBuf>,
    integer_scale: bool,
}

fn optional(path: &Path) -> Result<Option<Vec<u8>>> {
    match storage::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn language_disc() -> Option<PathBuf> {
    std::env::var_os("TENCHU_ASSASSINS_DISC")
        .map(PathBuf::from)
        .or_else(|| startup::remembered_path(&UserFile::Assassins.path().ok()?))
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
    campaigns: crate::campaign_saves::Manager,
    paused: bool,
    step: bool,
    toast: Option<(Instant, String)>,
    fitted: Option<u8>,
    artwork: Artwork,
    controls: Controls,
    touch: crate::touch::Overlay,
    held_menu: u16,
    peer: Option<Game>,
    keyboard_first: bool,
    roster: super::roster::Roster,
    media: media::Media,
    mission_music: crate::audio::replacements::mission::Music,
    settings: Settings,
    page: Option<panel::Page>,
    notice: String,
    destination: Option<Destination>,
    texture: Option<egui::TextureHandle>,
    update: bool,
    mission: u8,
    character: Option<u8>,
    confirm: Option<usize>,
    close: bool,
    fullscreen: bool,
    capture: bool,
}

const PERIOD: Duration = Duration::from_nanos(1_000_000_000 / tenchu_taizen::TICK_RATE as u64);
impl Application {
    pub(super) fn new(mut assets: Assets, launch: Launch) -> Result<Self> {
        let mut settings: Settings = optional(&UserFile::TaizenSettings.path()?)?
            .map(|bytes| serde_json::from_slice(&bytes))
            .transpose()
            .map_err(|e| format!("Taizen preferences: {e}"))?
            .unwrap_or_default();
        settings.slot = settings.slot.min(4);
        let mut notice = String::new();
        if let Some(path) = launch.europe {
            assets.connect(Localization::open(source::open_disc(&path)?)?);
        } else if let Some(path) = language_disc() {
            match source::open_disc(&path).and_then(Localization::open) {
                Ok(eu) => assets.connect(eu),
                Err(e) => notice = format!("{}\n{e}", path.display()),
            }
        }
        if !assets.languages().contains(&settings.language) {
            notice = "Reconnect Time of the Assassins in F1 to use the saved language.".into();
            settings.language = Language::Japanese;
        }
        if let Some(language) = launch.language {
            settings.language = language;
        }
        let save_path = crate::campaign_saves::Catalog::active_path(state::TITLE.path()?)?;
        let saves = state::profile(&save_path)?;
        let mut game = boot(
            assets,
            settings.language,
            saves,
            launch.mission,
            launch.character,
            launch.quick,
        )?;
        game.set_wardrobe(settings.wardrobe)?;
        if let Some(path) = launch.artwork {
            settings.artwork = Some(path);
        }
        let artwork = match artwork::load(settings.artwork.as_deref()) {
            Ok(art) => art,
            Err(e) => {
                notice = e;
                Artwork::new()
            }
        };
        let page = if launch.quick {
            Some(panel::Page::Missions)
        } else if !notice.is_empty() {
            Some(panel::Page::Settings)
        } else {
            None
        };
        let mut session = Session {
            artwork,
            game,
            practice_mission: launch.mission,
            save_path,
            campaigns: Default::default(),
            paused: false,
            step: false,
            toast: None,
            fitted: None,
            controls: Controls::taizen(),
            touch: crate::touch::Overlay::ps2(),
            held_menu: 0,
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
            page,
            notice,
            destination: None,
            texture: None,
            update: true,
            mission: launch.mission.unwrap_or(0),
            character: launch.character,
            confirm: None,
            close: false,
            fullscreen: false,
            capture: false,
        };
        if let Err(e) = session.apply_character() {
            session.notice = e;
            session.page = Some(panel::Page::Settings);
        }
        Ok(Self {
            view: None,
            session,
            next: Instant::now(),
            focused: true,
            error: None,
        })
    }
    pub(super) fn destination(&mut self) -> Option<Destination> {
        self.session.destination.take()
    }
    pub(super) fn switch_error(&mut self, message: String) {
        self.session.notice = message;
        self.session.page = Some(panel::Page::Settings);
    }
    pub(super) fn crash_report(&self) -> Result<Vec<u8>> {
        let g = &self.session.game;
        Ok(format!(
            "Shinobi Taizen ULJS-00018, {} frame {}, in mission {}",
            g.language().name(),
            g.frame(),
            g.playing()
        )
        .into_bytes())
    }
    fn toggle(&mut self, p: panel::Page) {
        if self.session.campaigns.open {
            self.session.campaigns.open = false;
            return;
        }
        if self.session.game.save_request().is_some() {
            return;
        }
        self.session.page = (self.session.page != Some(p)).then_some(p);
        self.session.controls.clear();
    }
    fn inputs(&mut self) -> [Input; 2] {
        let s = &mut self.session;
        s.controls.poll(self.focused);
        let pads = s.controls.kurenai_pads();
        let mut inputs = std::array::from_fn(|i| {
            let pad = pads[i].unwrap_or_default();
            let game = if i == 0 {
                &s.game
            } else {
                s.peer.as_ref().unwrap_or(&s.game)
            };
            let [x, y] = pad.left;
            let raw = pad.buttons.swap_bytes();
            // The PSP has one shoulder button per side. Accept both pairs.
            let mut bits = (raw & !0xc00) | ((raw & 0xc00) >> 2);
            if game.menu_controls() {
                if y < 52 {
                    bits |= 16
                } else if y > 202 {
                    bits |= 64
                }
                if x < 52 {
                    bits |= 128
                } else if x > 202 {
                    bits |= 32
                }
                if s.settings.swap ^ game.european_buttons() {
                    bits = (bits & !0x6000) | ((bits & 0x2000) << 1) | ((bits & 0x4000) >> 1);
                }
            }
            Input {
                buttons: bits,
                x,
                y,
            }
        });
        if s.controls.held(KeyCode::Enter) {
            inputs[0].buttons |= if s.game.at_title() { 8 } else { 0x2000 }
        }
        if s.controls.held(KeyCode::Backspace) {
            inputs[0].buttons |= 0x4000
        }
        inputs
    }
    fn menu_input(&mut self) {
        use tenchu_kurenai::input as pad;
        let s = &mut self.session;
        s.controls.poll(self.focused);
        if !self.focused || s.controls.editor.open || s.campaigns.open {
            return;
        }
        let buttons = s.controls.kurenai_pads()[0].unwrap_or_default().buttons;
        let pressed = buttons & !s.held_menu;
        s.held_menu = buttons;
        if pressed & (pad::CIRCLE | pad::R3) != 0 {
            if s.confirm.take().is_none() {
                s.game.select_save(None);
                s.page = None;
            }
            s.controls.clear();
            return;
        }
        let Some(view) = self.view.as_mut() else {
            return;
        };
        let events = &mut view.input.egui_input_mut().events;
        let mut key = |key, shift| {
            for pressed in [true, false] {
                events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers {
                        shift,
                        ..Default::default()
                    },
                });
            }
        };
        if pressed & (pad::UP | pad::LEFT) != 0 {
            key(egui::Key::Tab, true);
        }
        if pressed & (pad::DOWN | pad::RIGHT) != 0 {
            key(egui::Key::Tab, false);
        }
        if pressed & (pad::CROSS | pad::START) != 0 {
            key(egui::Key::Enter, false);
        }
    }
    fn advance(&mut self) -> Result<()> {
        let now = Instant::now();
        self.session.mission_music.poll();
        #[cfg(target_os = "android")]
        if let Some(response) = crate::android::poll_file()
            && let Err(e) = response.and_then(|response| {
                if let Some(error) = response.error {
                    return Err(error);
                }
                if let Some(path) = response.path
                    && response.kind == "rfd-music"
                {
                    self.session.mission_music.import(&path, response.name)?;
                }
                Ok(())
            })
        {
            self.session.notice = e;
        }
        if !self.focused
            || self.session.page.is_some()
            || self.session.game.save_request().is_some()
        {
            self.menu_input();
            self.next = now + PERIOD;
            return Ok(());
        }
        for _ in 0..4 {
            if self.next > now {
                break;
            }
            self.next += PERIOD;
            let [input, second] = self.inputs();
            // R3 has no PSP counterpart. Keep the native overlay reachable
            // on a controller without taking a gameplay chord away.
            if input.buttons & 4 != 0 {
                self.toggle(panel::Page::Settings);
                self.session.held_menu = tenchu_kurenai::input::R3;
                break;
            }
            self.session.held_menu = 0;
            let s = &mut self.session;
            if s.paused && !std::mem::take(&mut s.step) {
                self.next = now + PERIOD;
                break;
            }
            s.media
                .advance(&mut s.game, input, &s.settings, &s.mission_music)?;
            if !s.settings.imported.is_empty()
                && s.game
                    .player_character()
                    .is_some_and(|id| Some(id) != s.fitted)
                && let Err(e) = s.apply_character()
            {
                s.notice = e;
                s.page = Some(panel::Page::Settings);
                break;
            }
            if let Some(peer) = &mut s.peer {
                peer.tick(second)?;
                peer.take_movie();
                if peer.save_request().is_some() {
                    peer.select_save(None);
                }
            }
            s.update = true;
            s.persist()?;
            if s.paused {
                self.next = now + PERIOD;
                break;
            }
            if s.game.save_request().is_some() {
                self.session.controls.clear();
                break;
            }
        }
        if self.next < now {
            self.next = now + PERIOD;
        }
        Ok(())
    }
}

impl Session {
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
        storage::atomic_write(
            &UserFile::TaizenSettings.path()?,
            &serde_json::to_vec_pretty(&self.settings).map_err(|e| e.to_string())?,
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
            self.settings.language,
            saves,
            mission,
            self.character,
            true,
        )?;
        game.set_wardrobe(self.settings.wardrobe)?;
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
        self.page = None;
        self.notice.clear();
        if let Err(e) = self.apply_character() {
            self.notice = e;
            self.page = Some(panel::Page::Settings);
        }
        self.update = true;
    }
}
impl Content for Session {
    fn paint(&mut self, ctx: &egui::Context) -> bool {
        if self.update || self.texture.is_none() {
            self.update = false;
            let render;
            let split;
            let pixels = if let Some(frame) = self.media.frame() {
                frame
            } else {
                render = self.game.render_with(&self.artwork);
                &render
            };
            let (pixels, width) = if let Some(peer) = &self.peer {
                let other = peer.render_with(&self.artwork);
                split = pixels
                    .chunks_exact(WIDTH * 4)
                    .zip(other.chunks_exact(WIDTH * 4))
                    .flat_map(|(a, b)| a.iter().chain(b).copied())
                    .collect::<Vec<u8>>();
                (&split[..], WIDTH * 2)
            } else {
                (pixels, WIDTH)
            };
            let frame = egui::ColorImage::from_rgba_unmultiplied([width, HEIGHT], pixels);
            let opts = if self.settings.smooth {
                egui::TextureOptions::LINEAR
            } else {
                egui::TextureOptions::NEAREST
            };
            if let Some(t) = &mut self.texture {
                t.set(frame, opts)
            } else {
                self.texture = Some(ctx.load_texture("Taizen", frame, opts))
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::BLACK))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let width = self.texture.as_ref().unwrap().size()[0] as f32;
                let mut factor = (rect.width() / width).min(rect.height() / HEIGHT as f32);
                if self.settings.integer_scale {
                    let scale = ctx.pixels_per_point();
                    if factor * scale > 1. {
                        factor = (factor * scale).floor() / scale;
                    }
                }
                let area = egui::Rect::from_center_size(
                    rect.center(),
                    egui::vec2(width, HEIGHT as f32) * factor,
                );
                ui.painter().image(
                    self.texture.as_ref().unwrap().id(),
                    area,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                    egui::Color32::WHITE,
                );
            });
        let tools =
            self.page.is_some() || self.game.save_request().is_some() || self.controls.editor.open;
        let mode = if self.game.menu_controls() {
            crate::touch::Mode::Menus
        } else {
            crate::touch::Mode::Gameplay
        };
        self.touch
            .layout(ctx.screen_rect(), self.settings.touch, mode, tools, false);
        self.controls.touch(self.touch.sample());
        self.touch.paint(ctx, self.settings.touch);
        if self.campaigns.open {
            if let Some(id) = self.campaigns.show(ctx, &self.notice)
                && let Err(e) = self.activate(id)
            {
                self.notice = e;
            }
        } else if self.controls.editor.open {
            self.controls.show_bindings(ctx);
        } else {
            self.menu(ctx);
        }
        self.close
    }
}
impl ApplicationHandler for Application {
    fn resumed(&mut self, e: &ActiveEventLoop) {
        if self.view.is_none() {
            match View::new(
                e,
                "Tenchu Shinobi Taizen · F1 Settings · F6 Missions",
                [960., 544.],
            ) {
                Ok(v) => self.view = Some(v),
                Err(err) => {
                    self.error = Some(err.to_string());
                    e.exit()
                }
            }
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.view = None;
        self.session.texture = None;
    }
    fn about_to_wait(&mut self, e: &ActiveEventLoop) {
        if Instant::now() >= self.next
            && let Some(view) = &self.view
        {
            view.window.request_redraw();
        }
        e.set_control_flow(ControlFlow::WaitUntil(self.next));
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
                    Some(Action::Settings) => self.toggle(panel::Page::Settings),
                    Some(Action::QuickMenu) => self.toggle(panel::Page::Missions),
                    Some(Action::Back) => {
                        self.session.game.select_save(None);
                        self.session.page = None;
                        self.session.confirm = None;
                    }
                    Some(Action::Pause) => {
                        self.session.controls.key(KeyCode::KeyP, true);
                        self.session.controls.key(KeyCode::KeyP, false);
                    }
                    _ => {}
                }
                return;
            }
        }
        if view.input.on_window_event(&view.window, &event).repaint {
            view.window.request_redraw()
        }
        match event {
            WindowEvent::CloseRequested => e.exit(),
            WindowEvent::Focused(f) => {
                self.focused = f;
                self.session.touch.clear();
                self.session.controls.clear();
                self.next = Instant::now();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    let down = event.state == ElementState::Pressed;
                    if self.session.controls.editor.open {
                        if down && !event.repeat {
                            self.session.controls.editor_key(key);
                        }
                        return;
                    }
                    if down && !event.repeat {
                        if self.session.campaigns.open || self.session.game.save_request().is_some()
                        {
                            return;
                        }
                        match key {
                            KeyCode::F1 | KeyCode::Escape => self.toggle(panel::Page::Settings),
                            KeyCode::F3 | KeyCode::F4 => {
                                let s = &mut self.session;
                                s.page = None;
                                s.step = key == KeyCode::F4;
                                s.paused = s.step || !s.paused;
                                self.next = Instant::now();
                            }
                            KeyCode::F6 => self.toggle(panel::Page::Missions),
                            KeyCode::F8 => {
                                self.session.settings.smooth = !self.session.settings.smooth;
                                if let Err(error) = self.session.settings_changed() {
                                    self.session.notice = error;
                                }
                                self.session.update = true;
                            }
                            KeyCode::F9 => self.session.capture = true,
                            KeyCode::F11 | KeyCode::F12 => {
                                self.session.state_slot(key == KeyCode::F11)
                            }
                            _ => {}
                        }
                    }
                    if self.session.page.is_none() && self.session.game.save_request().is_none() {
                        self.session.controls.key(key, down);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let result = self.advance().and_then(|_| {
                    let view = self.view.as_mut().unwrap();
                    let s = &mut self.session;
                    if std::mem::take(&mut s.fullscreen) {
                        let win = &view.window;
                        win.set_fullscreen(
                            win.fullscreen()
                                .is_none()
                                .then_some(Fullscreen::Borderless(None)),
                        );
                    }
                    if std::mem::take(&mut s.capture) {
                        command::capture(&s.game, &s.artwork)?;
                    }
                    let close = view.draw(s)?;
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
            _ => {}
        }
    }
}
#[cfg(test)]
impl Application {
    pub(super) fn check_title(&mut self) -> std::sync::Weak<winit::window::Window> {
        self.session.game.quick_title().unwrap();
        let view = self.view.as_mut().unwrap();
        view.draw(&mut self.session).unwrap();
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
        let id = &self.settings.imported;
        if id.is_empty() {
            self.fitted = None;
            self.game.set_imported_character(None);
            return Ok(());
        }
        let roster = self
            .roster
            .load(Destination::Taizen, true)
            .ok_or("Character library unavailable")?;
        let player = self
            .game
            .player_character()
            .or(self.character)
            .unwrap_or_else(|| Game::story_character(self.mission));
        let target = self.game.character(player)?.mesh.inverse_bind;
        let (_, character) = roster.fitted_model(id, target)?;
        self.fitted = Some(player);
        self.game.set_imported_character(Some(character));
        Ok(())
    }
}

impl Session {
    fn multiplayer(&mut self) -> Result<()> {
        self.persist()?;
        let new = || Game::new(self.game.assets().clone(), self.settings.language);
        let mut left = new()?;
        let mut right = new()?;
        left.set_wardrobe(self.settings.wardrobe)?;
        right.set_wardrobe(self.settings.wardrobe)?;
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
        self.page = None;
        self.update = true;
        self.apply_character()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
