#[cfg(not(target_arch = "wasm32"))]
pub mod discs;
pub mod hud;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MenuArt {
    pub us_title: bool,
    pub rnk_hints: bool,
    pub rnk_items: bool,
    pub rnk_options: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HudArt {
    #[default]
    Gaisen,
    StealthAssassins,
    Rittai,
}

impl HudArt {
    pub const ALL: [Self; 3] = [Self::Gaisen, Self::StealthAssassins, Self::Rittai];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gaisen => "Shinobi Gaisen",
            Self::StealthAssassins => "Stealth Assassins Ki symbols",
            Self::Rittai => "Rittai Ninja Katsugeki bars + Ki symbols",
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
