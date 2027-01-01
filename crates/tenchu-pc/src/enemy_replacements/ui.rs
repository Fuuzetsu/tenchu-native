use super::*;
use crate::{settings::overlay::Edit, visuals::appearance::picker};

#[derive(Default)]
pub struct Editor {
    pub open: bool,
    pub allowed: bool,
    pub mission: usize,
    key: String,
    draft: Lineup,
    saved: Lineup,
    selected: Option<usize>,
    search: String,
    model_search: String,
    changed_only: bool,
}

impl Editor {
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        models: &mut picker::State<'_>,
        saved: &Saved,
        notice: &str,
    ) -> Vec<Edit> {
        let game = models.game;
        let Some(library) = models.library else {
            return Vec::new();
        };
        let key = super::key(game);
        if self.key != key {
            self.key = key;
            self.saved = saved.get(&self.key).cloned().unwrap_or_default();
            self.draft = self.saved.clone();
            self.selected = None;
        }
        let rows: Vec<_> = game
            .roster
            .order
            .iter()
            .copied()
            .filter(|&id| {
                id != game.player_id
                    && game
                        .roster
                        .get(id)
                        .script_kind
                        .unwrap_or(game.roster.get(id).kind)
                        != 0xa9
            })
            .collect();
        let label = |id: &str| {
            library
                .get(id)
                .map_or_else(|| id.to_owned(), |b| b.name.clone())
        };
        let mut edits = Vec::new();
        let closed = crate::settings::surface::editor(
            ctx,
            "Mission enemy replacements",
            "enemy-replacements",
            [800., 620.],
            |ui| {
                let height = ui.available_height();
                egui::ScrollArea::vertical().id_salt("replacement-scroll").show(ui, |ui| {
            ui.label(format!("Mission {} · {} · layout {} · {} actors", self.mission, label(&format!("disc:{}", game.player().kind)), game.mission.layout_index + 1, rows.len()));
            if height >= 500.0 { ui.weak("Saved separately for this mission, protagonist and layout. Bosses retain their story role; replacements bring their own moves, health and voice."); }
            if !self.allowed { ui.weak("This lineup can be inspected here. Apply replacements in a regular T1 campaign, outside demos, TRIAL, Studio and Randomizer."); }
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Find original name or actor #…").desired_width(210.0));
                ui.checkbox(&mut self.changed_only, "Changed only");
                if ui.button("Use current lineup").on_hover_text("Copy the currently loaded models, including Randomizer choices, into this draft.").clicked() {
                    self.draft = rows.iter().filter_map(|&id| {
                        let actor = game.roster.get(id);
                        let original = actor.script_kind.unwrap_or(actor.kind);
                        (actor.script_kind.is_some()).then(|| (id, Replacement { original, model: super::model(game,id,library) }))
                    }).collect();
                }
                if ui.button("Restore all originals").clicked() { self.draft.clear(); }
            });
            let query = self.search.to_lowercase();
            let filtered: Vec<_> = rows.iter().copied().filter(|&id| {
                let actor = game.roster.get(id);
                let name = label(&format!("disc:{}",actor.script_kind.unwrap_or(actor.kind)));
                (!self.changed_only || self.draft.contains_key(&id)) && format!("#{id} {name}").to_lowercase().contains(&query)
            }).collect();
            if self.selected.is_none() { self.selected = self.draft.keys().copied().find(|id| filtered.contains(id)).or_else(|| filtered.first().copied()); }
            egui::ScrollArea::vertical().id_salt("replacement-content").max_height((height-218.0).max(170.0)).show(ui, |ui| {
                let list = |ui: &mut egui::Ui, this: &mut Self, models: &mut picker::State<'_>| {
                    egui::ScrollArea::vertical().id_salt("replacement-list").max_height(340.0).show(ui, |ui| {
                        for &id in &filtered {
                            let actor = game.roster.get(id);
                            let original = format!("disc:{}", actor.script_kind.unwrap_or(actor.kind));
                            let replacement = this.draft.get(&id).map(|c| label(&c.model));
                            let text = format!("#{id}  {}\nto {}",label(&original), replacement.as_deref().unwrap_or("Original"));
                            ui.selectable_value(&mut this.selected, Some(id), text).on_hover_ui(|ui| {
                                ui.label(format!("Original: {}", label(&original)));
                                models.preview(ui,&original,egui::vec2(160.0,180.0));
                                if let Some(p)=super::location(game,id) { ui.small(format!("Location: {}, {}, {}",p.x,p.y,p.z)); }
                            });
                        }
                        if filtered.is_empty() { ui.weak("No actors match this filter."); }
                    });
                };
                let width=ui.available_width();
                let side=(width*0.34).clamp(100.0,250.0);
                ui.horizontal_top(|ui| {
                ui.vertical(|ui| { ui.set_width(side); list(ui,self,models); });
                ui.separator();
                ui.vertical(|ui| { ui.set_width((width-side-20.0).max(140.0));
                if let Some(id) = self.selected.filter(|id| rows.contains(id)) {
                    let actor = game.roster.get(id);
                    let original = actor.script_kind.unwrap_or(actor.kind);
                    let original_id = format!("disc:{original}");
                    let current = super::model(game,id,library);
                    ui.label(format!("#{id} · {} · {}", label(&original_id), if actor.scripted || game.mission.story.iter().any(|a| a.kind==original) { "Story actor / boss" } else if actor.patrol.is_some() { "Patrol" } else { "Guard" }));
                    ui.horizontal_wrapped(|ui| {
                        let location=super::location(game,id);
                        ui.small(if let Some(p)=location { format!("{}: {}, {}, {}",if actor.health<0 { "First scripted entry" } else { "Current position" },p.x,p.y,p.z) } else { "No placed position yet".into() });
                        if ui.add_enabled(location.is_some(),egui::Button::new("View location")).clicked() { edits.push(Edit::EnemyReplacements(Event::Focus(id))); }
                        if ui.button("Return camera").clicked() { edits.push(Edit::EnemyReplacements(Event::ReturnCamera)); }
                    });
                    ui.small(format!("Currently loaded: {}",label(&current)));
                    let mut chosen = self.draft.get(&id).map_or(String::new(), |c| c.model.clone());
                    ui.add(egui::TextEdit::singleline(&mut self.model_search).hint_text("Search replacement models…").desired_width(ui.available_width()));
                    let search = self.model_search.to_lowercase();
                    egui::ComboBox::from_id_salt(("enemy-choice",id)).width(ui.available_width().min(440.0)).selected_text(if chosen.is_empty() { "Original".into() } else { label(&chosen) }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut chosen,String::new(),"Original");
                        for body in &library.bodies {
                            if body.character.is_some() && format!("{} {}",body.name,body.id).to_lowercase().contains(&search) {
                                ui.selectable_value(&mut chosen,body.id.clone(),&body.name);
                            }
                        }
                    });
                    if chosen.is_empty() { self.draft.remove(&id); } else { self.draft.insert(id,Replacement { original, model: chosen.clone() }); }
                    let width = (ui.available_width()/2.0-10.0).min(220.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| { ui.label("Original"); models.preview(ui,&original_id,egui::vec2(width,170.0)); });
                        ui.vertical(|ui| { ui.label("Replacement"); models.preview(ui,if chosen.is_empty() { &original_id } else { &chosen },egui::vec2(width,170.0)); });
                    });
                }
                });
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(self.allowed && self.draft!=self.saved,egui::Button::new("Save and restart mission")).clicked() {
                    edits.push(Edit::EnemyReplacements(Event::Apply { key:self.key.clone(),lineup:self.draft.clone() }));
                }
                if ui.button("Discard draft").clicked() { self.draft=self.saved.clone(); }
                ui.label(format!("{} replacements{}",self.draft.len(),if self.draft!=self.saved { " · unsaved" } else { "" }));
            });
            ui.small("Restart retains your current equipment. View location changes only the camera; press F1 to return to this table. Choices are reapplied on retry.");
            if !notice.is_empty() { ui.colored_label(egui::Color32::LIGHT_RED,notice); }
            });
            },
        );
        if closed {
            self.open = false;
        }
        edits
    }

    pub fn applied(&mut self) {
        self.saved = self.draft.clone();
        self.open = false;
    }
}
