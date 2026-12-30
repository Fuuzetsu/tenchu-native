pub mod appearance;
pub mod blood;
pub mod catalog;
pub mod contact;
pub mod death;
#[cfg(not(target_arch = "wasm32"))]
mod export;
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
pub(crate) use export::write_texture;
pub mod footprints;
pub(crate) mod heroes;
pub mod interpolation;
pub mod lights;
pub mod model_patch;
pub mod models;
pub mod motion;
pub mod obj;
pub mod pack;
pub use tenchu_assets::pixels;
pub(crate) mod posing;
pub(crate) mod refine;
pub mod relief;
pub mod sky;
pub(crate) mod smooth;
pub mod stealth_camera;
pub mod surfaces;
pub mod texture_recipe;
pub mod vegetation;
pub mod water;
pub mod weapons;
pub mod weather;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use export::export_artwork;
#[cfg(not(target_arch = "wasm32"))]
pub use export::interface::export as export_interface;
#[cfg(not(target_arch = "wasm32"))]
pub use export::{export, export_rfd};

pub(crate) mod darkness;
