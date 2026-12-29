use crate::{
    hud::Hud,
    scenery::{Flicker, FogState, SkyState},
};
use tenchu_assets::kurenai::scenery::{Environment, Light};

pub struct Display {
    pub hud: Hud,
    pub sky: SkyState,
    pub environment: Environment,
    pub fog: FogState,
    pub lights: Vec<Light>,
    pub(super) flicker: Flicker,
}

impl Display {
    pub(super) fn new(environment: Environment, hud: Hud) -> Self {
        Self {
            hud,
            sky: SkyState::default(),
            fog: FogState::new(&environment),
            environment,
            lights: Vec::new(),
            flicker: Flicker::default(),
        }
    }
}
