use super::{GOLD, Row};
use crate::{
    storage::{self, UserFile},
    window::multiplayer::waves as share,
};
use egui::{Button, DragValue, Ui};
use std::{io::Read, path::Path};
use tenchu_assets::{Result, darkness::waves::*};

#[derive(Default)]
pub(super) struct Editor {
    pub open: bool,
    pub mission: Mission,
    current: usize,
    code: String,
    message: Option<Result<String>>,
}

fn scale(ui: &mut Ui, label: &str, scale: &mut Scale) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(label);
        ui.label("HP");
        ui.add(
            DragValue::new(&mut scale.hp)
                .range(1..=MAX_PERCENT)
                .suffix("%"),
        );
        ui.label("Damage");
        ui.add(
            DragValue::new(&mut scale.damage)
                .range(0..=MAX_PERCENT)
                .suffix("%"),
        );
    });
}

fn value(ui: &mut Ui, label: &str, value: &mut Option<u16>, initial: u16, min: u16) {
    let mut fixed = value.is_some();
    if ui.checkbox(&mut fixed, label).changed() {
        *value = fixed.then_some(initial);
    }
    if let Some(value) = value {
        ui.add(DragValue::new(value).range(min..=MAX_VALUE));
    } else {
        ui.weak("Native");
    }
}

fn members(ui: &mut Ui, wave: &mut Wave, room: bool) {
    let count = wave.enemies.len();
    let add = room && count < MAX_WAVE_SIZE;
    let mut remove = None;
    let mut copy = None;
    for (i, enemy) in wave.enemies.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.group(|ui| {
                ui.set_min_width((ui.available_width() - 4.).max(0.));
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(GOLD, format!("#{}", i + 1));
                    egui::ComboBox::from_id_salt("kind")
                        .selected_text(enemy.profile().map_or("Unknown", |p| p.name))
                        .width(155.)
                        .show_ui(ui, |ui| {
                            for p in PROFILES {
                                ui.selectable_value(&mut enemy.kind, p.kind, p.name);
                            }
                        });
                    value(ui, "HP", &mut enemy.hp, 100, 1);
                    value(ui, "Damage", &mut enemy.damage, 10, 0);
                    if ui.add_enabled(add, Button::new("Duplicate")).clicked() {
                        copy = Some(i);
                    }
                    if ui.add_enabled(count > 1, Button::new("Remove")).clicked() {
                        remove = Some(i);
                    }
                });
                scale(ui, "Enemy multipliers", &mut enemy.scale);
            })
        });
    }
    if let Some(i) = remove {
        wave.enemies.remove(i);
    } else if let Some(i) = copy {
        wave.enemies.insert(i + 1, wave.enemies[i].clone());
    } else if ui.add_enabled(add, Button::new("+ Add enemy")).clicked() {
        wave.enemies.push(Enemy::new(46));
    }
}

fn save(mission: &Mission, path: &Path) -> Result<String> {
    mission.validate()?;
    let json = serde_json::to_vec_pretty(mission).map_err(|e| e.to_string())?;
    storage::atomic_write(path, &json)?;
    Ok(format!("Saved {}", path.display()))
}

fn read(path: &Path) -> Result<Mission> {
    let mut bytes = Vec::new();
    const LIMIT: usize = 128 * 1024;
    std::fs::File::open(path)
        .and_then(|file| file.take(LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("Cannot read {} · {e}", path.display()))?;
    if bytes.len() > LIMIT {
        return Err("Mission exceeds 128 KiB".into());
    }
    let mission: Mission = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    mission.validate()?;
    Ok(mission)
}

impl Editor {
    fn import(&mut self, result: Result<Mission>) {
        self.message = Some(result.map(|mission| {
            let label = format!("Loaded {}", mission.name);
            self.mission = mission;
            self.current = 0;
            self.code.clear();
            label
        }));
    }

    fn sharing(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Save draft")
                .on_hover_text("Replace the saved local draft")
                .clicked()
            {
                self.message = Some(
                    UserFile::DarknessWaves
                        .path()
                        .and_then(|p| save(&self.mission, &p)),
                );
            }
            if ui.button("Load draft").clicked() {
                self.import(UserFile::DarknessWaves.path().and_then(|p| read(&p)));
            }
            #[cfg(not(target_os = "android"))]
            {
                if ui.button("Export JSON…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("RFD wave mission", &["json"])
                        .set_file_name("waves.json")
                        .save_file()
                {
                    self.message = Some(save(&self.mission, &path));
                }
                if ui.button("Import JSON…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("RFD wave mission", &["json"])
                        .pick_file()
                {
                    self.import(read(&path));
                }
            }
            if ui.button("Copy mission code").clicked() {
                self.message = Some(share::code(&self.mission).map(|code| {
                    self.code.clone_from(&code);
                    ui.ctx().copy_text(code);
                    "Copied. Share this code with another player.".into()
                }));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.code)
                    .char_limit(8200)
                    .desired_width((ui.available_width() - 128.).max(120.))
                    .hint_text("Paste an RFD1- mission code"),
            );
            if ui
                .add_enabled(!self.code.is_empty(), Button::new("Import code"))
                .clicked()
            {
                self.import(share::parse(&self.code));
            }
        });
        if let Some(message) = &self.message {
            match message {
                Ok(text) => ui.weak(text),
                Err(text) => ui.colored_label(egui::Color32::LIGHT_RED, text),
            };
        }
    }

    fn lineup(&mut self, ui: &mut Ui) {
        let total = self.mission.total();
        let waves = &mut self.mission.waves;
        let count = waves.len();
        let room = total < MAX_ENEMIES && count < MAX_WAVES;
        let mut current = self.current;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(current > 0, Button::new("◀")).clicked() {
                current -= 1;
            }
            egui::ComboBox::from_id_salt("wave")
                .selected_text(format!("Wave {} / {count}", current + 1))
                .show_ui(ui, |ui| {
                    for (n, w) in waves.iter().enumerate() {
                        ui.selectable_value(
                            &mut current,
                            n,
                            format!("Wave {} · Enemies {}", n + 1, w.enemies.len()),
                        );
                    }
                });
            if ui
                .add_enabled(current + 1 < count, Button::new("▶"))
                .clicked()
            {
                current += 1;
            }
            if ui.add_enabled(room, Button::new("+ Wave")).clicked() {
                current += 1;
                waves.insert(
                    current,
                    Wave {
                        scale: Scale::default(),
                        enemies: vec![Enemy::new(46)],
                    },
                );
            } else if ui
                .add_enabled(
                    room && total + waves[current].enemies.len() <= MAX_ENEMIES,
                    Button::new("Duplicate wave"),
                )
                .clicked()
            {
                waves.insert(current + 1, waves[current].clone());
                current += 1;
            } else if ui
                .add_enabled(count > 1, Button::new("Remove wave"))
                .clicked()
            {
                waves.remove(current);
                current = current.min(waves.len() - 1);
            } else if ui
                .add_enabled(current > 0, Button::new("Earlier"))
                .clicked()
            {
                waves.swap(current, current - 1);
                current -= 1;
            } else if ui
                .add_enabled(current + 1 < count, Button::new("Later"))
                .clicked()
            {
                waves.swap(current, current + 1);
                current += 1;
            }
        });
        self.current = current;
        let room = self.mission.total() < MAX_ENEMIES;
        let wave = &mut self.mission.waves[current];
        ui.push_id(current, |ui| {
            scale(ui, "Wave multipliers", &mut wave.scale);
            members(ui, wave, room);
        });
    }

    pub(super) fn show(&mut self, ui: &mut Ui, solo: super::Mission) -> Option<Row> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button("◀ Practice").clicked() {
                self.open = false;
            }
            ui.heading("Custom waves");
            ui.weak(format!(
                "{} / {MAX_WAVES} waves · {} / {MAX_ENEMIES} enemies",
                self.mission.waves.len(),
                self.mission.total()
            ));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Mission");
            ui.add(
                egui::TextEdit::singleline(&mut self.mission.name)
                    .char_limit(NAME_LENGTH)
                    .desired_width(260.),
            );
            if ui.button("New mission").clicked() {
                self.import(Ok(Mission {
                    name: "Custom waves".into(),
                    waves: vec![Wave {
                        scale: Scale::default(),
                        enemies: vec![Enemy::new(46)],
                    }],
                    ..Default::default()
                }));
            }
            if ui.button("Five-round template").clicked() {
                self.import(Ok(Mission::default()));
            }
        });
        let valid = self.mission.validate();
        ui.add_enabled_ui(valid.is_ok(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(format!("Play solo · {}", solo.hero.name()))
                    .clicked()
                {
                    action = Some(Row::WaveSolo);
                }
                if ui.button("Local co-op").clicked() {
                    action = Some(Row::WavePair);
                }
                if ui.button("Set up online").clicked() {
                    action = Some(Row::WaveRoom);
                }
            })
        });
        if let Err(error) = valid {
            ui.colored_label(egui::Color32::LIGHT_RED, error);
        }
        ui.weak("Solo uses the practice hero and difficulty. Co-op uses two controllers. Online guests receive the mission automatically.");
        self.sharing(ui);
        ui.separator();
        scale(ui, "Mission multipliers", &mut self.mission.scale);
        ui.weak(format!("Up to {MAX_WAVE_SIZE} enemies per wave. Tick HP or Damage for a fixed starting value or damage per hit. Percentages multiply together."));
        ui.separator();
        self.lineup(ui);
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_waves_files_and_codes_preserve_rules_and_reject_bad_imports() -> Result<()> {
        let path = std::env::temp_dir().join(format!("rfd-waves-{}.json", std::process::id()));
        let mut editor = Editor::default();
        let mut mission = Mission {
            name: "忍 · Test".into(),
            ..Default::default()
        };
        mission.scale.damage = 0;
        mission.waves[2].scale.hp = 175;
        let mut enemy = Enemy::new(46);
        enemy.hp = Some(159);
        enemy.damage = Some(0);
        enemy.scale.damage = 300;
        mission.waves[3].enemies.push(enemy);
        save(&mission, &path)?;
        let loaded = read(&path);
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        assert_eq!(loaded?, mission);

        let code = share::code(&mission)?;
        editor.import(share::parse(&code));
        assert_eq!(editor.mission, mission);
        for bad in ["RFD2-AAAA", &code[..code.len() - 2], &format!("{code}AA")] {
            editor.import(share::parse(bad));
            assert!(matches!(editor.message, Some(Err(_))));
            assert_eq!(editor.mission, mission);
        }
        let data = r#"{"version":1,"name":"Duel","waves":[{"enemies":[{"kind":33}]}]}"#;
        let duel: Mission = serde_json::from_str(data).unwrap();
        duel.validate()?;
        assert_eq!(duel.waves[0].enemies, [Enemy::new(33)]);
        assert!(serde_json::from_str::<Mission>(&data.replace("kind", "slots")).is_err());
        Ok(())
    }

    #[test]
    fn custom_waves_online_setup_preserves_the_offline_draft() -> Result<()> {
        let mut config = crate::netplay::protocol::Configuration::default();
        let mut editor = Editor::default();
        editor.mission.waves.truncate(1);
        share::select(&mut config, &editor.mission);
        assert_eq!(config.rfd_coop_stage()?, Some(STAGE));
        assert_eq!(config.rfd_waves.as_ref(), Some(&editor.mission));
        editor.mission.waves[0].enemies.pop();
        assert_eq!(config.rfd_waves.unwrap().total(), 2);
        Ok(())
    }
}
