//! Disc-backed source inventory for the extra-mission port.
//! Catalog coverage is separate from playable RFD mission support.

mod actors;
pub mod catalog;
mod prepared;
pub mod scenery;
pub mod source;
pub use actors::{Actor, Animal, Waypoint};
pub use prepared::{Prepared, Surface, Texture};

pub(crate) const STAGE: u8 = 31;
pub(crate) const VOID_DEPTH: f32 = 4096.;
pub(crate) const FALL_DEPTH: f32 = 1024.;

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Active {
    pub map: std::sync::Arc<Prepared>,
}

impl<S: tenchu_assets::ReadAt> crate::Game<S> {
    /// Launch a prepared map with native RFD controls and combat.
    pub fn start_extra_stage(
        &mut self,
        map: Prepared,
        hero: crate::campaign::Hero,
        difficulty: u8,
    ) -> tenchu_assets::Result<()> {
        map.validate()?;
        if difficulty > 2 {
            return Err("Invalid extra-stage difficulty".into());
        }
        self.launch_mission([hero as u8, STAGE, 0, difficulty])?;
        self.host.extra = Some(Active { map: map.into() });
        Ok(())
    }
}

#[cfg(test)]
mod tests;
