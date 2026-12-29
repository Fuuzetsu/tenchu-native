//! Kurenai's live progress and options. File access and the clock belong to the host.
use crate::input::{Controls, Mapping};

mod card;
mod item_select;
pub(crate) use item_select::Frame as ItemFrame;
pub use item_select::{ItemChoice, ItemSelect, Strip};
mod loadout;
mod progress;
pub use loadout::{CarryError, Loadout};
pub use progress::{Extras, first_episode, mission_number};

pub const CARD_SIZE: usize = 0x1174;
pub const CARD_FILE: &str = "BISLPS-25384Kurenai";

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Save {
    pub game: Progress,
    pub settings: Settings,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub button_mapping: [u8; 8],
    pub vibration: bool,
    pub toggle_lock: bool,
    pub auto_save: bool,
    pub effects_volume: u8,
    pub music_volume: u8,
    pub surround: bool,
    pub stealth_kills: bool,
    pub restricted_content: bool,
    pub subtitles: bool,
    pub show_initial_options: bool,
    pub show_initial_mission_select: bool,
    unused: [u8; 8],
    reserved: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            button_mapping: [0, 1, 2, 3, 4, 5, 6, 7],
            vibration: true,
            toggle_lock: false,
            auto_save: true,
            effects_volume: 100,
            music_volume: 100,
            surround: false,
            stealth_kills: true,
            restricted_content: true,
            subtitles: true,
            show_initial_options: true,
            show_initial_mission_select: true,
            unused: [0xff; 8],
            reserved: 0,
        }
    }
}

impl Settings {
    pub fn controls(&self) -> Controls {
        Controls {
            mapping: Mapping::new(self.button_mapping).unwrap_or_default(),
            toggle_lock: self.toggle_lock,
        }
    }

    pub fn remap(&mut self, button: usize, action: u8) -> bool {
        let Some(other) = self.button_mapping.iter().position(|&n| n == action) else {
            return false;
        };
        if button >= self.button_mapping.len() {
            return false;
        }
        self.button_mapping.swap(button, other);
        true
    }

    pub fn restore_defaults(&mut self) {
        *self = Self {
            show_initial_options: self.show_initial_options,
            show_initial_mission_select: self.show_initial_mission_select,
            unused: self.unused,
            reserved: self.reserved,
            ..Self::default()
        };
    }

    pub fn restriction(&self) -> u16 {
        if self.restricted_content { 2 } else { 4 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CharacterProgress {
    pub points: i32,
    pub selected_costume: i32,
    pub unlocks: u32,
    /// Item code minus 10000. Zero is an acquired item with no stock left.
    #[serde(with = "serde_big_array::BigArray")]
    pub stock: [i8; 100],
    pub costumes: [i8; 4],
}

impl Default for CharacterProgress {
    fn default() -> Self {
        let mut stock = [-1; 100];
        for (item, count) in [(0, 1), (1, 2), (3, 5), (4, 5), (8, 6), (42, 1)] {
            stock[item] = count;
        }
        Self {
            points: 0,
            selected_costume: 0,
            unlocks: 0,
            stock,
            costumes: [1, -1, -1, -1],
        }
    }
}

pub type Grid<T> = [[[T; 3]; 3]; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MissionProgress {
    /// -1 locked, 0 available, 1 cleared.
    pub available: i16,
    /// Each record is indexed by player, enemy layout, then difficulty.
    pub rank: Grid<i8>,
    pub score: Grid<i32>,
    pub time: Grid<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BossProgress {
    pub status: i32,
    /// Player, difficulty, then the three fastest times in nominal ticks.
    pub times: Grid<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SurvivalProgress {
    pub status: i32,
    pub scores: [[i32; 3]; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Progress {
    pub characters: [CharacterProgress; 2],
    pub missions: [MissionProgress; 18],
    pub bosses: [BossProgress; 11],
    pub survival: [SurvivalProgress; 7],
    pub tutorial: [i8; 8],
    #[serde(with = "serde_big_array::BigArray")]
    pub gallery: [i8; 64],
    #[serde(with = "serde_big_array::BigArray")]
    pub cutscenes: [i8; 64],
    pub movies: [i8; 32],
    pub mission_completion: i32,
    pub overall_completion: i32,
    /// CD clock bytes in BCD (status, second, minute, hour, reserved, day, month, year).
    pub time: [u8; 8],
    reserved: [u8; 32],
}

impl Default for Progress {
    fn default() -> Self {
        let mut missions = [MissionProgress {
            available: -1,
            rank: [[[-1; 3]; 3]; 2],
            score: [[[-1024; 3]; 3]; 2],
            time: [[[359994; 3]; 3]; 2],
        }; 18];
        missions[0].available = 0;
        let mut gallery = [-1; 64];
        gallery[..2].fill(0);
        let mut movies = [-1; 32];
        movies[0] = 0;
        Self {
            characters: Default::default(),
            missions,
            bosses: [BossProgress {
                status: -1,
                times: [[[359994; 3]; 3]; 2],
            }; 11],
            survival: [SurvivalProgress {
                status: -1,
                scores: [[10, 5, 1]; 2],
            }; 7],
            tutorial: [0; 8],
            gallery,
            cutscenes: [-1; 64],
            movies,
            mission_completion: 0,
            overall_completion: 0,
            time: [0, 255, 255, 255, 0, 255, 255, 255],
            reserved: [255; 32],
        }
    }
}
