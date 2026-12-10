pub(crate) mod backdrop;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sky {
    pub enabled: bool,
    pub stars: u16,
    pub star_density: u16,
    pub backdrop: u16,
    pub backdrop_heading: u16,
    pub horizon: u16,
    pub image: Option<std::sync::Arc<crate::level_editor::custom::Asset>>,
    pub time: u16,
    pub speed: u16,
    pub sun: u16,
    pub moon: u16,
    pub day_ambient: u16,
    pub night_ambient: u16,
    pub heading: u16,
    pub relighting: u16,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            enabled: false,
            stars: 0,
            star_density: 35,
            backdrop: 0,
            backdrop_heading: 0,
            horizon: 40,
            image: None,
            time: 720,
            speed: 0,
            sun: 100,
            moon: 25,
            day_ambient: 65,
            night_ambient: 30,
            heading: 0,
            relighting: 90,
        }
    }
}

impl Sky {
    pub fn scenery(&self) -> bool {
        self.stars != 0 || (self.backdrop != 0 && (self.backdrop != 4 || self.image.is_some()))
    }

    pub fn validate(&mut self) {
        self.stars = self.stars.min(100);
        self.star_density = self.star_density.clamp(1, 100);
        self.backdrop = self.backdrop.min(4);
        self.backdrop_heading %= 360;
        self.horizon = self.horizon.clamp(10, 100);
        if self
            .image
            .as_ref()
            .is_some_and(|a| a.bytes() > backdrop::LIMIT || a.image().is_err())
        {
            self.image = None;
        }
        self.time %= 1440;
        self.speed = self.speed.min(120);
        self.sun = self.sun.min(200);
        self.moon = self.moon.min(200);
        self.day_ambient = self.day_ambient.min(100);
        self.night_ambient = self.night_ambient.min(100);
        self.heading %= 360;
        self.relighting = self.relighting.min(100);
    }
}
