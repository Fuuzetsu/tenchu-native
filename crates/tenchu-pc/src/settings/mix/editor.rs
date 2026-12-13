use super::{Preset, Settings, catalog::*};
use crate::{
    settings::{edit::Preference, overlay::Edit},
    visuals::appearance::library::Library,
};
use egui::{ComboBox, Ui};
use std::collections::BTreeSet;
use tenchu_core::game::moveset::T2_ACTIONS;

struct Source {
    id: String,
    label: String,
    actions: BTreeSet<i16>,
}

impl Source {
    fn supports(&self, actions: &[i16]) -> bool {
        if actions == MAIN {
            // Characters finish their neutral chains after different numbers of hits.
            self.actions.contains(&MAIN[0]) && self.actions.contains(&MAIN[1])
        } else {
            actions.iter().all(|a| self.actions.contains(a))
        }
    }
}

pub(crate) struct Editor {
    sources: Vec<Source>,
    draft: Preset,
    search: String,
    deleting: bool,
}

impl Editor {
    pub(crate) fn new(library: &Library, models: &[(String, String)], settings: &Settings) -> Self {
        let mut sources: Vec<_> = models
            .iter()
            .filter_map(|(id, name)| {
                let body = library.style(id)?;
                let game = if id.starts_with("tenchu2") {
                    "T2"
                } else if id.starts_with("woh:") || id.starts_with("rfd:") {
                    "T3"
                } else {
                    "T1"
                };
                let actions = T2_ACTIONS
                    .iter()
                    .filter_map(|&(action, _)| library.pick_move(body, action).map(|_| action))
                    .collect::<BTreeSet<_>>();
                if actions.is_empty() {
                    return None;
                }
                Some(Source {
                    id: id.clone(),
                    label: format!("{game} · {name}"),
                    actions,
                })
            })
            .collect();
        sources.sort_by_key(|s| match s.id.as_str() {
            "disc:0" | "disc:1" => 0,
            id if id.ends_with(":rikimaru")
                || id.ends_with(":ayame")
                || id.ends_with(":tatumaru")
                || id.ends_with(":tesshu") =>
            {
                1
            }
            _ => 2,
        });
        let mut editor = Self {
            sources,
            draft: Preset::default(),
            search: String::new(),
            deleting: false,
        };
        editor.draft = settings
            .preset(&settings.moveset_model)
            .cloned()
            .unwrap_or_else(|| editor.blank(settings));
        editor
    }

    fn blank(&self, settings: &Settings) -> Preset {
        let base = settings
            .moveset_id()
            .and_then(|id| self.sources.iter().find(|s| s.id == id))
            .or_else(|| self.sources.first())
            .map(|s| s.id.clone())
            .unwrap_or_default();
        let name = (1..)
            .map(|n| format!("My style {n}"))
            .find(|name| settings.mixed_styles.iter().all(|p| p.name != *name))
            .unwrap();
        Preset {
            base,
            name,
            ..Default::default()
        }
    }

    fn assign(&mut self, actions: &[i16], source: Option<usize>) {
        if actions.is_empty() {
            if let Some(i) = source {
                self.draft.base.clone_from(&self.sources[i].id);
            }
            return;
        }
        for a in actions {
            if let Some(s) = source
                .map(|i| &self.sources[i])
                .filter(|s| s.actions.contains(a))
            {
                self.draft.moves.insert(*a, s.id.clone());
            } else {
                self.draft.moves.remove(a);
            }
        }
    }

    fn selected(&self, actions: &[i16]) -> &str {
        let Some(&first) = actions.first() else {
            return self
                .sources
                .iter()
                .find(|s| s.id == self.draft.base)
                .map_or("Unavailable base", |s| s.label.as_str());
        };
        let Some(id) = self.draft.moves.get(&first) else {
            return if actions.iter().any(|a| self.draft.moves.contains_key(a)) {
                "Custom hits"
            } else {
                "Use base"
            };
        };
        let Some(source) = self
            .sources
            .iter()
            .find(|s| s.id == *id && s.actions.contains(&first))
        else {
            return "Unavailable · use base";
        };
        if !source.supports(actions)
            || actions
                .iter()
                .any(|a| self.draft.moves.get(a) != source.actions.contains(a).then_some(id))
        {
            return "Custom hits";
        }
        &source.label
    }

    fn row(&mut self, ui: &mut Ui, label: &str, actions: &[i16]) {
        let wide = ui.available_width() >= 465.;
        let layout = if wide {
            egui::Layout::left_to_right(egui::Align::Center)
        } else {
            egui::Layout::top_down(egui::Align::Min)
        };
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 25.), layout, |ui| {
            ui.add_sized(
                [ui.available_width().min(235.), 22.],
                egui::Label::new(label).wrap().halign(egui::Align::Min),
            );
            let selected = self.selected(actions).to_owned();
            let width = ui.available_width().min(370.);
            let mut choice = None;
            let response = ComboBox::from_id_salt(("mix-action", label))
                .selected_text(&selected)
                .width(width)
                .truncate()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show_ui(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .desired_width((width - 28.).max(100.))
                            .hint_text("Find a game or character…"),
                    );
                    if !actions.is_empty()
                        && ui
                            .selectable_label(selected == "Use base", "Use base")
                            .clicked()
                    {
                        choice = Some(None);
                        ui.close_menu();
                    }
                    let search = self.search.trim().to_lowercase();
                    for (i, source) in self.sources.iter().enumerate() {
                        if !source.supports(actions)
                            || !source.label.to_lowercase().contains(&search)
                        {
                            continue;
                        }
                        if ui
                            .selectable_label(selected == source.label, &source.label)
                            .clicked()
                        {
                            choice = Some(Some(i));
                            ui.close_menu();
                        }
                    }
                })
                .response;
            if response.clicked() {
                self.search.clear();
            }
            if let Some(choice) = choice {
                self.assign(actions, choice);
            }
        });
    }

    fn presets(&mut self, ui: &mut Ui, settings: &Settings, edits: &mut Vec<Edit>) -> bool {
        let mut done = false;
        ui.horizontal_wrapped(|ui| {
            ui.label("Preset");
            let active = settings.preset(&self.draft.id);
            ComboBox::from_id_salt("saved-mixes")
                .width(180.)
                .truncate()
                .selected_text(active.map_or("New style", |p| p.name.as_str()))
                .show_ui(ui, |ui| {
                    for p in &settings.mixed_styles {
                        if ui
                            .selectable_label(p.id == self.draft.id, &p.name)
                            .clicked()
                        {
                            self.draft = p.clone();
                            self.deleting = false;
                        }
                    }
                });
            if ui.button("New").clicked() {
                self.draft = self.blank(settings);
                self.deleting = false;
            }
            if !self.draft.id.is_empty() && ui.button("Delete…").clicked() {
                self.deleting = true;
            }
        });
        if self.deleting {
            ui.label("Delete this preset and clear its combat style slots?");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Delete preset").clicked() {
                    edits.push(Edit::Preference(Preference::DeleteStyle(
                        self.draft.id.clone(),
                    )));
                    done = true;
                }
                if ui.button("Keep").clicked() {
                    self.deleting = false;
                }
            });
            return done;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Name");
            ui.add(
                egui::TextEdit::singleline(&mut self.draft.name)
                    .desired_width(180.)
                    .char_limit(48),
            );
            let name = self.draft.name.trim();
            let existing = settings
                .mixed_styles
                .iter()
                .find(|p| p.name.to_lowercase() == name.to_lowercase());
            let available = self.sources.iter().any(|s| s.id == self.draft.base);
            let valid = !name.is_empty() && existing.is_none_or(|p| p.id == self.draft.id);
            if ui
                .add_enabled(valid && available, egui::Button::new("Save & use"))
                .clicked()
            {
                edits.push(Edit::Preference(Preference::SaveStyle(self.draft.clone())));
                done = true;
            }
            if !self.draft.id.is_empty()
                && ui
                    .add_enabled(
                        valid && available && existing.is_none(),
                        egui::Button::new("Save as new"),
                    )
                    .on_hover_text("Enter a new name to keep both styles.")
                    .clicked()
            {
                let mut copy = self.draft.clone();
                copy.id.clear();
                edits.push(Edit::Preference(Preference::SaveStyle(copy)));
                done = true;
            }
            if !valid {
                ui.label("Choose a unique name.");
            }
        });
        done
    }

    fn moves(&mut self, ui: &mut Ui) {
        ui.separator();
        self.row(ui, "Base style", &[]);
        ui.weak("The base supplies equipment, voice and unchanged moves. Pick a source for a chain or edit its hits below. Only compatible sources appear.");
        if self.draft.moves.iter().any(|(a, id)| {
            !self
                .sources
                .iter()
                .any(|s| s.id == *id && s.actions.contains(a))
        }) {
            ui.colored_label(
                egui::Color32::GOLD,
                "Some moves are unavailable. They use the base until you reconnect the disc.",
            );
        }
        for &(label, actions) in COMBAT {
            self.row(ui, label, actions);
        }
        ui.weak("Choosing a back special enables Down + Square for this preset. Use base follows the Movement setting.");
        for (title, group) in [
            ("Individual hits and branches", HITS),
            ("Movement, turns and draw", MOVEMENT),
            ("Crouching, rolls and walls", CROUCH),
            ("Jumps", JUMPS),
        ] {
            ui.collapsing(title, |ui| {
                for &(action, label) in group {
                    self.row(ui, label, &[action]);
                }
            });
        }
        if ui.button("Reset all moves to base").clicked() {
            self.draft.moves.clear();
        }
    }

    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        settings: &Settings,
        edits: &mut Vec<Edit>,
    ) -> bool {
        let mut done = false;
        egui::Modal::new("fighting-styles".into()).show(ctx, |ui| {
            ui.set_width((ctx.screen_rect().width() - 48.).clamp(220., 665.));
            ui.horizontal_wrapped(|ui| {
                ui.heading("Mix fighting styles");
                if ui.button("Cancel").clicked() {
                    done = true;
                }
            });
            egui::ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() - 110.).max(110.))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    done |= self.presets(ui, settings, edits);
                    if !self.deleting {
                        self.moves(ui);
                    }
                });
        });
        done
    }
}

#[cfg(test)]
mod tests;
