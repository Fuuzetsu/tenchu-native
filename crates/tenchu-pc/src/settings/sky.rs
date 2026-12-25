pub(crate) mod backdrop;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sky {
    pub enabled: bool,
    pub rfd_shelter: bool,
    pub stars: u16,
    pub twinkle: u16,
    pub meteor_interval: u16,
    pub custom_lights: bool,
    pub sun_rgb: [u8; 3],
    pub moon_rgb: [u8; 3],
    pub custom_fog: bool,
    pub fog_rgb: [[u8; 3]; 4],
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
            rfd_shelter: true,
            stars: 0,
            twinkle: 0,
            meteor_interval: 0,
            custom_lights: false,
            sun_rgb: [255, 250, 239],
            moon_rgb: [199, 219, 255],
            custom_fog: false,
            fog_rgb: [
                [8, 13, 28],
                [219, 152, 115],
                [104, 143, 177],
                [212, 109, 66],
            ],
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
    pub(crate) fn star_animation(&self, seconds: f32) -> [f32; 4] {
        [
            seconds,
            f32::from(self.twinkle) / 100.,
            f32::from(self.meteor_interval),
            0.,
        ]
    }

    pub fn scenery(&self) -> bool {
        self.stars != 0 || (self.backdrop != 0 && (self.backdrop != 4 || self.image.is_some()))
    }

    pub fn validate(&mut self) {
        self.twinkle = self.twinkle.min(100);
        self.meteor_interval = self.meteor_interval.min(600);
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
