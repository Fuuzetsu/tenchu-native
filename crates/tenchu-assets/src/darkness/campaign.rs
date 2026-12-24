//! Portable RFD mission selection and source campaign order.
use crate::Result;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Hero {
    #[default]
    Rikimaru,
    Ayame,
    Tesshu,
}

impl Hero {
    pub const ALL: [Self; 3] = [Self::Rikimaru, Self::Ayame, Self::Tesshu];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rikimaru => "Rikimaru",
            Self::Ayame => "Ayame",
            Self::Tesshu => "Tesshu",
        }
    }
    /// Only Tesshu has the bamboo gun's draw and discharge clips.
    /// This filters optional grants. Disc inventory uses the original rules.
    pub fn allows_extra(self, code: usize) -> bool {
        code != 26 || self == Self::Tesshu
    }

    pub const fn story(self) -> &'static [u8] {
        match self {
            Self::Rikimaru => &[3, 2, 4, 30, 0, 7, 5, 29, 1, 6, 8, 9],
            Self::Ayame => &[1, 3, 2, 5, 29, 30, 0, 7, 6, 4, 8, 9],
            Self::Tesshu => &[3, 2, 29, 30, 6, 4, 5, 0],
        }
    }
    pub fn stages(self) -> impl Iterator<Item = u8> {
        let extra: &[u8] = if self == Self::Rikimaru {
            &[17, 28]
        } else {
            &[]
        };
        self.story().iter().chain(extra).copied()
    }

    pub fn supports(self, stage: u8) -> bool {
        self.story().contains(&stage) || self == Self::Rikimaru && matches!(stage, 17 | 26 | 28)
    }

    pub fn mission_slot(self, stage: u8) -> Option<usize> {
        self.stages().position(|id| id == stage)
    }
}

/// Stage order used by the disc's co-op and versus selection screens.
pub const MULTIPLAYER_STAGES: [[u8; 6]; 2] = [[23, 24, 25, 22, 20, 21], [13, 14, 15, 12, 10, 11]];

pub fn multiplayer_goal(stage: u8) -> &'static str {
    match stage {
        23 => "Collect six items",
        24 => "Escort your ally",
        25 => "Clear without an alert",
        22 => "Score 240 points",
        20 => "Timed elimination",
        21 => "Survive five rounds",
        _ => "Defeat all guards",
    }
}

pub fn stage_name(stage: u8) -> &'static str {
    match stage {
        0 => "Ronin Village",
        1 => "Bamboo Forest",
        2 => "Gohda Castle",
        3 => "Echigoya",
        4 => "Limestone Caverns",
        5 => "Cemetery",
        6 => "Buddha Temple",
        7 => "Amagai Castle",
        8 => "Tenrai Fortress A",
        9 => "Tenrai Fortress B",
        17 => "Bonus mission",
        26 => "Rikimaru’s prologue",
        28 => "Training",
        29 => "Samurai Mansion",
        30 => "Deserted Temple",
        _ => "Unknown stage",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mission {
    pub hero: Hero,
    pub stage: u8,
    pub layout: u8,
    pub difficulty: u8,
}

impl Default for Mission {
    fn default() -> Self {
        Self {
            hero: Hero::Rikimaru,
            stage: 3,
            layout: 0,
            difficulty: 1,
        }
    }
}

impl Mission {
    pub fn validate(self) -> Result<()> {
        let special = self.hero == Hero::Rikimaru && matches!(self.stage, 17 | 26 | 28);
        if !self.hero.supports(self.stage) {
            return Err("This stage is not available for that character.".into());
        }
        if self.layout > 2 || (special && self.layout != 0) || self.difficulty > 2 {
            return Err("Invalid mission layout or difficulty.".into());
        }
        Ok(())
    }
}
