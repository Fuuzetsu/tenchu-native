use std::path::PathBuf;
use tenchu_assets::{Result, darkness::stages};

pub struct Menu {
    pub path: Option<PathBuf>,
    pub stages: Vec<u8>,
    pub stage: u8,
    pub area_count: usize,
    pub area: usize,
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
            stage: 0,
            area_count: 0,
            area: 0,
            native: false,
            hero: 0,
            guards: 8,
            tracks: Vec::new(),
            music: None,
            notice: String::new(),
        }
    }
}

pub enum Event {
    Refresh,
    AreaList,
    Play,
}

impl Menu {
    pub fn refresh(&mut self) -> Result<()> {
        let path = super::path();
        if self.path == path && !self.stages.is_empty() && self.area_count > 0 {
            return Ok(());
        }
        self.path = path;
        self.music = None;
        self.stages.clear();
        self.area_count = 0;
        self.tracks.clear();
        let Some(path) = &self.path else {
            return Ok(());
        };
        let disc = crate::source::open_disc(path)?;
        tenchu_assets::darkness::executable(&disc)?;
        self.tracks = tenchu_assets::darkness::music::tracks(&disc)?;
        self.stages = stages::available(&disc);
        if !self.stages.contains(&self.stage) {
            self.stage = self
                .stages
                .first()
                .copied()
                .ok_or("No stages found on the resource disc")?;
        }
        self.area_list()
    }

    pub fn area_list(&mut self) -> Result<()> {
        self.area_count = 0;
        self.area = 0;
        let disc = crate::source::open_disc(
            self.path
                .as_ref()
                .ok_or("Connect Return from Darkness or Wrath of Heaven first")?,
        )?;
        self.area_count = stages::catalogue(&disc, self.stage)?.len();
        self.notice.clear();
        Ok(())
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        tenchu2: bool,
        selected: &impl Fn(usize, &str) -> String,
    ) -> Option<Event> {
        let mut event = None;
        ui.label("Stage sandbox · Explore with Tenchu 1 or 2 gameplay.");
        ui.small("Story events and mission objectives are unavailable. Choose imported models in F1 → Player model.");
        let previous = self.stage;
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(4, "Stage"));
            egui::ComboBox::from_id_salt("rfd-stage")
                .selected_text(super::stages::label(self.stage))
                .show_ui(ui, |ui| {
                    for &id in &self.stages {
                        ui.selectable_value(&mut self.stage, id, super::stages::label(id));
                    }
                });
        });
        if self.stage != previous {
            self.area_count = 0;
            event = Some(Event::AreaList);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(5, "Area"));
            egui::ComboBox::from_id_salt("rfd-area")
                .selected_text(if self.area_count == 0 {
                    String::from("Choose area")
                } else {
                    format!("Area {} of {}", self.area + 1, self.area_count)
                })
                .show_ui(ui, |ui| {
                    for index in 0..self.area_count {
                        ui.selectable_value(&mut self.area, index, format!("Area {}", index + 1));
                    }
                });
        });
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
        ui.horizontal_wrapped(|ui| {
            ui.label(selected(9, "Sandbox guards"));
            ui.add(egui::Slider::new(&mut self.guards, 0..=24));
        });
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
                self.area_count > 0,
                egui::Button::new(selected(1, "Play this area")),
            )
            .clicked()
        {
            event = Some(Event::Play);
        }
        if self.area_count == 0 && ui.button("Retry disc connection").clicked() {
            event = Some(Event::Refresh);
        }
        event
    }
}
