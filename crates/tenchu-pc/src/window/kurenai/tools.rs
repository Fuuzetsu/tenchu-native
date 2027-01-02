use super::{KeyCode as Key, Players, Session};
use crate::{
    campaign::Action,
    controls,
    debug::camera::Camera,
    settings::{
        self,
        menu::{Item, Row},
        overlay::Edit,
        runtime::Runtime,
    },
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::player::Hero};
use tenchu_kurenai::{
    menu::{Request, stage_label},
    mission::GameMode,
    player::View,
};

#[path = "quick_bags.rs"]
mod quick_bags;

const RUNTIME: Runtime = Runtime::Kurenai;

const MODE: usize = 0;
const STAGE: usize = 1;
const LAYOUT: usize = 2;
const DIFFICULTY: usize = 3;
const PLAYERS: usize = 4;
const LEAD: usize = 5;
const RIN: usize = 6;
const AYAME: usize = 7;
const FIRST_BAG: usize = 8;
const SECOND_BAG: usize = 9;
const LAUNCH: usize = 10;
const RETRY: usize = LAUNCH + 1;
const TITLE: usize = RETRY + 1;

pub(super) struct Launcher {
    request: Request,
    players: Players,
    lead: Option<Hero>,
    costumes: [Option<u8>; 2],
    bags: [tenchu_kurenai::practice::SupplyBag; 2],
    supply: Option<usize>,
    row: usize,
    scroll: bool,
}

impl Launcher {
    fn available(&self, row: usize) -> bool {
        match row {
            STAGE => self.request.mode != GameMode::Tutorial,
            LAYOUT | FIRST_BAG => self.request.episode < 18,
            SECOND_BAG => self.request.episode < 18 && self.players != Players::Solo,
            DIFFICULTY => !matches!(self.request.mode, GameMode::Tutorial | GameMode::Survival),
            _ => true,
        }
    }

    fn move_row(&mut self, by: usize) {
        loop {
            self.row = (self.row + by) % (TITLE + 1);
            if self.available(self.row) {
                self.scroll = true;
                return;
            }
        }
    }

    fn stage(&mut self, episode: u8) {
        let layout = if episode < 18 { self.request.layout } else { 0 };
        let mut request = Request::quick(episode, layout, self.lead).unwrap();
        if episode <= 31 {
            request.difficulty = self.request.difficulty;
        }
        self.request = request;
    }

    fn change(&mut self, by: i32) {
        let r = self.request;
        match self.row {
            MODE => {
                let start = match r.mode {
                    GameMode::BossPractice => 21,
                    GameMode::Survival => 34,
                    GameMode::Tutorial => 32,
                    _ => 0,
                };
                self.stage(settings::edit::cycle(start, &[0, 21, 34, 32], by));
            }
            STAGE => {
                let next = i32::from(r.episode) + by;
                self.stage(match r.mode {
                    GameMode::BossPractice => 21 + (next - 21).rem_euclid(11) as u8,
                    GameMode::Survival => {
                        settings::edit::cycle(r.episode, &tenchu_kurenai::menu::SURVIVAL_STAGES, by)
                    }
                    GameMode::Tutorial => return,
                    _ => next.rem_euclid(18) as u8,
                });
            }
            LAYOUT => self.request.layout = (i32::from(r.layout) + by).rem_euclid(3) as u8,
            DIFFICULTY => {
                self.request.difficulty = (i32::from(r.difficulty) + by).rem_euclid(3) as i16
            }
            PLAYERS => {
                self.players = settings::edit::cycle(
                    self.players,
                    &[Players::Solo, Players::Keyboard, Players::Controllers],
                    by,
                )
            }
            LEAD => {
                self.lead = if r.episode < 18 {
                    settings::edit::cycle(
                        self.lead,
                        &[None, Some(Hero::Rin), Some(Hero::Ayame)],
                        by,
                    )
                } else {
                    Some(r.hero.other())
                };
                self.stage(r.episode);
            }
            RIN | AYAME => {
                let i = self.row - RIN;
                let list = [None, Some(0), Some(1), Some(2), Some(3), Some(4)];
                let hero = if self.row == RIN {
                    Hero::Rin
                } else {
                    Hero::Ayame
                };
                let n = 1 + settings::menu::kurenai_outfits(hero).len();
                self.costumes[i] = settings::edit::cycle(self.costumes[i], &list[..n], by);
            }
            _ => (),
        }
    }

    fn outfit(&self, hero: Hero) -> String {
        self.costumes[hero as usize]
            .and_then(|n| settings::menu::kurenai_outfits(hero).get(usize::from(n)))
            .copied()
            .unwrap_or("Campaign")
            .into()
    }
}

impl Session {
    pub(super) fn menu_active(&self) -> bool {
        self.panel.open
            || self.benchmarks.active()
            || self.launcher.is_some()
            || self.multiplayer.active()
            || self.randomizer.open()
    }

    pub(super) fn open_launcher(&mut self) {
        self.panel.open = false;
        let current = self.campaign.quick_request();
        let lead = match current.mode {
            GameMode::AllMissions
            | GameMode::Survival
            | GameMode::BossPractice
            | GameMode::Tutorial => Some(current.hero),
            _ => None,
        };
        let mut request = Request::quick(current.episode, current.layout, lead).unwrap_or_default();
        if request.episode <= 31 {
            request.difficulty = current.difficulty;
        }
        self.launcher = Some(Launcher {
            request,
            lead,
            costumes: self.campaign.practice_costumes(),
            bags: self.campaign.practice_bags(),
            supply: None,
            row: if request.mode == GameMode::Tutorial {
                MODE
            } else {
                STAGE
            },
            scroll: false,
            players: if !self.campaign.coop {
                Players::Solo
            } else if self.controls.keyboard_first() {
                Players::Keyboard
            } else {
                Players::Controllers
            },
        });
        self.reset_input();
    }

    pub(super) fn close(&mut self) {
        self.close_audio();
        self.panel.open = false;
        self.panel.model_picker = false;
        self.panel.touch_controls = false;
        self.panel.layout_editor = None;
        self.panel.campaigns.open = false;
        self.presets.open = false;
        self.controls.close_editor();
        self.launcher = None;
        self.reset_input();
    }

    fn back(&mut self) {
        if let Some(launcher) = &mut self.launcher
            && launcher.supply.is_some()
        {
            launcher.pack_action(Action::Back);
            return;
        }
        if self.panel.combat_sounds.open {
            self.close_audio();
        } else if self.panel.model_picker {
            self.panel.model_picker = false;
        } else if self.panel.touch_controls {
            if self.panel.layout_editor.take().is_none() {
                self.panel.touch_controls = false;
            }
        } else if self.controls.editor.open {
            self.controls.close_editor();
        } else if self.panel.campaigns.open {
            self.panel.campaigns.open = false;
        } else if self.presets.open {
            self.presets.open = false;
        } else if self.menu_active() {
            if !self.panel.search.clear() {
                self.close();
            }
        } else if self.cancel_pick() {
            self.notice = None;
            self.reset_input();
        } else if self.debug.photo_mode {
            self.debug.photo_mode = false;
            self.reset_input();
        } else if self.debug.camera.is_some() || self.debug.camera_actor.is_some() {
            self.debug.return_camera();
            self.reset_input();
        } else {
            self.paused = !self.paused;
            self.reset_input();
        }
    }

    pub(super) fn key(&mut self, key: Key, pressed: bool) {
        if self.benchmarks.active() {
            if pressed && matches!(key, Key::Escape | Key::F1) {
                self.benchmarks.dismiss();
                self.reset_input();
            }
            return;
        }
        if self.multiplayer.active() {
            if pressed && (key == Key::F1 || self.multiplayer.open && key == Key::Escape) {
                self.multiplayer.open = !self.multiplayer.open;
                self.reset_input();
            } else if !self.multiplayer.open {
                self.controls.key(key, pressed);
            }
            return;
        }
        if self.panel.combat_sounds.open {
            if pressed && key == Key::Escape {
                self.close_audio();
            } else if pressed && key == Key::F1 {
                self.close();
            }
            return;
        }
        if pressed
            && !self.menu_active()
            && self.holding_death()
            && matches!(key, Key::Enter | Key::NumpadEnter)
        {
            self.confirm_death();
            return;
        }
        if pressed && self.controls.capturing() {
            self.controls.editor_key(key);
            return;
        }
        if self.randomizer.open() {
            if pressed && matches!(key, Key::Escape | Key::F7) {
                self.edit(Edit::Randomizer);
            }
            return;
        }
        if pressed && (key == Key::F7 || key == Key::F6 && self.randomizer.active()) {
            self.edit(Edit::Randomizer);
            return;
        }
        if pressed && key == Key::Escape {
            self.back();
            return;
        }
        if pressed && key == Key::F1 {
            if self.panel.open {
                self.close();
            } else {
                self.close();
                self.panel.open = true;
                self.panel.notice.clear();
            }
            return;
        }
        if pressed && key == Key::F6 {
            if self.launcher.is_some() {
                self.close();
            } else {
                self.close();
                self.open_launcher();
            }
            return;
        }
        if pressed && key == Key::F3 {
            self.paused = !self.paused;
            self.reset_input();
            return;
        }
        if pressed && key == Key::F4 {
            self.paused = true;
            self.debug.frame_step = true;
            return;
        }
        if self.menu_active() {
            return;
        }
        match (key, pressed) {
            (Key::F2, true) => self.edit(Edit::Change(Item::FreeCamera, 1)),
            (Key::F8, true) => self.edit(Edit::Change(Item::Retro, 1)),
            (Key::F9, true) => self.capture = true,
            (Key::F10, true) => self.edit(Edit::Change(Item::PhotoMode, 1)),
            (Key::F11, true) => self.edit(Edit::Change(Item::SaveState, 1)),
            (Key::F12, true) if self.control => self.edit(Edit::Change(Item::Rewind, 1)),
            (Key::F12, true) => self.edit(Edit::Change(Item::LoadState, 1)),
            _ => {
                self.controls.key(key, pressed);
            }
        }
    }

    fn launch_action(&mut self, action: Action) {
        let Some(launcher) = &mut self.launcher else {
            return;
        };
        if launcher.supply.is_some() {
            launcher.pack_action(action);
            return;
        }
        match action {
            Action::Confirm if matches!(launcher.row, FIRST_BAG | SECOND_BAG) => {
                launcher.supply = Some(0);
                launcher.scroll = true;
            }
            Action::Back => self.close(),
            Action::Up | Action::Down => {
                let by = if matches!(action, Action::Up) {
                    TITLE
                } else {
                    1
                };
                launcher.move_row(by);
                if launcher.row == RETRY && self.campaign.world().is_none() {
                    launcher.move_row(by);
                }
            }
            Action::Left => launcher.change(-1),
            Action::Right => launcher.change(1),
            Action::Start | Action::Confirm => {
                let players = launcher.players;
                let row = launcher.row;
                if row == RETRY && self.campaign.world().is_none() {
                    return;
                }
                let request = launcher.request;
                let costumes = launcher.costumes;
                let bags = launcher.bags;
                if let Err(e) = self.restore_death() {
                    self.notice = Some(e);
                    return;
                }
                let result = if row == TITLE {
                    self.campaign.main_menu()
                } else if row == RETRY {
                    self.campaign.retry()
                } else {
                    self.campaign
                        .launch_practice(request, players != Players::Solo, costumes, bags)
                };
                match result {
                    Ok(()) => {
                        self.clear_history();
                        self.pads = Default::default();
                        if row != RETRY {
                            self.campaign.coop = players != Players::Solo;
                            self.controls.reserve_keyboard(players == Players::Keyboard);
                        }
                        self.cancel_pick();
                        self.debug.return_camera();
                        self.debug.photo_mode = false;
                        self.paused = false;
                        self.notice = None;
                        self.close();
                    }
                    Err(error) => self.notice = Some(error),
                }
            }
            _ => (),
        }
    }

    pub(super) fn launcher_ui(&mut self, ctx: &egui::Context) {
        use egui::Key as K;
        for (key, action) in [
            (K::ArrowUp, Action::Up),
            (K::ArrowDown, Action::Down),
            (K::ArrowLeft, Action::Left),
            (K::ArrowRight, Action::Right),
            (K::Enter, Action::Confirm),
            (K::Space, Action::Confirm),
        ] {
            if ctx.input(|i| i.key_pressed(key)) {
                self.launch_action(action);
            }
        }
        let Some(launcher) = &mut self.launcher else {
            return;
        };
        let can_retry = self.campaign.world().is_some();
        let action = launcher.show(ctx, can_retry, self.notice.as_deref());
        if let Some(a) = action {
            self.launch_action(a);
        }
    }
}

impl Launcher {
    fn show(
        &mut self,
        ctx: &egui::Context,
        can_retry: bool,
        notice: Option<&str>,
    ) -> Option<Action> {
        let r = self.request;
        let mut action = None;
        crate::settings::surface::window(
            ctx,
            "Quick launcher · F6",
            "kurenai-launcher",
            [500., 570.],
        )
        .show(ctx, |ui| {
            let height = ui.available_height();
            let width = ui.available_width();
            if self.supply.is_some() {
                egui::ScrollArea::vertical()
                    .id_salt("supplies")
                    .max_height(height)
                    .show(ui, |ui| self.pack_ui(ui));
                return;
            }
            let footer = if can_retry { 139. } else { 106. };
            egui::ScrollArea::vertical()
                .id_salt("stages")
                .max_height((height - footer).max(42.))
                .show(ui, |ui| {
                    ui.label("Practice leaves campaign progress unchanged.");
                    ui.separator();
                    let gap = if width < 340. { 4. } else { 9. };
                    let value_width = (ui.available_width() - 160. - gap * 3.).max(84.);
                    egui::Grid::new("launch-fields")
                        .min_row_height(33.)
                        .spacing([gap, 6.])
                        .show(ui, |ui| {
                            for (i, (name, text)) in [
                                (
                                    "Mode",
                                    match r.mode {
                                        GameMode::BossPractice => "Boss Practice",
                                        GameMode::Survival => "Survival",
                                        GameMode::Tutorial => "Training",
                                        _ => "Missions",
                                    }
                                    .to_string(),
                                ),
                                ("Stage", stage_label(r.episode)),
                                ("Layout", (r.layout + 1).to_string()),
                                (
                                    "Difficulty",
                                    ["Easy", "Normal", "Hard"][r.difficulty as usize].to_string(),
                                ),
                                (
                                    "Players",
                                    match self.players {
                                        Players::Solo => "Single player",
                                        Players::Keyboard => "Keys / touch + pad",
                                        Players::Controllers => "Two controllers",
                                    }
                                    .to_string(),
                                ),
                                (
                                    "Play as",
                                    if self.lead.is_none() && r.episode < 18 {
                                        format!("Story · {:?}", r.hero)
                                    } else {
                                        format!("{:?}", r.hero)
                                    },
                                ),
                                ("Rin outfit", self.outfit(Hero::Rin)),
                                ("Ayame outfit", self.outfit(Hero::Ayame)),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                if !self.available(i) {
                                    continue;
                                }
                                let row = ui.selectable_label(self.row == i, name);
                                if self.scroll && self.row == i {
                                    row.scroll_to_me(None);
                                }
                                if row.clicked() {
                                    self.row = i;
                                }
                                for (label, by) in [("◀", -1), (text.as_str(), 1), ("▶", 1)] {
                                    if ui
                                        .add_sized(
                                            [if label == text { value_width } else { 28. }, 27.],
                                            egui::Button::new(label),
                                        )
                                        .clicked()
                                    {
                                        self.row = i;
                                        self.change(by);
                                    }
                                }
                                ui.end_row();
                            }
                        });
                    for i in [FIRST_BAG, SECOND_BAG] {
                        if !self.available(i) {
                            continue;
                        }
                        let hero = self.bag_hero(i);
                        let n = self.bags[hero as usize].items().len();
                        let button = ui.add(
                            egui::Button::new(format!("{hero:?} supplies · {n}/7"))
                                .selected(self.row == i)
                                .min_size(egui::vec2(ui.available_width(), 30.)),
                        );
                        if self.scroll && self.row == i {
                            button.scroll_to_me(None);
                        }
                        if button.clicked() {
                            self.row = i;
                            action = Some(Action::Confirm);
                        }
                    }

                    if r.mode == GameMode::AllMissions {
                        ui.weak("The other hero uses All Missions scene skips.");
                    }
                    if let Some(message) = notice {
                        ui.label(message);
                    }
                });
            ui.separator();
            for (i, name) in [
                (
                    LAUNCH,
                    match r.mode {
                        GameMode::BossPractice => "Launch Boss Practice",
                        GameMode::Survival => "Launch Survival",
                        GameMode::Tutorial => "Launch Training",
                        _ => "Launch practice mission",
                    },
                ),
                (RETRY, "Retry current session"),
                (TITLE, "Go to title with selected players"),
            ] {
                if i == RETRY && !can_retry {
                    continue;
                }
                let button = ui.add(
                    egui::Button::new(name)
                        .selected(self.row == i)
                        .min_size(egui::vec2(ui.available_width(), 30.)),
                );
                if button.clicked() {
                    self.row = i;
                    action = Some(Action::Confirm);
                }
            }
            self.scroll = false;
            ui.weak("Arrow keys adjust · Enter selects · Esc closes");
        });
        action
    }
}

impl Session {
    fn rows(&self) -> Vec<Row> {
        settings::menu::rows_for(
            RUNTIME,
            self.panel.page,
            &self.settings,
            &self.debug,
            self.paused,
        )
    }

    fn page(&mut self, delta: i32) {
        let pages = RUNTIME.pages();
        let index = pages
            .iter()
            .position(|p| *p == self.panel.page)
            .unwrap_or(0);
        self.panel
            .select_page(pages[(index as i32 + delta).rem_euclid(pages.len() as i32) as usize]);
    }

    fn navigate(&mut self, action: Action) {
        if self.launcher.is_some() {
            self.launch_action(action);
            return;
        }
        if matches!(action, Action::Back) {
            self.back();
            return;
        }
        if self.controls.editor.open || self.presets.open || self.panel.campaigns.open {
            return;
        }
        let rows = self.rows();
        self.panel.row = self.panel.row.min(rows.len().saturating_sub(1));
        if let Some(row) = rows.get(self.panel.row)
            && let Some(delta) = self.panel.action(action, rows.len())
            && (!row.item.button() || matches!(action, Action::Confirm | Action::Start))
        {
            self.edit(Edit::Change(row.item, delta));
        }
    }

    pub(super) fn controller(&mut self, pressed: u16) {
        use tenchu_core::input::{L1, R1};
        if self.panel.combat_sounds.open {
            if let Some(controls::Command::Menu(Action::Back)) =
                controls::gamepad_command(pressed, false, false, self.settings.menu_buttons())
            {
                self.close_audio();
            }
            return;
        }
        if self.panel.model_picker {
            if let Some(controls::Command::Menu(Action::Back)) =
                controls::gamepad_command(pressed, false, false, self.settings.menu_buttons())
            {
                self.panel.model_picker = false;
            }
            return;
        }
        if self.panel.touch_controls || self.controls.capturing() {
            return;
        }
        if pressed & L1 != 0 {
            self.page(-1);
        } else if pressed & R1 != 0 {
            self.page(1);
        } else if let Some(controls::Command::Menu(action)) =
            controls::gamepad_command(pressed, false, false, self.settings.menu_buttons())
        {
            self.navigate(action);
        }
    }

    pub(super) fn navigation(&mut self, ctx: &egui::Context) {
        use egui::{Key as K, Modifiers as M};
        if self.controls.editor.open
            || self.panel.combat_sounds.open
            || self.presets.open
            || self.panel.campaigns.open
            || self.panel.touch_controls
            || self.panel.model_picker
            || self.panel.search.active()
            || ctx.wants_keyboard_input()
        {
            return;
        }
        ctx.input_mut(|keys| {
            if keys.consume_key(M::SHIFT, K::Tab) || keys.consume_key(M::NONE, K::PageUp) {
                self.page(-1);
            }
            if keys.consume_key(M::NONE, K::Tab) || keys.consume_key(M::NONE, K::PageDown) {
                self.page(1);
            }
            if self.panel.can_reset_selected()
                && keys.consume_key(M::NONE, K::R)
                && let Some(item) = self
                    .panel
                    .hovered
                    .or_else(|| self.rows().get(self.panel.row).map(|r| r.item))
            {
                self.edit(Edit::Reset(item));
            }
            for (key, action) in [
                (K::ArrowUp, Action::Up),
                (K::ArrowDown, Action::Down),
                (K::ArrowLeft, Action::Left),
                (K::ArrowRight, Action::Right),
                (K::Enter, Action::Confirm),
                (K::Space, Action::Confirm),
            ] {
                if keys.consume_key(M::NONE, key) {
                    self.navigate(action);
                }
            }
        });
    }

    pub(super) fn edit(&mut self, edit: Edit) {
        if let Err(error) = self.apply_edit(edit) {
            if self.panel.open {
                self.panel.notice = error;
            } else {
                self.notice = Some(error);
            }
        }
    }

    pub(super) fn reset_tools(&mut self) {
        self.cancel_pick();
        let old = std::mem::take(&mut self.debug).kurenai;
        // Keep per-hero reset targets even if the current loadout has
        // already been changed in the experiment panel.
        self.debug.kurenai.generation = old.generation;
        self.debug.kurenai.seeded = old.seeded;
        self.debug.kurenai.initial_armor = old.initial_armor;
        self.debug.kurenai.initial_skills = old.initial_skills;
        self.cinematic = Default::default();
        self.motion = Default::default();
        self.orbit = Default::default();
        self.springs = Default::default();
        self.rewind = Default::default();
        self.sync_practice(true);
        self.reset_input();
    }

    pub(super) fn end_shadow_preview(&mut self) {
        if let Some((light, follow)) = self.debug.kurenai.shadow_preview.take() {
            self.debug.light = light;
            self.debug.light_follow = follow;
        }
    }

    fn apply_edit(&mut self, edit: Edit) -> Result<()> {
        use Item::*;
        if let Some(error) = RUNTIME.unavailable_edit(&edit) {
            return Err(error.into());
        }
        if self.practice_edit(&edit)? {
            return Ok(());
        }
        if matches!(edit, Edit::Benchmark | Edit::Multiplayer | Edit::Title(_))
            && self.rewind.viewer_settings().is_some()
        {
            self.rewind_action(Edit::RecordedVisuals(false))?;
        }
        match edit {
            Edit::EnemyReplacements(event) => self.edit_patrols(event)?,
            Edit::Benchmark => self.open_benchmarks()?,
            Edit::WeatherPreview(seconds) => {
                self.campaign.preview_weather(seconds)?;
                self.silence_weather();
            }
            Edit::Change(Reset, _) => {
                self.restore_death()?;
                let defaults = self.settings.reset_current();
                self.store.write(&defaults)?;
                self.settings = defaults;
                self.campaign
                    .install_patrols(&self.settings.enemy_replacements);
                self.randomizer.reset_tools_on_return();
                self.reset_tools();
            }
            Edit::Change(ReloadAssets, _) => self.reload_artwork(),
            Edit::Randomizer | Edit::Change(Randomizer, _) => self.toggle_randomizer()?,
            Edit::Campaign(_) if self.randomizer.active() => {
                return Err("End the practice run before switching campaigns.".into());
            }
            Edit::Multiplayer => {
                self.restore_death()?;
                self.open_room();
            }
            Edit::CombatSound(event) => self.audio_action(event),
            Edit::Controls => {
                self.controls.clear();
                self.controls.editor.open = true;
            }
            Edit::PresetLibrary => self.presets.open(&self.settings),
            Edit::Diagnostics => {
                let bytes = self.report()?;
                self.dialog.start("tenchu-kurenai.json".into(), bytes);
                self.reset_input();
            }
            Edit::Title(target) if target != RUNTIME => {
                self.destination = Some(target.destination());
            }
            Edit::Campaign(_) | Edit::Title(_) => {
                if let Edit::Campaign(id) = edit {
                    self.campaign.switch(&mut self.panel.campaigns, id)?;
                } else {
                    self.restore_death()?;
                    if self.randomizer.active() {
                        self.end_randomizer();
                    }
                    self.campaign.main_menu()?;
                }
                self.death = Default::default();
                self.cinematic = Default::default();
                self.motion = Default::default();
                self.cancel_pick();
                self.clear_history();
                self.pads = Default::default();
                self.paused = false;
                self.debug.return_camera();
                self.debug.photo_mode = false;
                self.close();
            }
            Edit::Change(Preset, delta) => {
                let library = &self.presets.library;
                let list = library.choices();
                let current = library.current(&self.settings);
                let i = list.iter().position(|(choice, _)| Some(*choice) == current);
                let index = i.map_or(if delta < 0 { list.len() - 1 } else { 0 }, |i| {
                    (i as i32 + delta).rem_euclid(list.len() as i32) as usize
                });
                return self.apply_edit(Edit::Preset(list[index].0));
            }
            Edit::Change(ShadowPreview, _) => {
                if self.debug.kurenai.shadow_preview.is_some() {
                    self.end_shadow_preview();
                } else {
                    let old = (self.debug.light, self.debug.light_follow);
                    self.apply_edit(Edit::Change(PlayerLight, 1))?;
                    self.debug.kurenai.shadow_preview = Some(old);
                }
            }
            Edit::Change(FocusLight, _) => self.focus_light()?,
            Edit::Change(item @ (PickActorPosition | PickTeleport), _) => self.arm_pick(item)?,
            Edit::Coordinate(axis, value) => self.debug.target[axis] = value,
            Edit::Change(
                item
                @ (ActorPosition | MoveActor | KillActor | RemoveActor | Teleport | SpawnActor),
                _,
            ) => {
                self.actor_tool(item)?;
            }
            Edit::Change(
                item @ (Target(_) | PlayerPosition | CameraPosition | SnapFloor | Hitboxes | Sight
                | SightStance | Collision | CollisionOnly | Events | Labels | Patrols
                | Trail | SoundTriggers | Xray | InspectActor | DebugLight | PlaceLight
                | PlayerLight | FollowLight | LightAxis(_)),
                delta,
            ) => {
                let world = self
                    .campaign
                    .world()
                    .ok_or("Start a mission before inspecting the scene.")?;
                self.debug.change_tool(world, item, delta)?;
                if item == DebugLight {
                    self.debug.kurenai.shadow_preview = None;
                }
            }
            Edit::Reset(
                item @ (Target(_) | SnapFloor | Hitboxes | Sight | SightStance | Collision
                | CollisionOnly | Events | Labels | Patrols | Trail | SoundTriggers | Xray
                | InspectActor | DebugLight | FollowLight | LightAxis(_)),
            ) => {
                if let Some(world) = self.campaign.world() {
                    self.debug.reset_tool(world, item)?;
                    if item == DebugLight {
                        self.debug.kurenai.shadow_preview = None;
                    }
                }
            }
            Edit::Change(StateSlot, delta) => {
                self.debug.state_slot =
                    (i32::from(self.debug.state_slot) + delta).rem_euclid(5) as u8;
            }
            Edit::Reset(StateSlot) => self.debug.state_slot = 0,
            Edit::Change(item @ (SaveState | LoadState), _) => {
                self.state_slot(item == SaveState)?
            }
            Edit::Change(Rewind, _)
            | Edit::ResumeRewind
            | Edit::PlayRewindForward
            | Edit::SeekRewind(_)
            | Edit::SelectRewind(_)
            | Edit::RecordedVisuals(_)
            | Edit::ImportRewind
            | Edit::ExportRewind => self.rewind_action(edit)?,
            Edit::Change(Pause, _) => {
                self.paused = !self.paused;
                self.close();
            }
            Edit::Change(Step, _) => {
                self.paused = true;
                self.debug.frame_step = true;
                self.close();
            }
            Edit::Change(Speed, delta) => {
                self.debug.speed =
                    settings::edit::cycle(self.debug.speed, &[25, 50, 100, 200, 400, 0], delta)
            }
            Edit::Reset(Speed) => self.debug.speed = 100,
            Edit::Change(Screenshot, _) => {
                self.capture = true;
                self.close();
            }
            Edit::Change(PhotoMode, _) => {
                self.debug.photo_mode = !self.debug.photo_mode;
                self.close();
            }
            Edit::Reset(PhotoMode) => self.debug.photo_mode = false,
            Edit::Change(RecenterOrbit, _) => {
                if !self.recenter_orbit() {
                    return Err("Choose Follow selected actor first.".into());
                }
                self.close();
            }
            Edit::Change(
                item @ (FreeCamera | FlightSpeed | Fov | FocusPlayer | FocusActor | Actor
                | FollowActor | Overhead | SaveCamera | RestoreCamera),
                delta,
            ) => {
                let world = self
                    .campaign
                    .world()
                    .ok_or("Start a mission before using the camera.")?;
                if matches!(item, FocusPlayer | FocusActor | Overhead) {
                    use crate::debug::inspection::Scene;
                    if item == FocusPlayer {
                        self.debug.selected_actor = world.player();
                    }
                    let actor = world
                        .actor(self.debug.selected_actor)
                        .or_else(|| world.actor(world.player()))
                        .ok_or("No actor selected.")?;
                    let camera = self.debug.inspection_camera(world)?;
                    camera.pitch = if item == Overhead { -1.55 } else { -0.3 };
                    camera.position = actor.position
                        - Vec3::Y * (actor.height * 0.5)
                        - camera.forward() * if item == Overhead { 1800. } else { 600. };
                } else {
                    self.debug.change_tool(world, item, delta)?;
                }
                if matches!(
                    item,
                    FreeCamera | FollowActor | FocusPlayer | FocusActor | Overhead | RestoreCamera
                ) {
                    self.close();
                }
            }
            Edit::Reset(item @ (FreeCamera | FlightSpeed | Fov | Actor | FollowActor)) => {
                if let Some(world) = self.campaign.world() {
                    self.debug.reset_tool(world, item)?;
                }
            }
            _ => {
                match edit {
                    Edit::Preference(change) => change.apply(&mut self.settings),
                    Edit::Preset(choice) => {
                        self.presets.library.apply(choice, &mut self.settings)?;
                        if choice == settings::library::Choice::Builtin(0) {
                            KurenaiWidescreen.reset_setting(&mut self.settings);
                            KurenaiHudSize.reset_setting(&mut self.settings);
                        }
                    }
                    Edit::Change(CameraRelative, _) => {
                        self.settings.kurenai_mouse_camera = !self.settings.kurenai_mouse_camera;
                    }
                    Edit::Reset(CameraRelative) => self.settings.kurenai_mouse_camera = false,
                    Edit::Change(ClearBlood, _) => {
                        self.campaign.clear_blood();
                        return Ok(());
                    }
                    Edit::Change(ClearFootprints, _) => {
                        self.campaign.clear_tracks();
                        return Ok(());
                    }
                    Edit::Change(ClearWeather, _) => {
                        self.settings.graphics.weather.mode = settings::WeatherMode::Clear;
                    }
                    Edit::Change(Antialiasing, delta) => {
                        let counts = &self.sample_counts;
                        let value = settings::edit::supported_samples(
                            counts,
                            self.settings.graphics.samples,
                        );
                        self.settings.graphics.samples =
                            settings::edit::cycle(value, counts, delta);
                    }
                    Edit::Change(RfdMoveset(hero @ 0..=1), delta) => {
                        let selection = &mut self.settings.kurenai_styles[hero];
                        *selection = self.panel.cycle_moveset(selection, delta)?;
                    }
                    Edit::Reset(RfdMoveset(hero @ 0..=1)) => {
                        self.settings.kurenai_styles[hero].clear()
                    }
                    Edit::Change(KurenaiBody(hero @ 0..=1), delta)
                        if !self.panel.player_models.is_empty() =>
                    {
                        let choices = &self.panel.player_models;
                        let current = self.settings.kurenai_model(hero);
                        let pos = choices
                            .iter()
                            .position(|(id, _)| id == &current)
                            .unwrap_or(0);
                        let index = (pos as i32 + delta).rem_euclid(choices.len() as i32) as usize;
                        let id = &choices[index].0;
                        let native = id
                            .strip_prefix("pack:kurenai/")
                            .and_then(|v| v.parse().ok());
                        self.settings.kurenai_bodies[hero] = native;
                        self.settings.kurenai_imported_bodies[hero] = if native.is_some() {
                            String::new()
                        } else {
                            id.clone()
                        };
                    }
                    Edit::Reset(Antialiasing) => self.settings.graphics.samples = 1,
                    Edit::Change(item, delta) => {
                        if !item.change_setting(&mut self.settings, delta) {
                            return Ok(());
                        }
                    }
                    Edit::Reset(item) => {
                        if !item.reset_setting(&mut self.settings) {
                            return Ok(());
                        }
                    }
                    _ => return Ok(()),
                }
                self.save_settings()?;
            }
        }
        Ok(())
    }

    pub(super) fn options(&self) -> super::super::graphics::Options {
        let s = self.settings.rendering();
        let camera = self.debug.camera.or(self.debug.follow_camera);
        let mut options = Self::render_options(&s, camera);
        options.network_view = self.network_view();
        if !self.settings.retro && s.graphics.stealth_camera {
            options.cinematic = self.cinematic.sample(&self.campaign);
        }
        self.motion
            .cameras(&self.campaign, &self.settings, &mut options.cinematic);
        let tools = !self.settings.retro && !self.multiplayer.active();
        if tools && self.debug.kurenai.shadow_preview.is_some() {
            options.preview_shadows();
        }
        let lighting = &options.lighting;
        if tools
            && lighting.intensity > 0
            && let Some(world) = self.campaign.world()
            && let Some(position) = self.debug.light_position(world)
        {
            options.debug_light = Some(tenchu_assets::kurenai::scenery::Light {
                position: position.to_array(),
                color: [1., 0.88, 0.7].map(|v| v * (f32::from(lighting.intensity) / 100.)),
                radius: f32::from(lighting.radius) * 100.,
                enabled: true,
                mode: 0,
                flags: 0,
            });
        }
        options.all_areas = s.kurenai_all_areas && self.debug.camera.is_some();
        options.collision_only = self.debug.collision_only && !self.debug.photo_mode;
        options.hud &= !self.debug.photo_mode;
        options.curtains &= !self.debug.photo_mode;
        options
    }

    pub(super) fn render_options(
        s: &settings::Settings,
        camera: Option<Camera>,
    ) -> super::super::graphics::Options {
        let g = &s.graphics;
        super::super::graphics::Options {
            network_view: None,
            widescreen: s.kurenai_widescreen,
            split_layout: s.kurenai_split,
            partner_marker: s.kurenai_partner_marker,
            all_areas: false,
            distant_doors: g.distant_doors,
            sharp_text: s.sharp_text,
            hud_scale: f32::from(s.kurenai_hud_size) / 100.,
            bleeding_details: s.bleeding_details,
            collision_only: false,
            hud: s.show_hud,
            curtains: !g.hide_cinematic_bars,
            english_menus: s.kurenai_english_menus,
            menu_buttons: s.menu_buttons(),
            english_subtitles: s.kurenai_english_subtitles,
            fog: g.fog.then_some(f32::from(g.fog_distance) / 100.),
            stage_blur: g.stage_blur(),
            compact_flames: g.kurenai_compact_flames,
            stealth_blur: g.stealth_blur,
            exposure: f32::from(g.exposure) / 100.,
            post: g.post,
            lighting: g.lighting.clone(),
            weapon_reflections: g.weapon_reflections,
            weapon_models: s.kurenai_weapons,
            sky: g.sky.clone(),
            motion: g.motion.clone(),
            weather: g.weather.clone(),
            water: g.water.clone(),
            blood: g.blood,
            effects: g.effects.clone(),
            grapple: g.models.grapple,
            foliage: g.models.foliage,
            variation: g.models.variation,
            detail: super::super::graphics::Detail {
                heroes: g.models.heroes,
                surfaces: g.models.characters,
                contours: g.model_detail,
                lighting: g.smooth_models && g.shading,
            },
            textures: g.textures,
            samples: g.samples,
            upscale: g.upscale,
            surface_detail: g.surface_detail,
            surface_strength: g.surface_strength,
            filtering: g.filtering(),
            magnification: if g.filtering() == 0 {
                0
            } else {
                g.magnification
            },
            shading: g.shading,
            shadows: g.kurenai_shadows(),
            debug_light: None,
            cinematic: [None; 2],
            camera: camera.map(|c| View {
                eye: c.position,
                target: c.position + c.forward() * 100.,
                yaw: c.yaw,
                direct: false,
            }),
            focal: camera.map_or(0., |c| 179.2 / (0.5 * c.fov.to_radians()).tan()),
        }
    }
}

impl crate::debug::inspection::Scene for tenchu_kurenai::world::World {
    fn millimetres_per_unit(&self) -> f32 {
        10.
    }
    fn camera(&self) -> Option<Camera> {
        let proj = self.projection();
        let forward = proj.view.transpose().z_axis.truncate();
        Some(Camera {
            position: proj.eye,
            yaw: forward.x.atan2(forward.z),
            pitch: (-forward.y).clamp(-1., 1.).asin(),
            fov: 2. * (179.2 / proj.focal_length).atan().to_degrees(),
        })
    }
    fn player(&self) -> usize {
        self.player.actor.id
    }
    fn practice_player(&self, debug: &crate::debug::Debug) -> Result<usize> {
        match debug.kurenai.player {
            0 => Ok(self.player()),
            1 if let Some(p) = self.partner.as_deref()
                && p.visible =>
            {
                Ok(p.player.actor.id)
            }
            _ => Err("The selected practice player is not on stage.".into()),
        }
    }
    fn actors(&self) -> impl Iterator<Item = crate::debug::inspection::Actor> {
        std::iter::once(&self.player.actor)
            .chain(
                self.partner
                    .as_deref()
                    .filter(|p| p.visible)
                    .map(|p| &p.player.actor),
            )
            .chain(
                self.roster
                    .semimaru
                    .as_deref()
                    .into_iter()
                    .chain((0..self.roster.slot_count()).filter_map(|i| self.roster.get(i)))
                    .filter(|e| !e.state.sleep)
                    .map(|e| &e.unit.actor),
            )
            .map(|a| crate::debug::inspection::Actor {
                id: a.id,
                root: usize::from(a.model_resource),
                kind: a.model_resource as i16,
                position: a.stage_position,
                yaw: (a.rotation.y * 4096. / std::f32::consts::TAU).round() as i16,
                health: a.life as i16,
                // Kurenai stores the signed Y extent from the base to
                // the highest joint. An unposed rig can still be below it.
                height: (-a.height).max(0.),
                suspended: false,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Campaign, Disc, Storage, Store};
    use super::*;
    use tenchu_kurenai::world::Phase;

    #[test]
    fn kurenai_quick_launch_keeps_actions_visible_in_the_two_player_layout() {
        let mut launcher = Launcher {
            request: Request::quick(17, 2, None).unwrap(),
            players: Players::Keyboard,
            lead: None,
            costumes: [None; 2],
            bags: Default::default(),
            supply: None,
            row: STAGE,
            scroll: false,
        };
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        for [width, height] in [[1024., 768.], [640., 360.], [320., 640.], [1280., 720.]] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
            for can_retry in [false, true] {
                let mut visible = Vec::new();
                for _ in 0..5 {
                    let out = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        },
                        |ctx| {
                            assert!(launcher.show(ctx, can_retry, None).is_none());
                        },
                    );
                    visible.clear();
                    for shape in out.shapes {
                        if let egui::Shape::Text(text) = shape.shape {
                            let rect = text.visual_bounding_rect();
                            if screen
                                .intersect(shape.clip_rect)
                                .expand(1.)
                                .contains_rect(rect)
                            {
                                visible.push(text.galley.job.text.clone());
                            }
                        }
                    }
                }
                let has = |label: &str| visible.iter().any(|s| s == label);
                assert!(
                    has("Launch practice mission") && has("Go to title with selected players"),
                    "{screen:?} {visible:?}"
                );
                assert_eq!(has("Retry current session"), can_retry);
                if width >= 1024. {
                    assert!(
                        has("Episode 17 · Mission 12B")
                            && has("Rin supplies · 0/7")
                            && has("Ayame supplies · 0/7"),
                        "{screen:?} {visible:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn kurenai_extra_mode_navigation() {
        let mut launcher = Launcher {
            request: Request::quick(17, 2, None).unwrap(),
            players: Players::Solo,
            lead: None,
            costumes: [None; 2],
            bags: Default::default(),
            supply: None,
            row: MODE,
            scroll: false,
        };
        launcher.change(1);
        assert_eq!(launcher.request.mode, GameMode::BossPractice);
        assert_eq!(launcher.request.layout, 0);
        launcher.move_row(1);
        launcher.change(-1);
        assert_eq!(launcher.request.episode, 31);
        launcher.move_row(1);
        assert_eq!(launcher.row, DIFFICULTY);
        launcher.change(1);
        assert_eq!(launcher.request.difficulty, 2);
        launcher.row = MODE;
        launcher.change(1);
        assert_eq!(launcher.request.difficulty, 1);
        launcher.move_row(1);
        for episode in [34, 35, 36, 37, 38, 39, 33] {
            assert_eq!(launcher.request.episode, episode);
            launcher.change(1);
        }
        launcher.move_row(1);
        assert_eq!(launcher.row, PLAYERS);
        launcher.move_row(TITLE);
        assert_eq!(launcher.row, STAGE);
        launcher.move_row(TITLE);
        launcher.change(1);
        assert_eq!(launcher.request.mode, GameMode::Tutorial);
        launcher.move_row(1);
        assert_eq!(launcher.row, PLAYERS);
        launcher.move_row(1);
        launcher.change(1);
        assert_eq!(launcher.request.hero, Hero::Ayame);
        assert_eq!(launcher.request.episode, 32);
        for episode in [18, 19, 20, 40, 99] {
            assert!(Request::quick(episode, 0, None).is_err());
        }
        assert!(Request::quick(32, 1, None).is_err());
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_story_pursuit_f6() -> Result<()> {
        use tenchu_kurenai::{
            game::{Exit, Screen},
            input::START,
        };
        let root = std::env::temp_dir().join(format!("tenchu-krn-pursuit-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut campaign = Campaign::open(disc, Storage::volatile(), None, false)?;
        campaign.lose_pursuit_during_camera()?;
        let mut s = Session::with_campaign(
            campaign,
            settings::Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Solo,
            None,
            settings::library::Manager::new(root.join("presets.json")),
        );
        // In solo WaitGameCtrlTask never clears event 1. F6 retries
        // independently of the directgame step-200 wait.
        s.pads.ports[0].digital.pressed = START;
        for _ in 0..280 {
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
            s.pads.ports[0].digital.pressed = 0;
        }
        let g = &s.campaign.world().unwrap().mission.game;
        assert_eq!(g.screen, Screen::Leaving(Exit::ItemSelect));
        assert!(g.event_active && g.step == 200);
        let request = s.campaign.quick_request();
        s.key(Key::F6, true);
        s.launcher.as_mut().unwrap().row = RETRY;
        s.navigate(Action::Confirm);
        assert!(!s.menu_active());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while s.campaign.world().is_none() {
            assert!(std::time::Instant::now() < deadline);
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
            std::thread::yield_now();
        }
        for _ in 0..50 {
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        }
        let w = s.campaign.world().unwrap();
        assert_eq!(s.campaign.quick_request(), request);
        assert!(w.gameplay() && !w.mission.game.event_active);
        assert_eq!(w.mission.game.judgment, 0);
        s.panel.open = true;
        s.apply_edit(Edit::Title(Runtime::Darkness))?;
        assert_eq!(
            s.destination.take(),
            Some(crate::startup::Destination::Darkness)
        );
        assert!(s.campaign.world().is_some() && s.panel.open);
        s.apply_edit(Edit::Title(Runtime::Kurenai))?;
        assert!(s.campaign.at_title() && !s.panel.open);
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_survival_late_throw_retry() -> Result<()> {
        use crate::kurenai::coop_tests::rounds::expiring_throw;
        use tenchu_kurenai::results::RoundStatus;
        let root = std::env::temp_dir().join(format!("tenchu-krn-timeout-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut campaign = Campaign::open(disc, Storage::volatile(), None, false)?;
        let request = Request::quick(36, 0, Some(Hero::Ayame))?;
        campaign.launch_with_costumes(request, false, [None; 2])?;
        let mut s = Session::with_campaign(
            campaign,
            settings::Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Solo,
            None,
            settings::library::Manager::new(root.join("presets.json")),
        );
        let begin = |s: &mut Session| -> Result<()> {
            for _ in 0..640 {
                s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
                let w = s.campaign.world().unwrap();
                if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                    assert_eq!(w.player.actor.life, w.player.actor.maximum_life);
                    assert_eq!(w.mission.game.mode_timer.tenths, 1200);
                    return Ok(());
                }
            }
            Err("The Survival round did not reach combat".into())
        };
        *s.campaign.world_mut().unwrap() = expiring_throw(false, 8., 80);
        let w = s.campaign.world().unwrap();
        assert_eq!(w.mission.game.episode_step, 100);
        assert_eq!(w.mission.game.cutscene_shift(&w.player.actor), 2);
        assert!(!w.round.as_ref().unwrap().record_ready());
        s.key(Key::F6, true);
        s.launcher.as_mut().unwrap().row = RETRY;
        s.navigate(Action::Confirm);
        assert!(!s.menu_active());
        assert_eq!(s.campaign.quick_request(), request);
        begin(&mut s)?;
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_practice_teleport() -> Result<()> {
        use crate::settings::menu::Page;
        use Item::*;
        let root = std::env::temp_dir().join(format!("tenchu-krn-teleport-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut s = Session::with_campaign(
            Campaign::open(disc, Storage::volatile(), Some((3, 0)), true)?,
            settings::Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            settings::library::Manager::new(root.join("presets.json")),
        );
        for _ in 0..90 {
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        }
        s.sync_practice(false);
        let positions = |s: &Session| {
            let w = s.campaign.world().unwrap();
            [
                w.player.actor.stage_position,
                w.partner.as_ref().unwrap().player.actor.stage_position,
            ]
        };
        let start = positions(&s);
        s.key(Key::F1, true);
        s.panel.select_page(Page::Actor);
        s.apply_edit(Edit::Change(KurenaiPlayer, 1))?;
        for page in [
            Page::Experiment,
            Page::Lighting,
            Page::Bleeding,
            Page::Actor,
        ] {
            s.panel.select_page(page);
            let rows = s.rows();
            assert!(
                rows.iter()
                    .any(|r| r.item == KurenaiPlayer && r.value.starts_with("2 · "))
            );
        }
        s.apply_edit(Edit::Change(PlayerPosition, 1))?;
        let copied = start[1].round().as_ivec3();
        assert_eq!(s.debug.target.to_array(), copied.to_array());
        s.apply_edit(Edit::Coordinate(0, copied.x - 100))?;
        s.apply_edit(Edit::Reset(Target(0)))?;
        assert_eq!(s.debug.target[0], copied.x);
        s.apply_edit(Edit::Change(ShadowPreview, 1))?;
        assert_eq!(s.debug.light, Some(start[1] + Vec3::new(200., -400., 200.)));
        s.apply_edit(Edit::Change(ShadowPreview, 1))?;
        s.debug.snap_to_floor = false;
        let w = s.campaign.world().unwrap();
        let target = w.mission.game.targets[1].unwrap();
        let placement = w.roster.get(target).unwrap().state.placement;
        s.panel.spawn_model = placement.to_string();
        s.edit(Edit::Change(SpawnActor, 1));
        assert!(
            s.panel.notice.contains("pursuit already has a target"),
            "{}",
            s.panel.notice
        );
        s.apply_edit(Edit::Coordinate(0, copied.x + 120))?;
        s.apply_edit(Edit::Change(Teleport, 1))?;
        assert_eq!(positions(&s), [start[0], copied.as_vec3() + Vec3::X * 120.]);

        // A pick in the free camera on the left can place the second hero.
        s.debug.selected_actor = 0;
        s.apply_edit(Edit::Change(Overhead, 1))?;
        s.apply_edit(Edit::Change(PickTeleport, 1))?;
        assert!(s.pointer([1280, 480], [320., 240.]));
        assert!(!s.debug.teleport_armed, "{:?}", s.notice);
        assert_eq!(
            positions(&s),
            [
                start[0],
                Vec3::from_array(s.debug.target.to_array().map(|n| n as f32))
            ]
        );
        assert_eq!(s.debug.selected_actor, 0);
        s.apply_edit(Edit::Change(ClickTeleport, 1))?;
        assert!(s.pointer([1280, 480], [380., 260.]));
        assert!(s.debug.click_teleport);
        assert_eq!(positions(&s)[0], start[0]);

        s.campaign
            .world_mut()
            .unwrap()
            .partner
            .as_mut()
            .unwrap()
            .visible = false;
        for action in [PlayerPosition, Teleport, PlayerLight] {
            assert!(s.apply_edit(Edit::Change(action, 1)).is_err());
        }
        assert_eq!(positions(&s)[0], start[0]);
        s.apply_edit(Edit::Reset(KurenaiPlayer))?;
        s.apply_edit(Edit::Change(PlayerPosition, 1))?;
        assert_eq!(
            s.debug.target.to_array(),
            start[0].round().as_ivec3().to_array()
        );
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_tools_and_step() -> Result<()> {
        let root = std::env::temp_dir().join(format!("tenchu-krn-tools-{}", std::process::id()));
        std::fs::create_dir(&root).map_err(|e| e.to_string())?;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let file = root.join(tenchu_kurenai::save::CARD_FILE);
        let campaign = Campaign::open(disc, Storage::at(file.clone()), Some((3, 0)), false)?;
        let mut s = Session::with_campaign(
            campaign,
            settings::Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Solo,
            None,
            settings::library::Manager::new(root.join("presets.json")),
        );
        let phase = |s: &Session| s.campaign.world().unwrap().phase();
        s.settings.pause_in_menu = true;
        s.key(Key::F1, true);
        s.last -= std::time::Duration::from_secs(1);
        s.advance()?;
        assert_eq!(phase(&s), Phase::Player);
        for &page in RUNTIME.pages() {
            s.panel.select_page(page);
            let rows = s.rows();
            assert!(!rows.is_empty(), "{}", page.title());
            assert!(rows.iter().all(|r| RUNTIME.unavailable(r.item).is_none()));
        }
        s.apply_edit(Edit::Change(Item::CameraRelative, 1))?;
        let saved = s.store.load()?;
        assert!(saved.kurenai_mouse_camera);
        assert!(!saved.navigation.camera_relative && !saved.rfd_camera_relative);
        s.apply_edit(Edit::Reset(Item::CameraRelative))?;
        assert!(!s.store.load()?.kurenai_mouse_camera);
        s.apply_edit(Edit::Change(Item::Performance, 1))?;
        assert!(s.store.load()?.show_performance);
        s.apply_edit(Edit::Reset(Item::Performance))?;
        assert!(!s.store.load()?.show_performance);
        s.sample_counts = vec![1, 4];
        assert_eq!(s.options().samples, 1);
        s.settings.graphics.samples = 2;
        s.apply_edit(Edit::Change(Item::Antialiasing, 1))?;
        assert_eq!(s.options().samples, 4);
        assert_eq!(s.store.load()?.graphics.samples, 4);
        s.apply_edit(Edit::Change(Item::Upscale, 1))?;
        assert_eq!(s.options().upscale, 2);
        assert_eq!(s.store.load()?.graphics.upscale, 2);
        s.apply_edit(Edit::Change(Item::SurfaceDetail, 1))?;
        s.apply_edit(Edit::Change(Item::SurfaceStrength, 1))?;
        assert_eq!(s.options().surface_detail, 1);
        let depth = s.options().surface_strength;
        assert_eq!(depth, s.store.load()?.graphics.surface_strength);
        s.settings.retro = true;
        assert_eq!(s.options().samples, 1);
        assert_eq!(s.options().upscale, 1);
        assert_eq!(s.options().surface_detail, 0);
        s.settings.retro = false;
        assert_eq!(s.options().samples, 4);
        assert_eq!(s.options().surface_detail, 1);
        assert_eq!(s.options().surface_strength, depth);
        s.apply_edit(Edit::Reset(Item::Antialiasing))?;
        assert_eq!(s.store.load()?.graphics.samples, 1);
        s.apply_edit(Edit::Change(Item::Trail, 1))?;
        assert!(s.debug.show_trail);
        s.apply_edit(Edit::Reset(Item::Trail))?;
        assert!(!s.debug.show_trail);
        s.apply_edit(Edit::Change(Item::Step, 1))?;
        assert!(s.paused && !s.menu_active());
        s.advance()?;
        assert_eq!(phase(&s), Phase::Enemies);
        s.last -= std::time::Duration::from_secs(1);
        s.advance()?;
        assert_eq!(phase(&s), Phase::Enemies);
        s.key(Key::F4, true);
        s.advance()?;
        assert_eq!(phase(&s), Phase::Objects);
        let projection = s.campaign.world().unwrap().projection();
        s.apply_edit(Edit::Change(Item::KurenaiAllAreas, 1))?;
        assert!(s.settings.kurenai_all_areas && !s.options().all_areas);
        s.key(Key::F2, true);
        assert!(s.options().all_areas && s.options().distant_doors);
        s.apply_edit(Edit::Change(Item::DistantDoors, 1))?;
        assert!(!s.options().distant_doors && !s.store.load()?.graphics.distant_doors);
        s.apply_edit(Edit::Reset(Item::DistantDoors))?;
        assert!(s.options().distant_doors);
        s.settings.retro = true;
        assert!(!s.options().all_areas);
        s.settings.retro = false;
        let view = s.options().camera.unwrap();
        assert_eq!(view.eye, projection.eye);
        assert!((s.options().focal - projection.focal_length).abs() < 0.01);
        s.apply_edit(Edit::Change(Item::SaveCamera, 1))?;
        s.apply_edit(Edit::Change(Item::Overhead, 1))?;
        assert_ne!(s.options().camera.unwrap().eye, view.eye);
        s.apply_edit(Edit::Change(Item::RestoreCamera, 1))?;
        assert_eq!(s.options().camera.unwrap().eye, view.eye);
        s.key(Key::F2, true);
        assert!(s.options().camera.is_none());
        // Orbiting a paused mission can move the view without changing the
        // game's active camera or entering free flight.
        s.key(Key::F4, true);
        s.advance()?;
        let actor = &s.campaign.world().unwrap().player.actor;
        assert!(actor.height < 0.);
        let center = actor.stage_position + Vec3::Y * actor.height * 0.6;
        let projection = s.campaign.world().unwrap().projection();
        s.debug.selected_actor = actor.id;
        s.apply_edit(Edit::Change(Item::FollowActor, 1))?;
        s.advance()?;
        let orbit = s.debug.follow_camera.unwrap();
        assert!(s.debug.camera.is_none() && !s.options().all_areas);
        s.apply_edit(Edit::Reset(Item::KurenaiAllAreas))?;
        assert!(!s.settings.kurenai_all_areas);
        assert!(orbit.position.y < center.y);
        assert!(orbit.forward().dot((center - orbit.position).normalize()) > 0.9999);
        let yaw = s.orbit.yaw;
        let pitch = s.orbit.pitch;
        s.apply_edit(Edit::Change(Item::InvertCameraX, 1))?;
        assert!(s.settings.navigation.invert_x && !s.settings.navigation.invert_y);
        s.apply_edit(Edit::Reset(Item::InvertCameraX))?;
        s.apply_edit(Edit::Change(Item::InvertCameraY, 1))?;
        s.apply_edit(Edit::Change(Item::MouseSensitivity, 1))?;
        assert!(s.settings.navigation.mouse_sensitivity > 100);
        s.orbit.mouse(60., 10., &s.settings.navigation);
        assert!(s.orbit.pitch > pitch);
        s.advance()?;
        assert_ne!(orbit.position, s.options().camera.unwrap().eye);
        s.apply_edit(Edit::Change(Item::RecenterOrbit, 1))?;
        s.advance()?;
        assert_eq!(s.orbit.yaw, yaw);
        assert_eq!(s.orbit.pitch, pitch);
        s.apply_edit(Edit::Reset(Item::MouseSensitivity))?;
        s.apply_edit(Edit::Reset(Item::InvertCameraY))?;
        assert_eq!(projection.eye, s.campaign.world().unwrap().projection().eye);
        s.key(Key::F2, true);
        assert!(s.options().camera.is_none());
        s.panel.select_page(settings::menu::Page::SecondaryMotion);
        for item in [
            Item::HairMotion,
            Item::ClothMotion,
            Item::EquipmentMotion,
            Item::MotionWind,
        ] {
            s.apply_edit(Edit::Change(item, 1))?;
        }
        let m = s.options().motion;
        assert!(m.hair && m.cloth && m.equipment && m.wind > 0);
        s.settings.retro = true;
        assert!(!s.options().motion.actors());
        s.settings.retro = false;
        assert_eq!(s.options().motion, m);
        s.panel.select_page(settings::menu::Page::PersistentEffects);
        assert!(s.rows().iter().any(|r| r.item == Item::WeaponReflections));
        s.apply_edit(Edit::Change(Item::WeaponReflections, 1))?;
        let amount = s.options().weapon_reflections;
        assert!(amount > 0);
        s.settings.retro = true;
        assert_eq!(s.options().weapon_reflections, 0);
        s.settings.retro = false;
        assert_eq!(s.options().weapon_reflections, amount);
        s.apply_edit(Edit::Reset(Item::WeaponReflections))?;
        for item in [
            Item::BloodRunoff,
            Item::BloodModels,
            Item::BloodWeapons,
            Item::WeaponBloodMetalOnly,
            Item::WeaponBloodCoverage,
            Item::WeaponBloodFlow,
        ] {
            assert!(s.rows().iter().any(|r| r.item == item));
            s.apply_edit(Edit::Change(item, 1))?;
        }
        let stain = s.options().blood;
        assert!(
            stain.runoff
                && stain.model_stains
                && stain.weapons
                && stain.weapon_metal_only
                && stain.weapon_coverage > 100
                && stain.weapon_flow > 0
        );
        s.settings.retro = true;
        assert!(
            !s.options().blood.runoff
                && !s.options().blood.weapons
                && !s.options().blood.model_stains
        );
        s.settings.retro = false;
        assert_eq!(s.options().blood.weapon_coverage, stain.weapon_coverage);
        for item in [
            Item::BloodRunoff,
            Item::BloodModels,
            Item::BloodWeapons,
            Item::WeaponBloodMetalOnly,
            Item::WeaponBloodCoverage,
            Item::WeaponBloodFlow,
        ] {
            s.apply_edit(Edit::Reset(item))?;
        }
        s.panel.select_page(settings::menu::Page::Sky);
        assert!(
            s.rows()
                .iter()
                .any(|r| r.item == Item::DirectionalRadius && r.value.ends_with(" m"))
        );
        s.apply_edit(Edit::Change(Item::DirectionalIntensity, 1))?;
        assert!(s.options().lighting.directional.intensity > 0);
        s.apply_edit(Edit::Reset(Item::DirectionalIntensity))?;
        s.panel.select_page(settings::menu::Page::Time);
        assert!(s.rows().iter().any(|r| r.item == Item::IndoorLighting));
        s.apply_edit(Edit::Change(Item::TimeClock, 1))?;
        s.apply_edit(Edit::Change(Item::TimeSpeed, 1))?;
        assert!(s.options().sky.enabled && s.options().sky.speed > 0);
        s.settings.retro = true;
        assert!(!s.options().sky.enabled);
        s.settings.retro = false;
        s.apply_edit(Edit::Reset(Item::TimeClock))?;
        s.apply_edit(Edit::Reset(Item::TimeSpeed))?;
        s.panel.select_page(settings::menu::Page::Lighting);
        let rows = s.rows();
        assert!(
            rows.iter()
                .any(|r| r.item == Item::LightRadius && r.value.ends_with(" m"))
        );
        assert!(rows.iter().all(|r| r.item != Item::Shadows));
        s.apply_edit(Edit::Change(Item::Lighting, 1))?;
        assert!(s.options().lighting.enabled);
        s.apply_edit(Edit::Change(Item::LampLights, 1))?;
        assert!(!s.options().lighting.lamps);
        s.apply_edit(Edit::Reset(Item::LampLights))?;
        assert!(s.options().lighting.lamps);
        s.apply_edit(Edit::Change(Item::StealthBlur, 1))?;
        assert!(!s.options().stealth_blur);
        s.apply_edit(Edit::Reset(Item::StealthBlur))?;
        assert!(s.options().stealth_blur);
        s.apply_edit(Edit::Change(Item::KurenaiStageBlur, 1))?;
        assert!(!s.options().stage_blur && s.options().fog.is_some());
        s.settings.retro = true;
        assert!(s.options().stage_blur);
        s.settings.retro = false;
        s.apply_edit(Edit::Reset(Item::KurenaiStageBlur))?;
        assert!(s.options().stage_blur);
        s.apply_edit(Edit::Change(Item::KurenaiCharacterShadows, 1))?;
        assert!(!s.options().shadows && s.options().lighting.shadows);
        s.settings.retro = true;
        assert!(s.options().shadows);
        s.settings.retro = false;
        s.apply_edit(Edit::Change(Item::Shadows, 1))?;
        s.apply_edit(Edit::Reset(Item::KurenaiCharacterShadows))?;
        assert!(s.options().shadows && !s.options().lighting.shadows);
        s.apply_edit(Edit::Reset(Item::Shadows))?;
        let actor_shadows = s.options().shadows;
        s.apply_edit(Edit::Change(Item::ShadowCount, 1))?;
        assert_eq!(s.options().lighting.shadow_count, 3);
        assert_eq!(s.options().shadows, actor_shadows);
        s.apply_edit(Edit::Reset(Item::ShadowCount))?;
        s.apply_edit(Edit::Change(Item::PlayerLight, 1))?;
        let light = s.options().debug_light.unwrap();
        s.apply_edit(Edit::Change(Item::LightAxis(0), 1))?;
        assert_eq!(
            s.options().debug_light.unwrap().position[0],
            light.position[0] + 50.
        );
        s.apply_edit(Edit::Change(Item::FollowLight, 1))?;
        assert_eq!(
            s.options().debug_light.unwrap().position,
            projection.eye.to_array()
        );
        s.apply_edit(Edit::Change(Item::FocusLight, 1))?;
        let camera = s.debug.camera.unwrap();
        let target = camera.position + camera.forward() * 450.;
        let w = s.campaign.world().unwrap();
        assert!(s.settings.graphics.lighting.markers);
        assert!(
            w.display
                .lights
                .iter()
                .any(|l| Vec3::from_array(l.position).distance(target) < 0.01)
        );
        assert_eq!(
            s.options().debug_light.unwrap().position,
            camera.position.to_array()
        );
        assert_eq!(projection.eye, w.projection().eye);
        s.settings.retro = true;
        assert!(s.options().debug_light.is_none());
        assert!(!s.options().lighting.enabled);
        s.settings.retro = false;
        assert!(s.options().lighting.enabled);
        s.apply_edit(Edit::Reset(Item::Lighting))?;
        s.apply_edit(Edit::Reset(Item::DebugLight))?;
        s.apply_edit(Edit::Reset(Item::LightMarkers))?;
        assert!(s.options().debug_light.is_none() && !s.debug.light_follow);
        let original = s.settings.graphics.clone();
        s.apply_edit(Edit::Change(Item::FollowLight, 1))?;
        let prior = s.options().debug_light.unwrap();
        s.apply_edit(Edit::Change(Item::ShadowPreview, 1))?;
        let preview = s.options();
        assert!(preview.debug_light.is_some() && preview.lighting.enabled && preview.shading);
        assert!(!preview.shadows && !preview.lighting.fires && !preview.lighting.lamps);
        assert_eq!(preview.lighting.shadow_count, 1);
        s.settings.retro = true;
        assert!(s.options().debug_light.is_none() && s.options().shadows);
        s.settings.retro = false;
        s.apply_edit(Edit::Change(Item::ShadowPreview, 1))?;
        assert_eq!(original, s.settings.graphics);
        assert!(s.debug.light_follow && s.options().debug_light == Some(prior));
        s.apply_edit(Edit::Change(Item::ShadowPreview, 1))?;
        s.apply_edit(Edit::Reset(Item::DebugLight))?;
        assert!(!s.options().lighting.enabled && s.options().debug_light.is_none());
        s.key(Key::F2, true);
        s.apply_edit(Edit::Change(Item::ActorPosition, 1))?;
        let from = s.debug.target;
        s.apply_edit(Edit::Coordinate(0, from[0] + 50))?;
        assert_eq!(s.debug.target[0], from[0] + 50);
        assert!(s.apply_edit(Edit::Coordinate(3, 0)).is_err());
        assert!(s.apply_edit(Edit::Change(Item::KillActor, 1)).is_err());
        s.apply_edit(Edit::Change(Item::PlayerPosition, 1))?;
        assert_eq!(s.debug.target, from);
        s.apply_edit(Edit::Change(Item::ClickKill, 1))?;
        assert!(s.debug.click_kill);
        s.back();
        assert!(!s.debug.click_kill && s.paused);
        s.apply_edit(Edit::Change(Item::Overhead, 1))?;
        s.apply_edit(Edit::Change(Item::PickActorPosition, 1))?;
        assert!(s.pointer([1280, 720], [10., 360.]));
        assert!(s.debug.pick_actor_position && !s.panel.open);
        assert!(s.pointer([1280, 720], [640., 360.]));
        assert!(!s.debug.pick_actor_position && s.panel.open);
        // The overhead ray hits the roof before it reaches the player.
        assert_eq!(s.debug.target.to_array(), [17003, -1908, -8297]);
        s.close();
        s.key(Key::F2, true);
        s.apply_edit(Edit::Change(Item::Hud, 1))?;
        assert!(!s.store.load()?.show_hud);
        s.key(Key::F6, true);
        s.navigate(Action::Right);
        s.navigate(Action::Down);
        s.navigate(Action::Right);
        s.navigate(Action::Confirm);
        let r = s.campaign.quick_request();
        assert_eq!((r.episode, r.layout), (4, 1));
        assert!(!s.paused && !s.menu_active());
        // Switching to Story with two players restores the offline save
        // without starting the selected practice episode.
        s.key(Key::F6, true);
        for _ in 0..3 {
            s.navigate(Action::Down);
        }
        s.navigate(Action::Right);
        for _ in PLAYERS..TITLE {
            s.navigate(Action::Down);
        }
        s.navigate(Action::Confirm);
        assert!(s.campaign.at_title() && s.campaign.coop);
        assert!(s.controls.keyboard_first() && s.campaign.world().is_none());
        s.key(Key::F6, true);
        assert!(matches!(
            s.launcher.as_ref().unwrap().players,
            Players::Keyboard
        ));
        // Episode zero normally starts Ayame. Put Rin in front in armor
        // and select the last unlocked-by-practice model for Ayame.
        for _ in 0..4 {
            s.navigate(Action::Down);
        }
        s.navigate(Action::Right);
        s.navigate(Action::Down);
        s.navigate(Action::Left);
        s.navigate(Action::Down);
        s.navigate(Action::Left);
        for _ in 0..2 {
            s.navigate(Action::Down);
            s.navigate(Action::Confirm);
            // The last available supply is different on each page.
            s.navigate(Action::Up);
            for _ in 0..4 {
                s.navigate(Action::Right);
            }
            s.navigate(Action::Left);
            s.navigate(Action::Back);
        }
        s.navigate(Action::Down);
        s.navigate(Action::Confirm);
        let check = |s: &Session| {
            let w = s.campaign.world().unwrap();
            assert_eq!(w.data.definition.hero, Hero::Rin);
            assert_eq!(w.mission.mode, GameMode::AllMissions);
            assert_eq!(w.display.archive(0), 2);
            assert_ne!(w.player.actor.status & 1, 0);
            assert_eq!(w.partner.as_ref().unwrap().archive(), 9);
            assert_eq!(w.player.actor.inventory.count(10057), 2);
            assert_eq!(
                w.partner
                    .as_ref()
                    .unwrap()
                    .player
                    .actor
                    .inventory
                    .count(10061),
                2
            );
        };
        check(&s);
        for _ in 0..160 {
            s.campaign.read(&mut s.pads, [Some(Default::default()); 2]);
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        }
        assert_eq!(phase(&s), Phase::Running);
        assert_eq!(s.campaign.world().unwrap().mission.game.flags & 9, 0);
        s.key(Key::F6, true);
        assert_eq!(s.launcher.as_ref().unwrap().costumes, [Some(2), Some(4)]);
        assert_eq!(s.launcher.as_ref().unwrap().bags[0].items(), &[57, 57]);
        assert_eq!(s.launcher.as_ref().unwrap().bags[1].items(), &[61, 61]);
        s.navigate(Action::Up);
        s.navigate(Action::Up);
        s.navigate(Action::Up);
        s.navigate(Action::Confirm);
        check(&s);
        s.key(Key::F6, true);
        for _ in 0..3 {
            s.navigate(Action::Down);
        }
        s.navigate(Action::Left);
        s.navigate(Action::Back);
        assert!(s.campaign.coop && s.controls.keyboard_first());
        s.campaign.main_menu()?;
        s.key(Key::F6, true);
        let launcher = s.launcher.as_ref().unwrap();
        assert_eq!((launcher.lead, launcher.costumes), (None, [None; 2]));
        assert!(launcher.bags.iter().all(|b| b.items().is_empty()));
        for (expected, mode) in [
            (21, GameMode::BossPractice),
            (34, GameMode::Survival),
            (32, GameMode::Tutorial),
        ] {
            s.navigate(Action::Up);
            s.navigate(Action::Right);
            s.navigate(Action::Confirm);
            let r = s.campaign.quick_request();
            assert_eq!((r.episode, r.mode), (expected, mode));
            assert!(s.campaign.world().unwrap().partner.is_some());
            s.key(Key::F6, true);
            assert_eq!(s.launcher.as_ref().unwrap().request, r);
            if mode == GameMode::Tutorial {
                s.navigate(Action::Up);
                s.navigate(Action::Confirm);
                assert!(s.campaign.at_title());
            }
        }
        assert!(!file.exists());
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }
}
