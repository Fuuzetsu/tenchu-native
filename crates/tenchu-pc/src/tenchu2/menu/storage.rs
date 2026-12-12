use super::{Event, Menu};
use crate::disc_storage::{self, Entry};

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

    pub(super) fn manage_discs(&mut self, ui: &mut egui::Ui) -> Option<Event> {
        let Some(storage) = &mut self.storage else {
            if ui.button("Manage discs…").clicked() {
                self.notice.clear();
                if let Err(error) = self.refresh_storage() {
                    self.notice = error;
                }
            }
            return None;
        };
        if ui.button("‹ Back to connected games").clicked() {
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
                    ui.label("Removing Shinobi Gaisen will close the game. Choose your disc again before playing.");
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
