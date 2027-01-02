use super::*;
use crate::{
    campaign::Action,
    controls,
    settings::{
        self,
        menu::{Item, Page},
        overlay::{self, Edit},
        runtime::Runtime,
        taizen,
    },
};

const RUNTIME: Runtime = Runtime::Taizen;

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Dialog {
    Missions,
    Randomizer,
    Audio,
    Assets,
    Exit,
    Benchmark,
}

pub(super) struct Shuffle {
    seed: String,
    round: u32,
    shuffle_missions: bool,
    heroes: usize,
    assignments: bool,
    position: usize,
}

impl Default for Shuffle {
    fn default() -> Self {
        Self {
            seed: "Shinobi".into(),
            round: 1,
            shuffle_missions: true,
            heroes: 1,
            assignments: true,
            position: 1,
        }
    }
}
impl Shuffle {
    fn stages(&self) -> Vec<(u8, Option<u8>)> {
        use crate::randomizer::random::Random;
        let mut order = (0..if self.assignments { 50 } else { 40 }).collect::<Vec<_>>();
        if self.shuffle_missions {
            Random::new(&self.seed, self.round, "taizen/missions", 0).shuffle(&mut order);
        }
        order
            .into_iter()
            .map(|id| {
                let mut random =
                    Random::new(&self.seed, self.round, "taizen/character", u32::from(id));
                let character = match self.heroes {
                    0 => None,
                    1 => Some(Game::story_character(random.index(5) as u8 * 8)),
                    _ => Some(random.index(33) as u8),
                };
                (id, character)
            })
            .collect()
    }
}
impl Session {
    pub(super) fn randomize(&mut self) {
        if !self.modal() {
            self.dialog = Some(Dialog::Randomizer);
            self.controls.clear();
        }
    }
    fn randomizer_ui(&mut self, ui: &mut egui::Ui) {
        let r = &mut self.randomizer;
        ui.horizontal(|ui| {
            ui.label("Seed");
            ui.text_edit_singleline(&mut r.seed);
            ui.label("Round");
            ui.add(egui::DragValue::new(&mut r.round).range(1..=99999));
            if ui.button("Shuffle again").clicked() {
                r.round = r.round % 99999 + 1;
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut r.shuffle_missions, "Shuffle missions");
            ui.checkbox(&mut r.assignments, "Include assignments");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Play as");
            for (i, label) in ["Story character", "Random lead", "Any of 33"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut r.heroes, i, *label);
            }
        });
        let stages = r.stages();
        r.position = r.position.clamp(1, stages.len());
        ui.separator();
        ui.label("Choose a stage to practice. The campaign and editor saves stay unchanged.");
        ui.add(egui::Slider::new(&mut r.position, 1..=stages.len()).text("Stage"));
        let (id, character) = stages[r.position - 1];
        let label = |id, character: Option<u8>| {
            format!(
                "{}  ·  {}",
                mission(id),
                hero(character.unwrap_or_else(|| Game::story_character(id)))
            )
        };
        let launch = ui
            .button(format!("Play  ·  {}", label(id, character)))
            .clicked();
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("taizen-order")
            .max_height(170.)
            .show(ui, |ui| {
                for (i, &(m, h)) in stages.iter().enumerate() {
                    ui.selectable_value(
                        &mut r.position,
                        i + 1,
                        format!("{:02}   {}", i + 1, label(m, h)),
                    );
                }
            });
        if launch {
            self.mission = id;
            self.character = character;
            if let Err(e) = self.restart(Some(id)) {
                self.panel.notice = e;
            }
        }
    }
}

#[test]
fn shuffling_keeps_every_mission_and_preserves_independent_character_rolls() {
    let mut options = Shuffle {
        heroes: 2,
        ..Default::default()
    };
    let mut plan = options.stages();
    assert_eq!(options.stages(), plan);
    options.shuffle_missions = false;
    assert_ne!(options.stages(), plan);
    plan.sort_unstable();
    assert_eq!(options.stages(), plan);
    assert!(plan.iter().all(|(_, c)| c.is_some_and(|id| id < 33)));
}

pub(super) fn hero(id: u8) -> String {
    taizen::NAMES
        .get(usize::from(id))
        .unwrap_or(&"Unknown")
        .to_string()
}
fn mission(id: u8) -> String {
    if id < 40 {
        format!("{} · Story {}", hero(Game::story_character(id)), 1 + id % 8)
    } else {
        format!("Assignment {}", id - 39)
    }
}
fn slot_name(slot: usize) -> String {
    if slot == 0 {
        "Player profile".into()
    } else {
        format!(
            "{} · Stage {:02}",
            ["Solo", "Versus", "Co-op"][(slot - 1) / 16],
            1 + (slot - 1) % 16
        )
    }
}
impl Session {
    fn files(&mut self, ui: &mut egui::Ui, req: tenchu_taizen::SaveRequest) {
        let action = if req.saving() {
            "Save"
        } else if req.deleting() {
            "Delete"
        } else {
            "Load"
        };
        if let Some(slot) = self.confirm {
            ui.label(format!(
                "{} {}?",
                if req.deleting() {
                    "Delete"
                } else {
                    "Overwrite"
                },
                slot_name(slot)
            ));
            ui.horizontal(|ui| {
                if ui.button(action).clicked() {
                    self.game.select_save(Some(slot));
                    self.confirm = None;
                }
                if ui.button("Back").clicked() {
                    self.confirm = None;
                }
            });
            return;
        }
        ui.heading(format!("{action} data"));
        egui::ScrollArea::vertical()
            .max_height(225.)
            .show(ui, |ui| {
                for slot in req.slots() {
                    let taken = self.game.saves().occupied(slot);
                    let label = slot_name(slot) + if taken { "" } else { "     Empty" };
                    if ui
                        .add_enabled(taken || req.saving(), egui::Button::new(label))
                        .clicked()
                    {
                        if taken && (req.deleting() || req.saving()) {
                            self.confirm = Some(slot)
                        } else {
                            self.game.select_save(Some(slot))
                        }
                    }
                }
            });
        if ui.button("Cancel").clicked() {
            self.game.select_save(None);
        }
    }

    fn audio(&mut self, ui: &mut egui::Ui) {
        use crate::audio::replacements::Event;
        let mut events = Vec::new();
        self.mission_music.show(ui, &mut events, false);
        for event in events {
            match event {
                Event::MissionPreview => self.media.preview(self.mission_music.clip().cloned()),
                Event::Stop => self.media.preview(None),
                _ => {}
            }
        }
        let mut changed = false;
        if let Some(track) = self.game.music() {
            ui.horizontal(|ui| {
                ui.label(format!("Music   {track}"));
                #[cfg(not(target_os = "android"))]
                if ui.button("Replace…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("Audio", &["wav", "flac", "ogg", "mp3", "at3"])
                        .pick_file()
                {
                    self.settings.taizen.tracks.insert(track.clone(), path);
                    self.media.reset();
                    changed = true;
                }
                if self.settings.taizen.tracks.contains_key(&track)
                    && ui.button("Original").clicked()
                {
                    self.settings.taizen.tracks.remove(&track);
                    self.media.reset();
                    changed = true;
                }
            });
        }

        if changed {
            self.save();
        }
    }
    fn missions(&mut self, ui: &mut egui::Ui) {
        ui.strong("Quick launch");
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("mission")
                .width(190.)
                .selected_text(mission(self.mission))
                .show_ui(ui, |ui| {
                    for id in 0..50 {
                        ui.selectable_value(&mut self.mission, id, mission(id));
                    }
                });
            egui::ComboBox::from_id_salt("hero")
                .selected_text(
                    self.character
                        .map(hero)
                        .unwrap_or_else(|| "Story character".into()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.character, None, "Story character");
                    for id in 0..33 {
                        ui.selectable_value(&mut self.character, Some(id), hero(id));
                    }
                });
        });
        ui.label("Practice leaves campaign saves unchanged. Press Start to deploy.");
        if ui.button("Choose equipment").clicked()
            && let Err(e) = self.restart(Some(self.mission))
        {
            self.panel.notice = e;
        }
        ui.separator();
        ui.strong("Local multiplayer");
        ui.label("Choose Host on one screen and Join on the other. Player 1 keeps the save file.");
        ui.checkbox(
            &mut self.keyboard_first,
            "Player 1 uses the keyboard, Player 2 uses a controller",
        );
        if ui.button("Open two linked lobbies").clicked()
            && let Err(e) = self.multiplayer()
        {
            self.panel.notice = e;
        }
    }
}

impl Session {
    pub(super) fn save(&mut self) {
        self.update = true;
        if let Err(error) = self.settings_changed() {
            self.notify(error);
        }
    }
    pub(super) fn notify(&mut self, message: String) {
        if self.tools_open() {
            self.panel.notice = message;
        } else {
            self.toast = Some((Instant::now(), message));
        }
    }
    pub(super) fn tools_open(&self) -> bool {
        self.multiplayer.open
            || self.panel.open
            || self.dialog.is_some()
            || self.game.save_request().is_some()
            || self.report_save.active()
    }
    pub(super) fn modal(&self) -> bool {
        self.controls.editor.open
            || self.presets.open
            || self.panel.campaigns.open
            || self.panel.touch_controls
            || self.dialog.is_some()
            || self.game.save_request().is_some()
    }
    pub(super) fn close_tools(&mut self) {
        self.panel.open = false;
        self.panel.search.clear();
        self.panel.campaigns.open = false;
        self.panel.touch_controls = false;
        self.dialog = None;
        self.presets.open = false;
        self.controls.clear();
        self.media.preview(None);
    }
    pub(super) fn back(&mut self) {
        if self.game.save_request().is_some() {
            if self.confirm.take().is_none() {
                self.game.select_save(None);
            }
        } else if self.dialog.take().is_some() {
            self.media.preview(None);
        } else if self.panel.campaigns.open {
            self.panel.campaigns.open = false;
        } else if self.presets.open {
            self.presets.open = false;
        } else if self.panel.layout_editor.take().is_some() {
        } else if self.panel.touch_controls {
            self.panel.touch_controls = false;
        } else if self.panel.edit.take().is_none() && !self.panel.search.clear() {
            if self.panel.open {
                self.close_tools();
            } else if self.debug.click_kill
                || self.debug.click_teleport
                || self.debug.teleport_armed
            {
                self.debug.click_kill = false;
                self.debug.click_teleport = false;
                self.debug.teleport_armed = false;
                self.debug.pick_actor_position = false;
            } else if self.debug.camera.is_some() || self.debug.follow_camera.is_some() {
                self.debug.return_camera();
                self.practice = Default::default();
                self.update = true;
            } else {
                self.toggle_settings();
            }
        }
        self.controls.clear();
    }
    pub(super) fn toggle_settings(&mut self) {
        if self.tools_open() {
            self.back();
            return;
        }
        self.panel.open = true;
        self.panel.notice = if self.practice_mission.is_some() {
            "Practice uses temporary saves. Use Tools to return to the title.".into()
        } else {
            String::new()
        };
        self.controls.clear();
    }
    pub(super) fn quick(&mut self) {
        if self.dialog == Some(Dialog::Missions) {
            self.back();
        } else if !self.modal() {
            self.dialog = Some(Dialog::Missions);
            self.controls.clear();
        }
    }
    pub(super) fn pause(&mut self, step: bool) {
        if self.rewind.preview
            && let Err(e) = self.branch_rewind()
        {
            self.notify(e);
            return;
        }
        self.close_tools();
        self.step = step;
        self.paused = step || !self.paused;
    }
    fn page(&mut self, delta: i32) {
        let pages = RUNTIME.pages();
        let page = settings::edit::cycle(self.panel.page, pages, delta);
        self.panel.select_page(page);
    }
    fn rows(&self) -> Vec<settings::menu::Row> {
        settings::menu::rows_for(
            RUNTIME,
            self.panel.page,
            &self.settings,
            &self.debug,
            self.paused,
        )
    }
    fn navigate(&mut self, action: Action) {
        if matches!(action, Action::Back) {
            self.back();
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
    pub(super) fn controller(&mut self, pressed: u16, events: &mut Vec<egui::Event>) {
        use tenchu_kurenai::input as pad;
        if pressed & pad::R3 != 0 {
            self.toggle_settings();
            return;
        }
        if self.controls.capturing() {
            return;
        }
        let buttons = if self.game.save_request().is_some() {
            settings::MenuButtons::from(!self.settings.taizen.cross_confirm)
        } else {
            self.settings.menu_buttons()
        };
        let command = controls::gamepad_command(pressed, false, false, buttons);
        if self.modal() {
            let Some(controls::Command::Menu(action)) = command else {
                return;
            };
            let (key, shift) = match action {
                Action::Back => {
                    if self.controls.editor.open {
                        self.controls.editor_key(KeyCode::Escape);
                    } else {
                        self.back();
                    }
                    return;
                }
                Action::Up | Action::Left => (egui::Key::Tab, true),
                Action::Down | Action::Right => (egui::Key::Tab, false),
                Action::Start | Action::Confirm => (egui::Key::Enter, false),
                _ => return,
            };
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
        } else if pressed & pad::L1 != 0 {
            self.page(-1);
        } else if pressed & pad::R1 != 0 {
            self.page(1);
        } else if let Some(controls::Command::Menu(action)) = command {
            self.navigate(action);
        }
    }
    fn navigation(&mut self, ctx: &egui::Context) {
        use egui::{Key as K, Modifiers as M};
        if self.modal() || self.panel.search.active() || ctx.wants_keyboard_input() {
            return;
        }
        ctx.input_mut(|keys| {
            if keys.consume_key(M::SHIFT, K::Tab) || keys.consume_key(M::NONE, K::PageUp) {
                self.page(-1);
            }
            if keys.consume_key(M::NONE, K::Tab) || keys.consume_key(M::NONE, K::PageDown) {
                self.page(1);
            }
            if keys.consume_key(M::NONE, K::R)
                && self.panel.can_reset_selected()
                && let Some(item) = self
                    .panel
                    .hovered
                    .or_else(|| self.rows().get(self.panel.row).map(|row| row.item))
            {
                self.edit(Edit::Reset(item));
            }
            for (key, action) in [
                (K::ArrowUp, Action::Up),
                (K::ArrowDown, Action::Down),
                (K::ArrowLeft, Action::Left),
                (K::ArrowRight, Action::Right),
                (K::Space, Action::Confirm),
                (K::Enter, Action::Confirm),
            ] {
                if keys.consume_key(M::NONE, key) {
                    self.navigate(action);
                }
            }
        });
    }
    // The European title draws its Start prompt at the foot of the PSP image.
    pub(super) fn title_bar(&mut self, ctx: &egui::Context) -> egui::Rect {
        let mut screen = ctx.screen_rect();
        if self.title() {
            let bar = egui::Area::new("taizen-title".into())
                .anchor(egui::Align2::CENTER_BOTTOM, [0., -6.])
                .show(ctx, |ui| {
                    ui.set_max_width((screen.width() - 12.).max(1.));
                    ui.spacing_mut().interact_size.y = 36.;
                    ui.horizontal_wrapped(|ui| {
                        if let Some(game) = Destination::Taizen.title_buttons(ui) {
                            self.destination = Some(game);
                        }
                    });
                });
            screen.max.y = (bar.response.rect.top() - 6.).max(screen.top() + 1.);
        }
        screen
    }

    pub(super) fn gallery(&mut self, ctx: &egui::Context) {
        if self.panel.cast.loading
            && let Some(discs) = self.roster.load(Destination::Taizen, false)
        {
            discs.populate(&mut self.panel);
            self.panel.cast.loading = false;
        }
        if let Some(id) = self.panel.cast.requested.take() {
            let portrait = self
                .preview_model(&id)
                .map(|image| ctx.load_texture(&id, image, egui::TextureOptions::LINEAR));
            self.panel.cast.portraits.insert(id, portrait);
        }
    }

    pub(super) fn preview_model(&self, id: &str) -> Result<egui::ColorImage> {
        let character = if let Some(native) = id.strip_prefix("pack:taizen/") {
            self.game
                .character(native.parse().map_err(|_| "Invalid Taizen outfit")?)?
        } else {
            let target = self.game.character(2)?.mesh.inverse_bind;
            self.roster
                .discs
                .as_ref()
                .ok_or("Character library unavailable")?
                .fitted_model(id, target)?
                .1
        };
        let player = id
            .strip_prefix("pack:taizen/")
            .and_then(|id| id.parse::<u8>().ok())
            .unwrap_or(2);
        let profile = self.game.fighter(player)?;
        let hero = crate::darkness::movesets::portable::hero(&profile, "preview")?;
        let idle = hero
            .motions
            .iter()
            .find(|m| m.action == 0)
            .and_then(|m| m.frames.first())
            .ok_or("Missing Taizen stance")?;
        crate::window::portrait::skinned(character, &hero.rig, idle)
    }

    pub(super) fn menu(
        &mut self,
        ctx: &egui::Context,
        screen: egui::Rect,
        gpu: &egui_wgpu::RenderState,
    ) {
        if self.multiplayer.active() {
            if let Some(event) = self.multiplayer.show(ctx, || self.clipboard.take()) {
                self.room_action(event);
            }
        } else if let Some(req) = self.game.save_request() {
            if settings::surface::editor(
                ctx,
                "Shinobi Taizen · Save data",
                "taizen-files",
                [480., 385.],
                |ui| self.files(ui, req),
            ) {
                self.back();
            }
        } else if let Some(dialog) = self.dialog {
            let title = match dialog {
                Dialog::Audio => "Custom audio",
                Dialog::Assets => "Visual assets",
                Dialog::Exit => "Quit Shinobi Taizen?",
                Dialog::Randomizer => "Randomizer · Shinobi Taizen",
                Dialog::Missions => "Quick launcher · Shinobi Taizen",
                Dialog::Benchmark => "Benchmarks · Shinobi Taizen",
            };
            let mut done = false;
            let closed = settings::surface::editor(ctx, title, "taizen-tool", [630., 450.], |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match dialog {
                        Dialog::Missions => self.missions(ui),
                        Dialog::Randomizer => self.randomizer_ui(ui),
                        Dialog::Audio => self.audio(ui),
                        Dialog::Assets => {
                            #[cfg(not(target_os = "android"))]
                            if self.texture_settings(ui) {
                                self.save();
                            }
                            #[cfg(target_os = "android")]
                            ui.label("Load PNGs using the desktop texture manager.");
                        }
                        Dialog::Benchmark => self.benchmark_ui(ui, gpu),
                        Dialog::Exit => {
                            ui.label("Unsaved progress will be lost.");
                            if ui.button("Quit").clicked() {
                                self.close = true;
                            }
                        }
                    }
                    if !self.panel.notice.is_empty() {
                        ui.colored_label(crate::ui::theme::AMBER, &self.panel.notice);
                    }
                    ui.separator();
                    done = ui.button("Back").clicked();
                });
            });
            if (done || closed) && self.dialog.is_some() {
                self.back();
            }
        } else if self.panel.open || self.rewind.preview {
            if self.panel.open {
                self.navigation(ctx);
                if self.panel.page == Page::PlayerModel || self.panel.model_picker {
                    self.gallery(ctx);
                }
                self.refresh_practice();
            }
            let open = self.panel.open;
            let edits = overlay::show(
                ctx,
                &mut self.panel,
                overlay::State {
                    runtime: RUNTIME,
                    settings: &self.settings,
                    debug: &self.debug,
                    paused: self.paused,
                    lights: 0,
                    samples: &[1],
                },
                Some(&self.presets.library),
                None,
            );
            if open && !self.panel.open {
                self.close_tools();
            }
            for edit in edits {
                self.edit(edit);
            }
            if let Some(choice) = self.presets.show(ctx, &self.settings) {
                self.edit(Edit::Preset(choice));
            }
            self.controls.show_bindings(ctx);
        } else if !self.debug.photo_mode {
            if self.settings.show_fps {
                egui::Area::new("taizen-fps".into())
                    .anchor(egui::Align2::RIGHT_TOP, [-12., 12.])
                    .show(ctx, |ui| {
                        let (renderer, size) = if let Some(surface) = self.surface {
                            ("GPU", surface.size)
                        } else {
                            let name = if self.media.frame().is_some() {
                                "Movie"
                            } else {
                                "CPU"
                            };
                            (name, self.texture.as_ref().unwrap().size_vec2())
                        };
                        ui.label(format!(
                            "{:.0} FPS · Tick {} · {renderer} {:.0} × {:.0}",
                            self.fps,
                            self.game.frame(),
                            size.x,
                            size.y
                        ));
                    });
            }
            let message = self
                .toast
                .as_ref()
                .filter(|(time, _)| time.elapsed() < Duration::from_secs(3))
                .map(|(_, text)| text.as_str())
                .or_else(|| {
                    self.paused
                        .then_some("Paused   ·   F3 Resume   ·   F4 Step")
                });
            if let Some(text) = message {
                egui::Area::new("taizen-status".into())
                    .anchor(egui::Align2::CENTER_TOP, [0., 10.])
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(text));
                    });
            }
        }
        if self.settings.show_performance && !self.debug.photo_mode {
            let mut visible = true;
            self.performance
                .show(ctx, &mut visible, self.panel.open, false, false);
            if !visible {
                self.edit(Edit::Change(Item::Performance, 1));
            }
        }
        if self.panel.touch_controls {
            self.touch.suspend();
        } else {
            let mode = if self.debug.camera.is_some() {
                crate::touch::Mode::FreeCamera
            } else if self.paused {
                crate::touch::Mode::Paused
            } else if self.media.frame().is_some() || self.game.at_title() {
                crate::touch::Mode::Title
            } else if self.game.menu_controls() {
                crate::touch::Mode::Menus
            } else {
                crate::touch::Mode::Gameplay
            };
            let tools = self.tools_open();
            self.touch.bandage = self.world.bleeding.is_some();
            self.touch
                .layout(screen, self.settings.touch, mode, tools, false);
            if !self.debug.photo_mode || tools {
                self.touch.paint(ctx, self.settings.touch);
            }
        }
        self.controls.touch(self.touch.sample());
    }
}
