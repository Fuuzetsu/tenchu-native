use super::{Climate, Settings, Sky, Weather, WeatherMode};
use crate::{
    lighting::Source,
    visuals::{sky::Clock, weather::Storm},
};
use serde::{Deserialize, Serialize};
use tenchu_core::{ai::Exposure, math::Position};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub enabled: bool,
    daylight: u16,
    precipitation: u16,
    storm: u16,
    lamps: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            enabled: false,
            daylight: 10,
            precipitation: 10,
            storm: 20,
            lamps: true,
        }
    }
}

impl Rules {
    pub fn validate(&mut self) {
        self.daylight = self.daylight.min(100);
        self.precipitation = self.precipitation.min(100);
        self.storm = self.storm.min(100);
    }

    pub fn controls(self, ui: &mut egui::Ui) -> Option<Self> {
        let mut value = self;
        ui.checkbox(&mut value.enabled, "Light and weather affect enemy sight");
        if value.enabled {
            ui.weak("Clear night uses normal sight distance. Daylight and weather add together. Lightning briefly restores daylight visibility.");
            ui.add(
                egui::Slider::new(&mut value.daylight, 0..=100)
                    .suffix("%")
                    .text("Daylight bonus"),
            );
            ui.add(
                egui::Slider::new(&mut value.precipitation, 0..=100)
                    .suffix("%")
                    .text("Rain / snow penalty"),
            );
            ui.add(
                egui::Slider::new(&mut value.storm, 0..=100)
                    .suffix("%")
                    .text("Storm / blizzard penalty"),
            );
            ui.checkbox(
                &mut value.lamps,
                "Daylight bonus near a light (guard or player)",
            );
            if ui.button("Reset sight modifiers").clicked() {
                value = Self {
                    enabled: true,
                    ..Default::default()
                };
            }
        }
        (self != value).then_some(value)
    }

    pub(crate) fn exposure(
        self,
        daylight: f32,
        conditions: super::Conditions,
        flash: bool,
    ) -> Exposure {
        let loss = match conditions.mode {
            WeatherMode::Rain | WeatherMode::Snow => self.precipitation,
            WeatherMode::Rainstorm | WeatherMode::Snowstorm | WeatherMode::Blizzard => self.storm,
            _ => 0,
        };
        Exposure {
            daylight: if flash {
                self.daylight
            } else {
                (f32::from(self.daylight) * daylight).round() as u16
            },
            penalty: if flash {
                0
            } else {
                (f32::from(loss) * conditions.strength).round() as u16
            },
            lit: if self.lamps { self.daylight } else { 0 },
            ..Default::default()
        }
    }
}

// Advance before the AI update, including ticks with no presentation. Use
// the configured sky and weather even during the Original graphics comparison.
#[derive(Default)]
pub(crate) struct Tracker {
    sky: Clock,
    storm: Storm,
    previous: Option<(usize, u64)>,
    emitters: Option<crate::visuals::lights::Emitters>,
    #[cfg(not(target_arch = "wasm32"))]
    native_lights: Option<Vec<Source>>,
}

impl Tracker {
    fn sample(
        &mut self,
        tick: u64,
        climate: Climate,
        rules: Rules,
        sky: &Sky,
        weather: &Weather,
    ) -> Exposure {
        if self
            .previous
            .is_some_and(|(stage, old)| stage != climate.stage || tick < old)
        {
            *self = Self::default();
        }
        self.sky.tick(tick, sky);
        let daylight = self.sky.sample(sky, 1.).map_or(0., |sun| sun.day);
        let conditions = weather.conditions(tick, climate);
        let active = weather.resolved(conditions);
        if self.previous != Some((climate.stage, tick)) {
            self.storm.tick(&active, glam::Vec3::ZERO);
            self.previous = Some((climate.stage, tick));
        }
        rules.exposure(daylight, conditions, self.storm.flash(&active, 1.) > 0.01)
    }

    pub fn gaisen(&mut self, game: &mut tenchu_core::game::Game, settings: &Settings) {
        let rules = settings.environment_sight;
        if !rules.enabled {
            game.intelligence.exposure = Default::default();
            return;
        }
        let g = &settings.graphics;
        let mut exposure = self.sample(game.tick, Climate::gaisen(game), rules, &g.sky, &g.weather);
        if exposure.lit > exposure.daylight {
            let radius = f32::from(g.lighting.radius) * 1000.;
            let emitters = self.emitters.get_or_insert_with(|| {
                crate::visuals::lights::Emitters::build(game, &Default::default(), false)
            });
            exposure.lights.extend(
                emitters
                    .sources(game)
                    .iter()
                    .map(|s| light(s, radius / 12000.)),
            );
            exposure
                .lights
                .extend(crate::lighting::fire_sources(game, radius).map(|s| light(&s, 1.)));
        }
        game.intelligence.exposure = exposure;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn native(&mut self, session: &mut crate::tenchu2::native::Session, options: &Options) {
        let level = &session.assets.level;
        let climate = Climate::native(level, session.world.sequence);
        let mut exposure = self.sample(
            session.presentation_tick(),
            climate,
            options.rules,
            &options.sky,
            &options.weather,
        );
        if exposure.lit > exposure.daylight {
            let lamps = self
                .native_lights
                .get_or_insert_with(|| session.default_lamps());
            exposure.lights.extend(
                lamps
                    .iter()
                    .map(|s| light(s, f32::from(options.radius) / 12.)),
            );
        }
        session.world.ai.exposure = exposure;
    }
}

fn light(source: &Source, scale: f32) -> (Position, i32) {
    (
        source.light.position.round().as_ivec3().to_array().into(),
        (source.light.radius * scale).round() as i32,
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Options {
    rules: Rules,
    sky: Sky,
    weather: Weather,
    radius: u16,
}
#[cfg(not(target_arch = "wasm32"))]
impl Options {
    pub fn from_settings(settings: &Settings) -> Option<Self> {
        settings.environment_sight.enabled.then(|| Self {
            rules: settings.environment_sight,
            sky: settings.graphics.sky.clone(),
            weather: settings.graphics.weather.clone(),
            radius: settings.graphics.lighting.radius,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daylight_and_weather_stack_once_and_lightning_overrides_the_storm() {
        let rules = Rules {
            enabled: true,
            ..Default::default()
        };
        let range = |day, mode, flash| {
            let exposure =
                rules.exposure(day, super::super::Conditions { mode, strength: 1. }, flash);
            exposure.adjust(150, Position::default(), Position::default())
        };
        assert_eq!(range(0., WeatherMode::Clear, false), 150);
        assert_eq!(range(1., WeatherMode::Clear, false), 165);
        assert_eq!(range(1., WeatherMode::Rain, false), 150);
        assert_eq!(range(0., WeatherMode::Snow, false), 135);
        assert_eq!(range(0., WeatherMode::Blizzard, false), 120);
        assert_eq!(range(0., WeatherMode::Rainstorm, true), 165);
    }
}
