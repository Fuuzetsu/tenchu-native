//! Versus roster and portable configuration for optional RFD network rooms.
use crate::Result;

pub const MAX_PLAYERS: usize = 9;
pub const FIGHTERS: &[(u8, &str)] = &[
    (0, "Rikimaru"),
    (1, "Ayame"),
    (2, "Tesshu"),
    (92, "Tajima"),
    (93, "Nasu"),
    (94, "Hamada"),
    (98, "Jonin (red)"),
    (99, "Jonin (blue)"),
    (100, "Chibot"),
    (101, "Kunoichi"),
    (91, "Kagura"),
    (102, "Kenpo Bouzu"),
    (90, "Jinnai"),
    (87, "Onikage"),
    (86, "Tatsumaru"),
    (96, "Mr. D CEO"),
    (103, "Semimaru"),
    (95, "Ninja dog"),
    (104, "Mifuyu"),
    (105, "Yuge"),
];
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
        if self
            .fighters
            .iter()
            .any(|id| !FIGHTERS.iter().any(|(valid, _)| valid == id))
        {
            return Err("Invalid RFD versus fighter.".into());
        }
        Ok(())
    }
}
