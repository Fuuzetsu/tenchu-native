use std::path::PathBuf;
use tenchu_assets::{
    Result,
    darkness::{
        layout::{self, Selection},
        stages,
    },
};
use tenchu_core::ai::Difficulty;

pub struct Menu {
    pub path: Option<PathBuf>,
    pub stages: Vec<u8>,
    pub choice: Selection,
    pub native: bool,
    pub hero: usize,
    pub guards: usize,
    pub tracks: Vec<tenchu_assets::audio::stream::Track>,
    pub music: Option<usize>,
    pub notice: String,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            path: None,
            stages: Vec::new(),
            choice: Selection::default(),
            native: false,
            hero: 0,
            guards: 32,
            tracks: Vec::new(),
            music: None,
            notice: String::new(),
        }
    }
}

pub enum Event {
    Refresh,
    Play,
}

impl Menu {
    pub fn refresh(&mut self) -> Result<()> {
        let path = super::path();
        if self.path == path && !self.stages.is_empty() {
            return Ok(());
        }
        self.path = path;
        self.music = None;
        self.stages.clear();
        self.tracks.clear();
        let Some(path) = &self.path else {
            return Ok(());
        };
        let disc = crate::source::open_disc(path)?;
        tenchu_assets::darkness::executable(&disc)?;
        self.tracks = tenchu_assets::darkness::music::tracks(&disc)?;
        self.stages = stages::available(&disc);
        if !self.stages.contains(&self.choice.stage) {
            self.choice.stage = self
                .stages
                .first()
                .copied()
                .ok_or("No stages found on the resource disc")?;
        }
        self.reset_stage();
        Ok(())
    }

    pub fn reset_stage(&mut self) {
        self.choice.layout = 0;
        self.reset_start();
    }

    pub fn reset_start(&mut self) {
        self.choice.entry = 0;
        self.choice.route = usize::from(self.hero == 1 && layout::routes(self.choice.stage) > 1);
        self.notice.clear();
    }

    pub fn rows(&self) -> Vec<usize> {
        let stage = self.choice.stage;
        let mut rows = vec![20, 21, 22, 7, 4];
        if layout::entry_count(stage) > 1 {
            rows.push(5);
        }
        rows.extend([13, 2]);
        if layout::routes(stage) > 1 {
            rows.push(18);
        }
        if layout::layout_count(stage) > 1 {
            rows.push(19);
        }
        rows.extend([3, 9, 6, 1, 8]);
        rows
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        tenchu2: bool,
        difficulty: &mut Difficulty,
        selected: &impl Fn(usize, &str) -> String,
    ) -> Option<Event> {
        let mut event = None;
        ui.label("Stage sandbox · Neighboring areas load together.");
        ui.small(
            "Story events and objectives are unavailable. Choose models in F1 → Player model.",
        );
        let previous = self.choice.stage;
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(4, "Stage"));
            egui::ComboBox::from_id_salt("rfd-stage")
                .selected_text(super::stages::label(self.choice.stage))
                .show_ui(ui, |ui| {
                    for &id in &self.stages {
                        ui.selectable_value(&mut self.choice.stage, id, super::stages::label(id));
                    }
                });
        });
        if self.choice.stage != previous {
            self.reset_stage();
        }
        let stage = self.choice.stage;
        let count = layout::entry_count(stage);
        if count > 1 {
            let label = |i| {
                if i == 0 {
                    "Stage start".to_owned()
                } else {
                    format!("Arrival {i}")
                }
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(selected(5, "Starting point"));
                egui::ComboBox::from_id_salt("rfd-entry")
                    .selected_text(label(self.choice.entry))
                    .show_ui(ui, |ui| {
                        for i in 0..count {
                            ui.selectable_value(&mut self.choice.entry, i, label(i));
                        }
                    });
            });
            ui.small("Choose an arrival to start beyond a scripted transition.");
        }
        let previous_hero = self.hero;
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(13, "Gameplay rules"));
            ui.selectable_value(&mut self.native, false, "Tenchu 1");
            ui.add_enabled_ui(tenchu2, |ui| {
                ui.selectable_value(&mut self.native, true, "Tenchu 2");
            });
        });
        if !tenchu2 {
            self.native = false;
            ui.weak("Connect a Japanese Tenchu 2 disc to use its engine.");
        }
        let names = ["Rikimaru", "Ayame", "Tatsumaru"];
        self.hero = self.hero.min(if self.native { 2 } else { 1 });
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(2, "Character"));
            egui::ComboBox::from_id_salt("rfd-hero")
                .selected_text(names[self.hero])
                .show_ui(ui, |ui| {
                    for (index, name) in
                        names
                            .iter()
                            .enumerate()
                            .take(if self.native { 3 } else { 2 })
                    {
                        ui.selectable_value(&mut self.hero, index, *name);
                    }
                });
        });
        if previous_hero != self.hero {
            self.reset_start();
        }
        if layout::routes(stage) > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.label(selected(18, "Stage route"));
                for (i, name) in ["Rikimaru", "Ayame", "Tesshu"]
                    .iter()
                    .enumerate()
                    .take(layout::routes(stage))
                {
                    if ui
                        .selectable_value(&mut self.choice.route, i, *name)
                        .changed()
                    {
                        self.choice.entry = 0;
                    }
                }
            });
            ui.small("The route sets starting positions independently of your character.");
        }
        if let Some(setups) = layout::bonus_setups(stage) {
            ui.horizontal_wrapped(|ui| {
                ui.label(selected(19, "Stage setup"));
                for (i, id) in setups.into_iter().enumerate() {
                    ui.selectable_value(&mut self.choice.layout, i, format!("ST{id}"));
                }
            });
            ui.small("These stages share a map. Each has its own starting positions.");
        } else if layout::story(stage) {
            ui.horizontal_wrapped(|ui| {
                ui.label(selected(19, "Guard layout"));
                for i in 0..3 {
                    ui.selectable_value(&mut self.choice.layout, i, (i + 1).to_string());
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(3, "Difficulty"));
            for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
                ui.selectable_value(difficulty, d, format!("{d:?}"));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(9, "Guard limit"));
            ui.add(
                egui::Slider::new(&mut self.guards, 0..=32).custom_formatter(|n, _| {
                    match n as usize {
                        0 => "Off".to_owned(),
                        32 => "All".to_owned(),
                        count => count.to_string(),
                    }
                }),
            );
        });
        ui.small("Guards use starting positions from the disc. Some stages have none.");
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(6, "Music"));
            egui::ComboBox::from_id_salt("rfd-music")
                .selected_text(
                    self.music
                        .and_then(|i| {
                            self.tracks
                                .get(i)
                                .map(|t| tenchu_assets::darkness::music::label(i, t))
                        })
                        .unwrap_or_else(|| "Music off".into()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.music, None, "Music off");
                    for (i, track) in self.tracks.iter().enumerate() {
                        ui.selectable_value(
                            &mut self.music,
                            Some(i),
                            tenchu_assets::darkness::music::label(i, track),
                        );
                    }
                });
        });
        ui.separator();
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
        if ui
            .add_enabled(
                !self.stages.is_empty(),
                egui::Button::new(selected(1, "Play stage")),
            )
            .clicked()
        {
            event = Some(Event::Play);
        }
        if self.stages.is_empty() && ui.button("Retry disc connection").clicked() {
            event = Some(Event::Refresh);
        }
        event
    }
}
