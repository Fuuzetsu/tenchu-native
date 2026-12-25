use crate::ids::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StealthChoice {
    #[default]
    Approach,
    Front,
    Back,
    Right,
    Left,
    Falling,
    Crouching,
    Drawing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Animations {
    #[default]
    Tenchu1,
    Tenchu2Rikimaru,
    Tenchu2Tatsumaru,
}

impl Animations {
    pub const ALL: [Self; 3] = [Self::Tenchu1, Self::Tenchu2Rikimaru, Self::Tenchu2Tatsumaru];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tenchu1 => "T1 · Rikimaru / Ayame",
            Self::Tenchu2Rikimaru => "T2 · Rikimaru / Ayame",
            Self::Tenchu2Tatsumaru => "T2 · Tatsumaru / Ayame",
        }
    }

    pub fn hero(self, family: i16) -> Option<i16> {
        match self {
            Self::Tenchu1 => None,
            Self::Tenchu2Tatsumaru if family == 0 => Some(2),
            _ => Some(family),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub chance: u16,
    pub variants: bool,
    pub polearm_demon: bool,
    pub decapitation: u16,
    pub animations: Animations,
    pub range_percent: u16,
}

impl Settings {
    pub fn family(self, kind: i16) -> Option<i16> {
        if kind == 0x61 && !self.polearm_demon {
            None
        } else {
            family(kind)
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            chance: 0,
            variants: false,
            polearm_demon: false,
            decapitation: 0,
            animations: Animations::default(),
            range_percent: 300,
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Executions {
    pub settings: Settings,
    pub attacker: Option<usize>,
    #[serde(default)]
    pub death_voice: bool,
}

impl Executions {
    pub(crate) fn started(&self) -> bool {
        self.attacker.is_some() || self.death_voice
    }

    pub(crate) fn playing(&self, roster: &crate::roster::Roster, victim_root: usize) -> bool {
        self.attacker.is_some()
            || self.death_voice
                && roster.actors.iter().flatten().any(|actor| {
                    actor.health > 0
                        && actor.status == crate::actor::State::Attack
                        && actor.target == Some(victim_root)
                        && (matches!(
                            actor.motion.action,
                            MOT_ATTACK_STEALTH_BACK..=MOT_ATTACK_STEALTH_SIDE_AYAME
                        ) || (MOT_ATTACK_ENEMY_T2..=MOT_ATTACK_ENEMY_T2_LAST)
                            .contains(&actor.motion.action))
                })
    }
}

pub fn family(kind: i16) -> Option<i16> {
    match kind {
        0x21 | 0x60 | 0x61 => Some(0),
        0x22 | 0x62 => Some(1),
        _ => None,
    }
}

pub fn install(
    mission: &mut tenchu_assets::stage::MissionAssets,
    source: &tenchu_assets::stage::MissionAssets,
    hero: i16,
) -> crate::Result<()> {
    use crate::ids::MOT_ATTACK_STEALTH_BACK;
    let character = source
        .characters
        .iter()
        .find(|c| c.kind == hero)
        .ok_or("Missing execution protagonist")?;
    let mut motions = Vec::new();
    for variant in 0..3 {
        let action = MOT_ATTACK_STEALTH_BACK + hero * 3 + variant;
        let registration = character
            .motions
            .iter()
            .find(|m| m.action == action && m.clip >= 0)
            .ok_or("Missing source execution registration")?;
        let clip = source
            .clips
            .iter()
            .find(|c| c.id == registration.clip)
            .ok_or("Missing source execution animation")?;
        if !mission.clips.iter().any(|c| c.id == clip.id) {
            std::sync::Arc::make_mut(&mut mission.clips).push(clip.clone());
        }
        motions.push(registration.clone());
    }
    for character in &mut mission.characters {
        if family(character.kind) == Some(hero) {
            for motion in &motions {
                character.motions.retain(|m| m.action != motion.action);
                character.motions.push(motion.clone());
            }
        }
    }
    Ok(())
}

pub fn install_imported(
    mission: &mut tenchu_assets::stage::MissionAssets,
    source: &crate::game::moveset::stealth::Imported,
    hero: i16,
) -> crate::Result<()> {
    if !(0..3).contains(&hero) {
        return Err("Invalid enemy execution source".into());
    }
    let family = if hero == 1 { 1 } else { 0 };
    let motions = source
        .motions
        .iter()
        .map(|motion| {
            let mut motion = motion.clone();
            motion.action = if (MOT_ATTACK_IMPORTED_FRONT..=MOT_ATTACK_IMPORTED_LAST)
                .contains(&motion.action)
            {
                MOT_ATTACK_ENEMY_T2
                    + crate::game::moveset::stealth::enemy_offset(
                        hero,
                        motion.action - MOT_ATTACK_IMPORTED_FRONT,
                    )
            } else {
                MOT_DEAD_ENEMY_T2
                    + crate::game::moveset::stealth::enemy_offset(
                        hero,
                        motion.action - MOT_DEAD_IMPORTED_FRONT,
                    )
            };
            motion
        })
        .collect::<Vec<_>>();
    for character in &mut mission.characters {
        if self::family(character.kind) == Some(family) {
            character
                .motions
                .retain(|old| !motions.iter().any(|new| old.action == new.action));
            character.motions.extend(motions.iter().cloned());
        }
    }
    for clip in &source.clips {
        if !mission.clips.iter().any(|c| c.id == clip.id) {
            std::sync::Arc::make_mut(&mut mission.clips).push(clip.clone());
        }
    }
    crate::game::moveset::stealth::install_events(mission, source, Some(hero));
    Ok(())
}
