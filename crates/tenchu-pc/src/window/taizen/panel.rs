use super::*;

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Page {
    Settings,
    Missions,
    Controls,
    Saves,
    Games,
}

pub(super) fn hero(id: u8) -> String {
    const NAMES: [&str; 33] = [
        "Rin",
        "Ayame",
        "Rikimaru",
        "Tesshu",
        "Tatsumaru",
        "Onikage",
        "Jyuzou",
        "Shinogi",
        "Shou",
        "Ranzou",
        "Jinnai",
        "Tajima",
        "Yuge",
        "Mr. D",
        "Mifuyu",
        "Gohda",
        "Sekiya",
        "Kiku",
        "Ikomaya",
        "Ogin",
        "Echigoya",
        "Mistress",
        "Magistrate",
        "Ronin",
        "Samurai",
        "Ninja",
        "Kunoichi",
        "Ex Ninja",
        "Ex Kunoichi",
        "Villager",
        "Armored samurai",
        "Masseur",
        "Woman",
    ];
    NAMES.get(id as usize).unwrap_or(&"Unknown").to_string()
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
    pub(super) fn menu(&mut self, ctx: &egui::Context) {
        if self.page.is_none() && self.game.save_request().is_none() {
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
            return;
        }
        let bounds = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background()).rect_filled(
            bounds,
            0.,
            egui::Color32::from_black_alpha(145),
        );
        egui::Window::new("Tenchu    ·    Shinobi Taizen")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(490.)
            .max_width(bounds.width() - 40.)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(9., 7.);
                ui.spacing_mut().button_padding = egui::vec2(9., 5.);
                if self.practice_mission.is_some() {
                    ui.label("Practice saves are temporary. Return to title here to resume your campaign.");
                }
                if let Some(req) = self.game.save_request() {
                    self.files(ui, req);
                    return;
                }
                ui.horizontal(|ui| {
                    for (label, page) in [
                        ("Settings", Page::Settings),
                        ("Missions", Page::Missions),
                        ("Controls", Page::Controls),
                        ("Saves", Page::Saves),
                        ("Games", Page::Games),
                    ] {
                        ui.selectable_value(&mut self.page, Some(page), label);
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height((bounds.height() - 180.).max(100.))
                    .show(ui, |ui| {
                        match self.page {
                            Some(Page::Settings) => self.options(ui),
                            Some(Page::Saves) => self.states(ui),
                            Some(Page::Missions) => self.missions(ui),
                            Some(Page::Controls) => {
                                if ui.button("Edit keyboard and controller bindings").clicked() {
                                    self.controls.editor.open = true;
                                }
                                ui.label("Click the right stick for F1. Use the D-pad to move, Cross to select and Circle to close.");
                                ui.label("Keyboard defaults   ·   PlayStation controls");
                                egui::Grid::new("controls").striped(true).show(ui, |ui| {
                                    for (a, b) in [
                                        ("W A S D", "Analog stick"),
                                        ("Arrow keys", "Directional buttons"),
                                        ("Space  /  Shift", "Cross  /  Circle"),
                                        ("J  /  E", "Square  /  Triangle"),
                                        ("Q  /  K", "L  /  R"),
                                        ("P  /  M", "Start  /  Select"),
                                        ("Enter  /  Backspace", "Confirm  /  Back"),
                                        ("F1  /  F6", "Settings  /  Missions"),
                                        ("F3  /  F4", "Pause or resume  /  Advance one tick"),
                                        ("F8  /  F9", "Filter  /  Screenshot"),
                                        ("F11  /  F12", "Save state  /  Load state"),
                                    ] {
                                        ui.strong(a);
                                        ui.label(b);
                                        ui.end_row();
                                    }
                                });
                            }
                            Some(Page::Games) => {
                                ui.label("Switch games. Unsaved mission progress will be lost.");
                                for title in Destination::ALL {
                                    if title != Destination::Taizen
                                        && ui.button(title.name()).clicked()
                                    {
                                        self.destination = Some(title)
                                    }
                                }
                            }
                            None => {}
                        }
                        if !self.notice.is_empty() {
                            ui.colored_label(egui::Color32::LIGHT_YELLOW, &self.notice);
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Resume").clicked() {
                        self.paused = false;
                        self.page = None;
                    }
                    if ui.button("Return to title").clicked()
                        && let Err(e) = self.restart(None)
                    {
                        self.notice = e;
                    }
                    if ui.button("Fullscreen").clicked() {
                        self.fullscreen = true;
                    }
                    if ui.button("Quit").clicked() {
                        self.close = true;
                    }
                });
            });
    }
    fn options(&mut self, ui: &mut egui::Ui) {
        ui.strong("Language and resources");
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("lang")
                .selected_text(self.settings.language.name())
                .show_ui(ui, |ui| {
                    for &l in self.game.assets().languages() {
                        ui.selectable_value(&mut self.settings.language, l, l.name());
                    }
                });
            #[cfg(not(target_os = "android"))]
            if ui.button("Connect Time of the Assassins…").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("UMD image", source::DISC_EXTENSIONS)
                    .pick_file()
            {
                match import(&path) {
                    Ok(disc) => {
                        self.game.connect(disc);
                        self.notice = "Five additional languages connected.".into()
                    }
                    Err(e) => self.notice = e,
                }
            }
        });
        if self.settings.language != self.game.language()
            && ui.button("Apply language and return to title").clicked()
            && let Err(e) = self.restart(None).and_then(|_| self.settings_changed())
        {
            self.notice = e;
        }
        ui.separator();
        let mut changed = ui
            .checkbox(&mut self.settings.smooth, "Smooth display scaling")
            .changed();
        changed |= ui
            .checkbox(&mut self.settings.integer_scale, "Integer display scaling")
            .changed();
        changed |= ui
            .checkbox(&mut self.settings.swap, "Swap Cross and Circle in menus")
            .changed();
        changed |= ui
            .checkbox(&mut self.settings.muted, "Mute audio")
            .changed();
        ui.separator();
        ui.collapsing("Touch controls", |ui| {
            use crate::touch::Visibility;
            let touch = &mut self.settings.touch;
            ui.horizontal(|ui| {
                changed |= ui
                    .selectable_value(&mut touch.visibility, Visibility::Auto, "Auto")
                    .changed();
                changed |= ui
                    .selectable_value(&mut touch.visibility, Visibility::Always, "Always")
                    .changed();
                changed |= ui
                    .selectable_value(&mut touch.visibility, Visibility::Hidden, "Hidden")
                    .changed();
            });
            changed |= ui
                .add(egui::Slider::new(&mut touch.opacity, 10..=100).text("Opacity"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut touch.size, 60..=140).text("Size"))
                .changed();
            changed |= ui.checkbox(&mut touch.left_handed, "Left-handed").changed();
        });
        ui.strong("Character appearance");
        let old = self.settings.wardrobe;
        ui.horizontal(|ui| {
            for (name, model) in [
                ("Player", &mut self.settings.wardrobe.player),
                ("Other actors", &mut self.settings.wardrobe.others),
            ] {
                ui.label(name);
                egui::ComboBox::from_id_salt(name)
                    .width(120.)
                    .selected_text(model.map(hero).unwrap_or_else(|| "Original".into()))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(model, None, "Original");
                        for id in 0..33 {
                            ui.selectable_value(model, Some(id), hero(id));
                        }
                    });
            }
        });
        if old != self.settings.wardrobe {
            if let Err(e) = self.game.set_wardrobe(self.settings.wardrobe) {
                self.settings.wardrobe = old;
                self.notice = e;
            } else {
                changed = true;
            }
        }
        if let Some(discs) = self.roster.load(Destination::Taizen, false) {
            let selected = &mut self.settings.imported;
            let previous = selected.clone();
            let names = discs
                .library
                .bodies
                .iter()
                .filter(|b| b.parts.len() == 15 && b.has_player_texture())
                .map(|b| (&b.id, &b.name))
                .chain(discs.external.iter().map(|(label, m)| (&m.id, label)))
                .collect::<Vec<_>>();
            let current = names
                .iter()
                .find(|(id, _)| *id == selected)
                .map_or("Taizen outfit", |(_, name)| name.as_str());
            egui::ComboBox::from_label("Imported player")
                .width(228.)
                .selected_text(current)
                .show_ui(ui, |ui| {
                    ui.selectable_value(selected, String::new(), "Taizen outfit");
                    for (id, label) in names {
                        let source = crate::visuals::appearance::picker::Source::of(id);
                        ui.selectable_value(
                            selected,
                            id.clone(),
                            format!("{label} · {}", source.name()),
                        );
                    }
                });
            if !discs.errors.is_empty() {
                ui.collapsing("Disc library notices", |ui| {
                    ui.label(discs.errors.join("\n"));
                });
            }
            if previous != *selected {
                if let Err(e) = self.apply_character() {
                    self.settings.imported = previous;
                    self.notice = e;
                } else {
                    changed = true;
                }
            }
        } else {
            ui.label("Loading connected characters…");
        }
        ui.separator();
        ui.collapsing("Mission music from connected games", |ui| {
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
        });
        if let Some(track) = self.game.music() {
            ui.horizontal(|ui| {
                ui.label(format!("Music   {track}"));
                #[cfg(not(target_os = "android"))]
                if ui.button("Replace…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("Audio", &["wav", "flac", "ogg", "mp3", "at3"])
                        .pick_file()
                {
                    self.settings.tracks.insert(track.clone(), path);
                    self.media.reset();
                    changed = true;
                }
                if self.settings.tracks.contains_key(&track) && ui.button("Original").clicked() {
                    self.settings.tracks.remove(&track);
                    self.media.reset();
                    changed = true;
                }
            });
        }
        #[cfg(not(target_os = "android"))]
        {
            changed |= self.texture_settings(ui);
        }
        if changed {
            self.update = true;
            if let Err(e) = self.settings_changed() {
                self.notice = e;
            }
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
            self.notice = e;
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
            self.notice = e;
        }
    }
}
