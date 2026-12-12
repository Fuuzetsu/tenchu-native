use std::path::PathBuf;
use tenchu_assets::{Result, wrath::stages};

pub struct Menu {
    pub path: Option<PathBuf>,
    pub stages: Vec<u8>,
    pub stage: u8,
    pub areas: Vec<u32>,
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
            areas: Vec::new(),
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
        if self.path == path && !self.stages.is_empty() && !self.areas.is_empty() {
            return Ok(());
        }
        self.path = path;
        self.stages.clear();
        self.areas.clear();
        self.tracks.clear();
        let Some(path) = &self.path else {
            return Ok(());
        };
        let disc = crate::source::open_disc(path)?;
        tenchu_assets::wrath::executable(&disc)?;
        self.tracks = tenchu_assets::wrath::music::tracks(&disc)?;
        self.stages = stages::available(&disc);
        if !self.stages.contains(&self.stage) {
            self.stage = self
                .stages
                .first()
                .copied()
                .ok_or("No Wrath of Heaven stages found")?;
        }
        self.area_list()
    }

    pub fn area_list(&mut self) -> Result<()> {
        self.areas.clear();
        self.area = 0;
        let disc = crate::source::open_disc(
            self.path
                .as_ref()
                .ok_or("Connect your Wrath of Heaven ISO first")?,
        )?;
        self.areas = stages::catalogue(&disc, self.stage)?
            .iter()
            .map(|r| r.variant)
            .collect();
        self.notice.clear();
        Ok(())
    }

    pub fn show(&mut self, ui: &mut egui::Ui, tenchu2: bool) -> Option<Event> {
        let mut event = None;
        ui.separator();
        ui.strong("Wrath of Heaven stages");
        if self.path.is_none() {
            ui.weak("Connect your USA PS2 ISO above to unlock its stages and character models.");
            return None;
        }
        ui.label("Explore the imported scenery with T1 or T2 controls and enemies. Areas include alternate versions; WoH missions and scripted events are not included.");
        ui.small("Uses the disc's ground and building collision. Bonus scenery without a matching collision set uses its visible triangles.");
        let previous = self.stage;
        egui::ComboBox::from_id_salt("woh-stage")
            .selected_text(format!("Stage {:02}", self.stage + 1))
            .show_ui(ui, |ui| {
                for &id in &self.stages {
                    ui.selectable_value(
                        &mut self.stage,
                        id,
                        format!("Stage {:02} · STG{id:02}", id + 1),
                    );
                }
            });
        if self.stage != previous {
            self.areas.clear();
            event = Some(Event::AreaList);
        }
        egui::ComboBox::from_id_salt("woh-area")
            .selected_text(format!("Area {}", self.area + 1))
            .show_ui(ui, |ui| {
                for (index, variant) in self.areas.iter().enumerate() {
                    ui.selectable_value(
                        &mut self.area,
                        index,
                        format!("Area {} · variant {variant}", index + 1),
                    );
                }
            });
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.native, false, "Tenchu 1 engine");
            ui.add_enabled_ui(tenchu2, |ui| {
                ui.selectable_value(&mut self.native, true, "Tenchu 2 engine");
            });
        });
        if !tenchu2 {
            self.native = false;
            ui.weak("Connect a Japanese Tenchu 2 disc to use its engine.");
        }
        let names = ["Rikimaru", "Ayame", "Tatsumaru"];
        self.hero = self.hero.min(if self.native { 2 } else { 1 });
        egui::ComboBox::from_id_salt("woh-hero")
            .selected_text(names[self.hero])
            .show_ui(ui, |ui| {
                for (index, name) in names
                    .iter()
                    .enumerate()
                    .take(if self.native { 3 } else { 2 })
                {
                    ui.selectable_value(&mut self.hero, index, *name);
                }
            });
        ui.weak("Choose any imported appearance in the Player model gallery during play.");
        ui.add(egui::Slider::new(&mut self.guards, 0..=24).text("Sandbox guards"));
        egui::ComboBox::from_id_salt("woh-music")
            .selected_text(
                self.music
                    .and_then(|i| {
                        self.tracks
                            .get(i)
                            .map(|t| tenchu_assets::wrath::music::label(i, t))
                    })
                    .unwrap_or_else(|| "Music off".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.music, None, "Music off");
                for (i, track) in self.tracks.iter().enumerate() {
                    ui.selectable_value(
                        &mut self.music,
                        Some(i),
                        tenchu_assets::wrath::music::label(i, track),
                    );
                }
            });
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
        if ui
            .add_enabled(!self.areas.is_empty(), egui::Button::new("Play this area"))
            .clicked()
        {
            event = Some(Event::Play);
        }
        if self.areas.is_empty() && ui.button("Retry disc connection").clicked() {
            event = Some(Event::Refresh);
        }
        event
    }
}
