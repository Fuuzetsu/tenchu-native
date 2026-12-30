//! JP patrols use the model, weapon and moves already resident for this
//! layout. Placement numbers match the Actors panel and the patrol overlay.
use super::{Event, Lineup, Replacement};
use crate::settings::overlay::Edit;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Editor {
    key: String,
    label: String,
    profiles: BTreeMap<u8, (String, String)>,
    slots: Vec<(usize, u8)>,
    selected: usize,
    active: Lineup,
    saved: Option<Lineup>,
    draft: Lineup,
}

impl Editor {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn current(&self, key: &str, active: &Lineup, saved: Option<&Lineup>) -> bool {
        self.key == key && self.active == *active && self.saved.as_ref() == saved
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn new(
        key: String,
        label: String,
        profiles: BTreeMap<u8, (String, String)>,
        slots: Vec<(usize, u8)>,
        active: &Lineup,
        saved: Option<&Lineup>,
    ) -> Self {
        Self {
            key,
            label,
            profiles,
            slots,
            selected: 0,
            active: active.clone(),
            saved: saved.cloned(),
            draft: active.clone(),
        }
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui, edits: &mut Vec<Edit>) {
        egui::CollapsingHeader::new("Mission guard replacements")
            .default_open(!self.active.is_empty())
            .show(ui, |ui| self.choices(ui, edits));
    }

    fn choices(&mut self, ui: &mut egui::Ui, edits: &mut Vec<Edit>) {
        if self.key.is_empty() {
            ui.weak("Enter a local Story or All Missions episode, including Quick launch. F7 and network rooms use their own rules.");
            return;
        }
        ui.strong(&self.label);
        if self.profiles.len() < 2 {
            ui.weak("This layout has fewer than two interchangeable guard types.");
            return;
        }
        ui.weak("Choose a patrol and change its model, weapon, health and AI together. Its position and route stay in place.");
        let (slot, original) = self.slots[self.selected];
        let title = |i: usize, id: u8| format!("Patrol #{} · Guard {id}", i + 1);
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("kurenai_patrol")
                .selected_text(title(slot, original))
                .show_ui(ui, |ui| {
                    for (index, &(id, guard)) in self.slots.iter().enumerate() {
                        let mut label = title(id, guard);
                        if let Some(pick) = self.draft.get(&id)
                            && let Some(to) = pick.model.strip_prefix("kurenai:guard:")
                        {
                            label.push_str(&format!(" → {to}"));
                        }
                        ui.selectable_value(&mut self.selected, index, label);
                    }
                });
            if ui.button("View start").clicked() {
                edits.push(Edit::EnemyReplacements(Event::Focus(slot)));
            }
            if ui.button("Return camera").clicked() {
                edits.push(Edit::EnemyReplacements(Event::ReturnCamera));
            }
        });
        let (slot, original) = self.slots[self.selected];
        ui.label(format!("Original · {}", self.profiles[&original].1));
        let mut selected = self
            .draft
            .get(&slot)
            .and_then(|pick| {
                self.profiles
                    .iter()
                    .find_map(|(&id, (model, _))| (*model == pick.model).then_some(id))
            })
            .unwrap_or(original);
        egui::ComboBox::from_id_salt("kurenai_guard")
            .width(ui.available_width().min(330.))
            .selected_text(&self.profiles[&selected].1)
            .show_ui(ui, |ui| {
                for (&id, (_, label)) in &self.profiles {
                    ui.selectable_value(&mut selected, id, label);
                }
            });
        if selected == original {
            self.draft.remove(&slot);
        } else {
            self.draft.insert(
                slot,
                Replacement {
                    original: original.into(),
                    model: self.profiles[&selected].0.clone(),
                },
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} changed", self.draft.len()));
            if ui.button("Undo edits").clicked() {
                self.draft.clone_from(&self.active);
            }
            if ui.button("All original").clicked() {
                self.draft.clear();
            }
            if let Some(saved) = &self.saved
                && *saved != self.active
                && ui.button("Saved lineup").clicked()
            {
                self.draft.clone_from(saved);
            }
        });
        ui.weak("Saving restarts this mission and clears rewind. The lineup also applies on future visits to this episode, layout and difficulty.");
        let changed = self.draft != self.active
            || self
                .saved
                .as_ref()
                .map_or(!self.draft.is_empty(), |v| v != &self.draft);
        if ui
            .add_enabled(changed, egui::Button::new("Save and restart mission"))
            .clicked()
        {
            edits.push(Edit::EnemyReplacements(Event::Apply {
                key: self.key.clone(),
                lineup: self.draft.clone(),
            }));
        }
    }
}
