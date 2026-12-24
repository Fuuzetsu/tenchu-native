//! Campaign mission order and skill rewards. The save is indexed by
//! mission number, but rewards and resources are indexed by stage.
pub(crate) mod process;
use crate::{
    Game,
    host::{Memory, op},
    save::Progress,
};
use tenchu_assets::{ReadAt, Result};

pub use tenchu_assets::darkness::campaign::{Hero, Mission, stage_name};

pub(crate) fn multiplayer(stage: u32) -> bool {
    matches!(stage, 10..=15 | 20..=25)
}

/// Stage order used by the disc's co-op and versus selection screens.
pub const MULTIPLAYER_STAGES: [[u8; 6]; 2] = [[23, 24, 25, 22, 20, 21], [13, 14, 15, 12, 10, 11]];

/// Return the mode and row of a multiplayer map, both zero-based.
pub fn multiplayer_stage(stage: u8) -> Option<(usize, usize)> {
    MULTIPLAYER_STAGES
        .iter()
        .enumerate()
        .find_map(|(mode, stages)| {
            stages
                .iter()
                .position(|&s| s == stage)
                .map(|row| (mode, row))
        })
}

impl<S: ReadAt> Game<S> {
    /// The offline front end owns the preference. Never write it to a campaign save.
    pub fn set_multiplayer_unlocked(&mut self, enabled: bool) {
        self.host.tools.unlock_multiplayer = enabled;
    }

    pub fn take_solo_request(&mut self) -> bool {
        std::mem::take(&mut self.host.tools.solo_requested)
    }

    /// Enter a multiplayer map with a single player and a single camera.
    pub fn start_solo_multiplayer(&mut self, mission: Mission) -> Result<()> {
        if multiplayer_stage(mission.stage).is_none()
            || mission.layout != 0
            || mission.difficulty > 2
        {
            return Err("Invalid solo multiplayer stage, layout or difficulty.".into());
        }
        self.launch_mission([mission.hero as u8, mission.stage, 0, mission.difficulty])
    }

    /// Enter the title's direct stage load without changing unlock flags.
    /// Callers can run this on a separate copy of their campaign.
    pub fn start_mission(&mut self, mission: Mission) -> Result<()> {
        let Mission {
            hero,
            stage,
            layout,
            difficulty,
        } = mission;
        mission.validate()?;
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
