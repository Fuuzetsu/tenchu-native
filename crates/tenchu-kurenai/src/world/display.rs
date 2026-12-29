use crate::scenery::{Flicker, FogState};
use tenchu_assets::kurenai::scenery::{Environment, Light};

pub struct Display {
    pub environment: Environment,
    pub fog: FogState,
    pub lights: Vec<Light>,
    pub(super) flicker: Flicker,
}

impl Display {
    pub(super) fn new(environment: Environment) -> Self {
        Self {
            fog: FogState::new(&environment),
            environment,
            lights: Vec::new(),
            flicker: Flicker::default(),
        }
    }
}
