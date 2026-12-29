use super::{Player, Resources};
mod search;
pub use search::{SecondTarget, StealthTarget};

pub struct Stealth {
    pub enabled: bool,
    pub timer: u16,
    pub opacity: f32,
}

impl Default for Stealth {
    fn default() -> Self {
        Self {
            enabled: true,
            timer: 0,
            opacity: 0.,
        }
    }
}
