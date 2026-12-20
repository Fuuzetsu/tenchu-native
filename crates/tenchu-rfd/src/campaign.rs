//! Campaign mission order and skill rewards. The save is indexed by
//! mission number, but rewards and resources are indexed by stage.
pub(crate) mod process;
use crate::{
    Game,
    host::{Memory, op},
    save::Progress,
};
use tenchu_assets::{ReadAt, Result};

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

impl<S: ReadAt> Game<S> {
    /// Enter the title's direct stage load without changing unlock flags.
    /// Callers can run this on a separate copy of their campaign.
    pub fn start_mission(&mut self, mission: Mission) -> Result<()> {
        let Mission {
            hero,
            stage,
            layout,
            difficulty,
        } = mission;
        let special = hero == Hero::Rikimaru && matches!(stage, 17 | 26 | 28);
        if !hero.supports(stage) {
            return Err("This stage is not available for that character.".into());
        }
        if layout > 2 || (special && layout != 0) || difficulty > 2 {
            return Err("Invalid mission layout or difficulty.".into());
        }
        self.launch_mission([hero as u8, stage, layout, difficulty])
    }
}

const BLOCK: u16 = 1;
const FEIGN_DEATH: u16 = 2;
const WALL_KICK: u16 = 4;
const OPENING_COMBO: u16 = 8;
const HOOK_COMBO: u16 = 0x10;
const NINJA_VISION: u16 = 0x20;
const UPPER_STRAIGHT: u16 = 0x40;
const MIND_CONTROL: u16 = 0x80;
const CEILING: u16 = 0x100;
const WRATH: u16 = 0x200;
const MIMIC: u16 = 0x400;
const ENRAGE: u16 = 0x800;
const CAMOUFLAGE: u16 = 0x2000;
const UKEMI: u16 = 0x4000;

pub(crate) fn reward(hero: Hero, stage: u8) -> u16 {
    let skills = match hero {
        Hero::Rikimaru => [
            HOOK_COMBO,
            WALL_KICK,
            BLOCK,
            OPENING_COMBO,
            NINJA_VISION,
            FEIGN_DEATH,
            MIND_CONTROL,
            CEILING,
            WRATH,
            WRATH,
        ],
        Hero::Ayame => [
            CEILING,
            OPENING_COMBO,
            NINJA_VISION,
            BLOCK,
            MIND_CONTROL,
            HOOK_COMBO,
            WALL_KICK,
            FEIGN_DEATH,
            WRATH,
            WRATH,
        ],
        Hero::Tesshu => [
            ENRAGE,
            0,
            BLOCK,
            UPPER_STRAIGHT,
            MIMIC,
            FEIGN_DEATH,
            CEILING,
            0,
            0,
            0,
        ],
    };
    match stage {
        0..=9 => skills[stage as usize],
        16 if hero == Hero::Rikimaru => OPENING_COMBO,
        29 => CAMOUFLAGE,
        30 => UKEMI,
        _ => 0,
    }
}

fn rewards(hero: Hero) -> impl Iterator<Item = (usize, u16)> {
    (0..10)
        .chain(29..=30)
        .map(move |stage| (hero.mission_slot(stage).unwrap_or(0), reward(hero, stage)))
}

impl Progress {
    fn saved_skills(&self, hero: Hero) -> u16 {
        rewards(hero)
            .filter_map(|(index, skill)| {
                (self.missions[hero as usize][index].skill != 0).then_some(skill)
            })
            .fold(0, |result, skill| result | skill)
    }

    fn save_skills(&mut self, hero: Hero, skills: u16) {
        // Both fortress records are written even though Wrath has one bit.
        for (index, skill) in rewards(hero) {
            self.missions[hero as usize][index].skill = i8::from(skills & skill != 0);
        }
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    op: u32,
    [hero, n, address, bits]: [u32; 4],
) -> Result<u32> {
    let Some(&hero) = Hero::ALL.get(hero as usize) else {
        return Ok(0);
    };
    let stage = n as u8;
    let use_save = hero != Hero::Tesshu && !matches!(stage, 16 | 17 | 28);
    match op {
        op::MissionSlot => Ok(hero.mission_slot(stage).unwrap_or(0) as u32),
        op::MissionStage => Ok(hero.stages().nth(n as usize).map_or(u32::MAX, u32::from)),
        op::StageSkill => Ok(reward(hero, stage).into()),
        op::UnlockSkills => Ok(rewards(hero).fold(0, |bits, (_, s)| bits | u32::from(s))),
        op::LoadSkills if use_save => Ok(ram.read::<Progress>(address)?.saved_skills(hero).into()),
        op::SaveSkills if use_save => {
            let mut progress: Progress = ram.read(address)?;
            progress.save_skills(hero, bits as u16);
            ram.write(address, bytemuck::bytes_of(&progress))?;
            Ok(0)
        }
        _ => Ok(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_stage_different_rewards_and_shared_fortress_bit() {
        let mut progress = Progress::default();
        progress.save_skills(Hero::Rikimaru, OPENING_COMBO | WRATH | UKEMI);
        progress.save_skills(Hero::Ayame, BLOCK | CAMOUFLAGE);
        assert_eq!(progress.missions[0][0].skill, 1);
        assert_eq!(progress.missions[1][1].skill, 1);
        assert_eq!(progress.missions[0][3].skill, 1);
        assert_eq!(progress.missions[1][4].skill, 1);
        assert_eq!(progress.missions[0][10].skill, 1);
        assert_eq!(progress.missions[0][11].skill, 1);
        progress.missions[0][10].skill = 0;
        assert_eq!(
            progress.saved_skills(Hero::Rikimaru),
            OPENING_COMBO | WRATH | UKEMI
        );
        assert_eq!(progress.saved_skills(Hero::Ayame), BLOCK | CAMOUFLAGE);
    }
}
