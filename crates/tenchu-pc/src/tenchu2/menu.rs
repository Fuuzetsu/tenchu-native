#[cfg(not(target_arch = "wasm32"))]
pub use super::discs::{connect, disc_path, known_discs, remember};
use tenchu_assets::tenchu2::{Edition, layout::Layout};

mod launcher;
#[cfg(not(target_arch = "wasm32"))]
mod storage;
mod theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Game {
    Gaisen,
    Tenchu2(Edition),
    #[cfg(not(target_arch = "wasm32"))]
    Stages(crate::darkness::Edition),
}

#[cfg(not(target_arch = "wasm32"))]
impl Game {
    fn name(self) -> &'static str {
        match self {
            Self::Gaisen => "Shinobi Gaisen",
            Self::Tenchu2(edition) => edition.name(),
            Self::Stages(edition) => edition.name(),
        }
    }
}

pub struct Menu {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) remove_on_exit: Option<crate::disc_storage::Entry>,
    #[cfg(not(target_arch = "wasm32"))]
    storage: Option<storage::Storage>,
    #[cfg(not(target_arch = "wasm32"))]
    kurenai_connected: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub darkness: crate::darkness::menu::Menu,
    pub open: bool,
    pub title: bool,
    pub path: String,
    pub notice: String,
    pub character: i16,
    pub map: usize,
    pub sequence: Option<usize>,
    pub guard: Option<i16>,
    pub source_models: bool,
    pub music: Option<usize>,
    pub theme: crate::audio::theme::Theme,
    pub theme_notice: String,
    pub music_tracks: usize,
    pub maps: Vec<usize>,
    pub layouts: Vec<Layout>,
    #[cfg(not(target_arch = "wasm32"))]
    pub connected: String,
    pub discs: Vec<(Game, String)>,
    pub selected: Game,
    patrol_sources: Vec<tenchu_assets::tenchu1::Edition>,
    patrol_source: Option<tenchu_assets::tenchu1::Edition>,
    patrol_preview: Option<(
        tenchu_assets::tenchu1::Edition,
        tenchu_assets::Result<tenchu_core::progress::Progress>,
    )>,
    pub sandbox: bool,
    pub gaisen_t2: bool,
    pub gaisen_hero: usize,
    pub gaisen_water_depth: i16,
    initialized: bool,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            remove_on_exit: None,
            #[cfg(not(target_arch = "wasm32"))]
            storage: None,
            #[cfg(not(target_arch = "wasm32"))]
            kurenai_connected: false,
            #[cfg(not(target_arch = "wasm32"))]
            darkness: Default::default(),
            open: false,
            title: false,
            path: String::new(),
            notice: String::new(),
            character: 0,
            map: 0,
            sequence: None,
            guard: Some(0x10),
            source_models: true,
            music: None,
            theme: Default::default(),
            theme_notice: String::new(),
            music_tracks: 0,
            maps: Vec::new(),
            layouts: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            connected: String::new(),
            discs: Vec::new(),
            selected: Game::Gaisen,
            patrol_sources: Vec::new(),
            patrol_source: None,
            patrol_preview: None,
            sandbox: false,
            gaisen_t2: false,
            gaisen_hero: 0,
            gaisen_water_depth: tenchu_assets::tenchu2::collision::Gaisen::DEFAULT_WATER_DEPTH,
            initialized: false,
        }
    }
}

pub enum Event {
    #[cfg(not(target_arch = "wasm32"))]
    Darkness(crate::darkness::menu::Event),
    #[cfg(not(target_arch = "wasm32"))]
    DarknessTitle,
    #[cfg(not(target_arch = "wasm32"))]
    KurenaiTitle,
    Open,
    Close,
    Browse,
    #[cfg(not(target_arch = "wasm32"))]
    RemoveDisc(crate::disc_storage::Entry),
    Connect,
    Play,
    ImportTheme,
    RemoveTheme,
    ThemeEnabled(bool),
    ThemeFallback(Option<usize>),
    MissionSelection,
    Select(Game),
    Options(crate::session::Options),
    Gaisen(bool),
    GaisenTenchu2,
    Quick,
    #[cfg(not(target_arch = "wasm32"))]
    Title,
}

impl Menu {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn close_storage(&mut self) {
        self.storage = None;
    }

    pub fn imported(&self) -> bool {
        self.selected == Game::Gaisen && self.gaisen_t2 && !cfg!(target_arch = "wasm32")
    }

    pub fn japanese_disc(&self) -> Option<&str> {
        self.disc(Game::Tenchu2(Edition::Japan))
    }

    pub fn disc(&self, game: Game) -> Option<&str> {
        self.discs
            .iter()
            .find(|(known, _)| *known == game)
            .map(|(_, path)| path.as_str())
    }

    pub fn native(&self) -> bool {
        self.selected == Game::Tenchu2(Edition::Japan) && !self.sandbox
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<Event> {
        if !self.open {
            return None;
        }
        if self.title {
            return self.title_import(ctx);
        }
        let mut event = None;
        let mut open = true;
        let width = (ctx.screen_rect().width() - 32.0).clamp(240.0, 540.0);
        egui::Window::new("Connect game discs")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(width)
            .default_height((ctx.screen_rect().height() - 70.0).clamp(160.0, 650.0))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .max_width(width)
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                #[cfg(not(target_arch = "wasm32"))]
                crate::ui::theme::style(ui);
                let list_height = (ctx.screen_rect().height() - 124.0).clamp(100.0, 600.0);
                egui::ScrollArea::vertical()
                    .max_height(list_height)
                    .show(ui, |ui| {
                        #[cfg(target_arch = "wasm32")]
                        ui.label(
                            "Use the desktop or Android app to connect additional game discs.",
                        );
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            if self.storage.is_some() {
                                if !self.notice.is_empty() {
                                    ui.label(&self.notice);
                                }
                                event = self.manage_discs(ui);
                            } else {
                                event = self.connect_discs(ui);
                            }
                        }
                    });
                #[cfg(not(target_arch = "wasm32"))]
                if self.storage.is_none() {
                    ui.separator();
                    if ui.button("Back to launcher").clicked() {
                        event = Some(Event::Close);
                    }
                }
            });
        if !open {
            event = Some(Event::Close);
        }
        event
    }

    fn title_import(&mut self, ctx: &egui::Context) -> Option<Event> {
        let mut event = None;
        ctx.layer_painter(egui::LayerId::background()).rect_filled(
            ctx.screen_rect(),
            0.0,
            egui::Color32::BLACK,
        );
        egui::Window::new("Tenchu 2")
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .max_width((ctx.screen_rect().width() - 32.0).clamp(240.0, 520.0))
            .show(ctx, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                ui.label("Import your Japanese Tenchu 2 disc to open its title menu and campaign.");
                ui.add(
                    egui::TextEdit::singleline(&mut self.path)
                        .hint_text("CUE, disc folder or archive path"),
                );
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Browse…").clicked() {
                        event = Some(Event::Browse);
                    }
                    if ui.button("Import disc").clicked() {
                        event = Some(Event::Connect);
                    }
                });
                if !self.notice.is_empty() {
                    ui.label(&self.notice);
                }
                ui.separator();
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Return from Darkness ▶").clicked() {
                    event = Some(Event::DarknessTitle);
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Tenchu Kurenai").clicked() {
                    event = Some(Event::KurenaiTitle);
                }
                if ui.button("◀ Shinobi Gaisen").clicked() {
                    event = Some(Event::Close);
                }
            });
        event
    }
}
