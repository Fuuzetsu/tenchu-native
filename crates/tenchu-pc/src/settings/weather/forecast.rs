use super::{Weather, WeatherMode};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Climate {
    pub stage: usize,
    pub snow: bool,
}

impl Climate {
    pub fn gaisen(game: &tenchu_core::game::Game) -> Self {
        Self {
            stage: game.mission.stage.id,
            snow: game
                .misc
                .objects
                .iter()
                .any(|object| matches!(object.kind, tenchu_assets::misc::Kind::Snowfall)),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn native(level: &tenchu_assets::tenchu2::level::Level, sequence: u16) -> Self {
        Self {
            stage: level.id,
            snow: level
                .gaisen
                .as_ref()
                .map_or(matches!(sequence, 56 | 58) && level.id == 15, |stage| {
                    stage.order == 5
                }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Forecast {
    pub seed: u32,
    pub kind: u8,
    pub interval: u16,
    pub chance: u16,
    pub severe: u16,
    pub minimum: u16,
    pub maximum: u16,
    pub fade: u16,
}

impl Default for Forecast {
    fn default() -> Self {
        Self {
            seed: 1,
            kind: 0,
            interval: 60,
            chance: 15,
            severe: 5,
            minimum: 180,
            maximum: 300,
            fade: 15,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Conditions {
    pub mode: WeatherMode,
    pub strength: f32,
}

impl Forecast {
    pub fn validate(&mut self) {
        self.kind = self.kind.min(2);
        self.interval = self.interval.clamp(5, 600);
        self.chance = self.chance.min(100);
        self.severe = self.severe.min(100);
        self.minimum = self.minimum.clamp(10, 1800);
        self.maximum = self.maximum.clamp(self.minimum, 1800);
        self.fade = self.fade.clamp(1, self.minimum / 2);
    }

    pub fn controls(&self, ui: &mut egui::Ui) -> Option<Self> {
        let mut value = *self;
        ui.separator();
        ui.label("Random weather starts clear. Times follow unpaused game seconds.");
        ui.horizontal_wrapped(|ui| {
            for (index, name) in ["Match stage", "Rain", "Snow"].into_iter().enumerate() {
                ui.selectable_value(&mut value.kind, index as u8, name);
            }
        });
        ui.add(
            egui::Slider::new(&mut value.interval, 5..=600)
                .suffix(" s")
                .text("Check every"),
        );
        ui.add(
            egui::Slider::new(&mut value.chance, 0..=100)
                .suffix("%")
                .text("Chance per check"),
        );
        ui.add(
            egui::Slider::new(&mut value.severe, 0..=100)
                .suffix("%")
                .text("Of wet spells, storms or blizzards"),
        );
        ui.add(
            egui::Slider::new(&mut value.minimum, 10..=1800)
                .suffix(" s")
                .text("Shortest spell"),
        );
        ui.add(
            egui::Slider::new(&mut value.maximum, value.minimum..=1800)
                .suffix(" s")
                .text("Longest spell"),
        );
        ui.add(
            egui::Slider::new(&mut value.fade, 1..=value.minimum / 2)
                .suffix(" s")
                .text("Fade in and out"),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Weather seed");
            ui.add(egui::DragValue::new(&mut value.seed));
            if ui.button("Reroll").clicked() {
                value.seed = value.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            }
            if ui.button("Reset forecast").clicked() {
                value = Self::default();
            }
        });
        value.validate();
        (value != *self).then_some(value)
    }

    // Rebuild from clear intervals, independent of render cadence, camera, particle
    // budget and gameplay RNG. A seek and a replay see the same weather.
    fn at(self, tick: u64, climate: Climate) -> Conditions {
        self.series(tick, climate).next().unwrap()
    }

    // A direct seek to a wet surface needs a span of forecast values.
    // Walk the rolls once rather than starting over for each 30 Hz step.
    pub(crate) fn series(self, tick: u64, climate: Climate) -> impl Iterator<Item = Conditions> {
        let mut state = self.seed ^ (climate.stage as u32).wrapping_mul(0x9e3779b9);
        let mut roll = move |range: u32| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            ((u64::from(state) * u64::from(range)) >> 32) as u32
        };
        let interval = u64::from(self.interval.max(1)) * 30;
        let snow = self.kind == 2 || (self.kind == 0 && climate.snow);
        let mut remaining = tick;
        let mut spell = None;
        std::iter::from_fn(move || {
            let mut conditions = Conditions {
                mode: WeatherMode::Clear,
                strength: 0.,
            };
            while remaining >= interval && self.chance != 0 {
                if spell.is_none() {
                    if roll(100) >= u32::from(self.chance) {
                        remaining -= interval;
                        continue;
                    }
                    let severe = roll(100) < u32::from(self.severe);
                    let variation = roll(u32::from(self.maximum.saturating_sub(self.minimum)) + 1);
                    let duration = (u64::from(self.minimum) + u64::from(variation)) * 30;
                    let mode = match (snow, severe) {
                        (false, false) => WeatherMode::Rain,
                        (true, false) => WeatherMode::Snow,
                        (false, true) => WeatherMode::Rainstorm,
                        (true, true) => WeatherMode::Blizzard,
                    };
                    spell = Some((mode, duration));
                }
                let (mode, duration) = spell.unwrap();
                let age = remaining - interval;
                if age >= duration {
                    remaining = age - duration;
                    spell = None;
                    continue;
                }
                let t =
                    (age.min(duration - age) as f32 / (30. * f32::from(self.fade.max(1)))).min(1.);
                conditions = Conditions {
                    mode,
                    strength: t * t * (3. - 2. * t),
                };
                break;
            }
            remaining = remaining.saturating_add(1);
            Some(conditions)
        })
    }
}

impl Weather {
    pub fn conditions(&self, tick: u64, climate: Climate) -> Conditions {
        if self.mode == WeatherMode::Random {
            self.forecast.at(tick, climate)
        } else {
            Conditions {
                mode: self.mode,
                strength: 1.,
            }
        }
    }

    pub fn resolved(&self, conditions: Conditions) -> Cow<'_, Self> {
        if self.mode != WeatherMode::Random {
            return Cow::Borrowed(self);
        }
        let scale = |v: u16| (f32::from(v) * conditions.strength).round() as u16;
        Cow::Owned(Self {
            mode: conditions.mode,
            amount: scale(self.amount),
            lightning: scale(self.lightning),
            thunder: scale(self.thunder),
            wind_volume: scale(self.wind_volume),
            ..self.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_only_while_clear_and_fades_both_edges() {
        let mut forecast = Forecast {
            chance: 100,
            severe: 0,
            minimum: 180,
            maximum: 180,
            fade: 10,
            ..Default::default()
        };
        let mut climate = Climate::default();
        assert_eq!(forecast.at(1799, climate).mode, WeatherMode::Clear);
        let half = forecast.at(65 * 30, climate);
        assert_eq!(
            half,
            Conditions {
                mode: WeatherMode::Rain,
                strength: 0.5
            }
        );
        assert_eq!(forecast.at(235 * 30, climate), half);
        assert_eq!(forecast.at(240 * 30, climate).mode, WeatherMode::Clear);
        assert_eq!(forecast.at(299 * 30, climate).mode, WeatherMode::Clear);
        climate.snow = true;
        assert_eq!(forecast.at(320 * 30, climate).mode, WeatherMode::Snow);
        forecast.severe = 100;
        assert_eq!(forecast.at(320 * 30, climate).mode, WeatherMode::Blizzard);
        forecast.kind = 1;
        assert_eq!(forecast.at(320 * 30, climate).mode, WeatherMode::Rainstorm);
        forecast.chance = 0;
        assert_eq!(forecast.at(320 * 30, climate).mode, WeatherMode::Clear);
    }
}
