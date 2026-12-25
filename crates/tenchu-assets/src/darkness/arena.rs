//! Versus roster and portable configuration for optional RFD network rooms.
use super::characters;
use crate::Result;

pub const MAX_PLAYERS: usize = 9;

#[derive(Clone, Copy, Debug)]
pub struct Fighter {
    pub id: u8,
    pub name: &'static str,
    pub body: &'static str,
}

impl Fighter {
    const fn new(id: u8, name: &'static str, body: &'static str) -> Self {
        Self { id, name, body }
    }
}

/// The Xbox character grid and its unlock bits cover these entries only.
pub const GRID_FIGHTERS: usize = 20;

// Versus selection order, actor type IDs and the corresponding M.CON meshes.
// The player model setting stores this index plus one. Append new entries only.
pub const FIGHTERS: &[Fighter] = &[
    Fighter::new(0, "Rikimaru", "pl00"),
    Fighter::new(1, "Ayame", "pl01"),
    Fighter::new(2, "Tesshu", "pl02"),
    Fighter::new(92, "Tajima", "bs18"),
    Fighter::new(93, "Nasu", "bs08"),
    Fighter::new(94, "Hamada", "bs10"),
    Fighter::new(98, "Jonin (red)", "em04"),
    Fighter::new(99, "Jonin (blue)", characters::BLUE_JONIN),
    Fighter::new(100, "Chibot", "em08"),
    Fighter::new(101, "Kunoichi", "em28"),
    Fighter::new(91, "Kagura", "bs06"),
    Fighter::new(102, "Kenpo Bouzu", "em23"),
    Fighter::new(90, "Jinnai", "bs05"),
    Fighter::new(87, "Onikage", "bs02"),
    Fighter::new(86, "Tatsumaru", "bs01"),
    Fighter::new(96, "Mr. D CEO", "bs19"),
    Fighter::new(103, "Semimaru", "npc07"),
    Fighter::new(95, "Ninja dog", "em14"),
    Fighter::new(104, "Mifuyu", "bs21"),
    Fighter::new(105, "Yuge", "bs22"),
    // Two player profiles with motion lists but no character select tiles.
    Fighter::new(88, "Armoured swordsman", "bs03"),
    Fighter::new(89, "Chimera", "bs04"),
    // Campaign profiles retain their own actions, even on a shared body.
    Fighter::new(23, "Tenrai", "bs00"),
    Fighter::new(24, "Tatsumaru (campaign)", "bs01"),
    Fighter::new(25, "Onikage (alternate)", "bs20"),
    Fighter::new(26, "Onikage (campaign 26)", "bs02"),
    Fighter::new(27, "Onikage (campaign 27)", "bs02"),
    Fighter::new(28, "Armoured swordsman (campaign)", "bs03"),
    Fighter::new(29, "Chimera (campaign)", "bs04"),
    Fighter::new(30, "Jinnai (campaign)", "bs05"),
    Fighter::new(31, "Kagura (campaign)", "bs06"),
    Fighter::new(35, "Echigoya", "bs09"),
    Fighter::new(37, "Brothers", "bs11"),
    Fighter::new(46, "Samurai", "em00"),
    Fighter::new(52, "Guard", "em02"),
    Fighter::new(54, "Kunoichi (campaign)", "em03"),
    Fighter::new(62, "Animated armour", "em08"),
    Fighter::new(80, "Kenpo Bouzu (campaign)", "em23"),
    Fighter::new(42, "Tenrai (alternate)", "bs16"),
    Fighter::new(43, "Tenrai (transformed)", "bs17"),
];

pub fn fighter(id: u32) -> Option<&'static Fighter> {
    FIGHTERS.iter().find(|f| u32::from(f.id) == id)
}

/// Match costume rows without treating unrelated NPCs as multiplayer fighters.
pub fn moveset(id: &str) -> Option<usize> {
    let body = match id {
        "em16" => "em28",
        _ => id,
    };
    characters::fighter(id).or_else(|| FIGHTERS.iter().position(|f| f.body == body))
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Arena {
    /// Native versus stage, used when no story mission is selected.
    pub stage: u8,
    #[serde(default)]
    pub mission: Option<super::campaign::Mission>,
    /// Versus profile IDs from the source roster, one for each network slot.
    pub fighters: Vec<u8>,
}

impl Default for Arena {
    fn default() -> Self {
        Self {
            stage: 13,
            mission: None,
            fighters: vec![0, 1, 2, 86, 87, 90, 91, 92, 93],
        }
    }
}

impl Arena {
    pub fn validate(&self) -> Result<()> {
        if let Some(mission) = self.mission {
            mission.validate()?;
            if !matches!(mission.stage, 0..=9 | 29 | 30) {
                return Err("Choose a regular RFD story mission for cooperative play.".into());
            }
            if self.fighters.first().copied() != Some(mission.hero as u8) {
                return Err("The first player must use the story mission's hero.".into());
            }
        } else if self.stage != 13 {
            return Err("The expanded RFD arena currently uses the village versus stage.".into());
        }
        if !(2..=MAX_PLAYERS).contains(&self.fighters.len()) {
            return Err("An RFD arena needs two to nine players.".into());
        }
        if self.fighters.iter().any(|&id| fighter(id.into()).is_none()) {
            return Err("Invalid RFD versus fighter.".into());
        }
        Ok(())
    }
}
