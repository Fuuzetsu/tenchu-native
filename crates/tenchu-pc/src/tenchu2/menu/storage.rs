use super::{Edition, Event, Game, Menu};
use crate::disc_storage::{self, Entry};
use crate::{darkness, ui::theme};

#[derive(Default)]
pub(super) struct Storage {
    entries: Vec<Entry>,
    confirm: Option<usize>,
}

impl Menu {
    pub(crate) fn refresh_storage(&mut self) -> tenchu_assets::Result<()> {
        self.storage = None;
        self.storage = Some(Storage {
            entries: disc_storage::list()?,
            confirm: None,
        });
        Ok(())
    }

    pub(super) fn connect_discs(&mut self, ui: &mut egui::Ui) -> Option<Event> {
        let mut event = None;
        ui.label("Browse for a disc or archive. The game and edition are detected automatically.");
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::Button::new(egui::RichText::new("Browse…").strong())
                        .fill(egui::Color32::from_rgb(100, 43, 37)),
                )
                .clicked()
            {
                event = Some(Event::Browse);
            }
            if ui.button("Manage discs…").clicked() {
                self.notice.clear();
                if let Err(error) = self.refresh_storage() {
                    self.notice = error;
                }
            }
        });
        ui.horizontal(|ui| {
            let input = ui.add(
                egui::TextEdit::singleline(&mut self.path)
                    .desired_width((ui.available_width() - 90.0).max(80.0))
                    .hint_text("Or paste a disc, folder or archive path"),
            );
            let ready = !self.path.trim().is_empty();
            if ui
                .add_enabled(ready, egui::Button::new("Connect"))
                .clicked()
                || ready && input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
            {
                event = Some(Event::Connect);
            }
        });
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
        ui.separator();
        ui.strong("Supported games");
        ui.small("Select a connected game. Kurenai and Taizen open their own title screens.");
        let mut row = |name: &str, connected: bool, selected: bool, action: Event| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if selected {
                        ui.colored_label(theme::GOLD, "Selected");
                    } else if connected {
                        ui.label("Connected");
                    } else {
                        ui.weak("Not connected");
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        if connected {
                            if ui.selectable_label(selected, name).clicked() {
                                event = Some(action);
                            }
                        } else {
                            ui.add_space(ui.spacing().button_padding.x);
                            ui.label(name);
                        }
                    });
                });
            });
        };
        for (game, platform) in [
            (Game::Gaisen, ""),
            (Game::Tenchu2(Edition::Europe), ""),
            (Game::Tenchu2(Edition::Japan), ""),
            (Game::Stages(darkness::Edition::Xbox), "Xbox"),
            (Game::Stages(darkness::Edition::Ps2), "PS2 USA"),
        ] {
            let mut name = game.name().to_owned();
            if !platform.is_empty() {
                name.push_str(" · ");
                name.push_str(platform);
            }
            row(
                &name,
                game == Game::Gaisen || self.disc(game).is_some(),
                game == self.selected,
                Event::Select(game),
            );
        }
        row(
            "Tenchu Kurenai · PS2 Japan",
            self.kurenai_connected,
            false,
            Event::SwitchTitle(crate::startup::Destination::Kurenai),
        );
        row(
            "Shinobi Taizen · PSP Japan",
            self.taizen_connected,
            false,
            Event::SwitchTitle(crate::startup::Destination::Taizen),
        );
        ui.separator();
        ui.strong("T1 resource discs");
        ui.small(
            "Demo characters, patrols and regional artwork. Choose T1 menu artwork in F1 → General and HUD artwork in Graphics. Shinobi Gaisen remains the game disc.",
        );
        for edition in tenchu_assets::tenchu1::Edition::ALL {
            let connected = crate::tenchu1::discs::path(edition).is_some_and(|p| p.exists());
            ui.label(format!(
                "{} · {}",
                edition.name(),
                if connected {
                    "Connected"
                } else {
                    "Not connected"
                }
            ));
        }
        event
    }

    pub(super) fn manage_discs(&mut self, ui: &mut egui::Ui) -> Option<Event> {
        let storage = self.storage.as_mut()?;
        if ui.button("‹ Back to game discs").clicked() {
            self.storage = None;
            return None;
        }
        ui.heading("Manage discs");
        ui.label("Remove a path and free the space used by its private copies and unpacked files. Your original files, saves, settings and HD artwork are kept.");
        if storage.entries.is_empty() {
            ui.label("No remembered discs or unused files.");
        }
        for (i, entry) in storage.entries.iter().enumerate() {
            ui.separator();
            ui.strong(entry.name);
            if let Some(path) = &entry.path {
                ui.small(path.display().to_string());
            } else {
                ui.small("Leftover copies and cache files that no connected game uses.");
            }
            if entry.bytes > 0 {
                ui.label(format!("Free {:.1} MiB", entry.bytes as f64 / 1_048_576.0));
            } else {
                ui.small("No private files to delete.");
            }
            if storage.confirm == Some(i) {
                if entry.gaisen() {
                    ui.label("Removing Shinobi Gaisen closes this session. You can still start other games from their own discs.");
                }
                let mut remove = false;
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Cancel").clicked() {
                        storage.confirm = None;
                    }
                    let label = if entry.gaisen() {
                        "Remove and quit"
                    } else {
                        "Confirm removal"
                    };
                    remove = ui.button(label).clicked();
                });
                if remove {
                    storage.confirm = None;
                    return Some(Event::RemoveDisc(entry.clone()));
                }
            } else if ui
                .button(if entry.path.is_some() {
                    "Remove…"
                } else {
                    "Clean up…"
                })
                .clicked()
            {
                storage.confirm = Some(i);
            }
        }
        None
    }
}
