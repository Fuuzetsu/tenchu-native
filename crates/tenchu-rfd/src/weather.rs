//! Local weather layers and the Bamboo Forest's snow on the ground.
mod bridge;
pub(crate) use bridge::Scene;
pub(crate) use bridge::Step;
mod cloud;
mod drafts;
mod kick;
mod season;
mod smoke;
mod snow;
mod tracks;

use crate::{
    collision::Stage,
    effects::{Material, Vertex, View},
    random::Random,
    terrain::{Terrain, normalize},
};
use glam::Vec3;
use std::collections::HashMap;
use tenchu_assets::{Result, darkness::snow::Snow};

pub(crate) struct World<'a> {
    pub terrain: &'a Terrain,
    pub collision: &'a mut Stage,
    pub ambient: &'a tenchu_assets::darkness::ambient::Ambient,
    pub tables: &'a Snow,
    pub regions: &'a tenchu_assets::darkness::areas::Regions,
    pub pool: &'a mut crate::pool::Pool,
    pub ripples: &'a mut Vec<[f32; 4]>,
    pub rng: &'a mut Random,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Weather {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, Layer>,
    previous: tracks::Pose,
    pub(crate) bubble_height: f32,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Layer {
    SmokeWind(smoke::Wind),
    SceneSmoke(Box<smoke::SceneSmoke>),
    Mist(
        Vec3,
        #[serde(with = "crate::checkpoint::boxed")] Box<[cloud::Vapor; 48]>,
    ),
    Haze(Vec3, Box<[cloud::Vapor; 32]>),
    Snow(Vec3, Box<snow::Snowfall>),
    Tracks(Box<tracks::Tracks>),
    Steam(#[serde(with = "crate::checkpoint::boxed")] Box<[cloud::Vapor; 200]>),
    Spray(kick::Spray),
    Dust(kick::Dust),
    Petals(Box<season::Leaves>),
    Maples(Box<season::Leaves>),
    Crystals(Box<[drafts::Wind; 3]>),
    Temple(Box<[drafts::Wind; 10]>),
    Motes(Box<[crate::effects::motes::Dust; 2]>),
}

pub(crate) fn scatter(center: Vec3, width: f32, rng: &mut Random) -> Vec3 {
    let mut p = center;
    p.x += (rng.unit() - 0.5) * width;
    p.z += (rng.unit() - 0.5) * width;
    p
}

pub(crate) fn snow_region(tables: &Snow, p: Vec3) -> u32 {
    snow::region(tables, p)
}
