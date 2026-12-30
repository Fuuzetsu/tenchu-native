//! Native simulation of Tenchu Kurenai (SLPS-25384).
pub use tenchu_assets::kurenai::{Assets, Stage};

pub mod animal;
pub mod audio;
pub mod camera;
pub mod character;
pub mod checkpoint;
pub mod collision;
pub mod combat;
pub mod coop;
pub mod cutscene;
pub mod enemy;
pub mod game;
pub mod ground;
pub mod hud;
pub mod input;
pub mod items;
pub mod math;
pub mod menu;
pub mod messages;
mod minimap;
pub mod mission;
pub mod motion;
pub mod movie;
pub mod objects;
pub mod particles;
pub mod pause;
pub mod player;
pub mod practice;
pub mod projection;
pub mod random;
pub mod results;
pub mod save;
pub mod scenery;
pub mod score;
pub mod skin;
pub mod streaming;
pub mod tutorial;
pub mod wind;
pub mod world;
pub mod wounds;

#[cfg(test)]
mod fixtures;
