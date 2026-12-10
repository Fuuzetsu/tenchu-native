#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub chance: u16,
    pub variants: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Executions {
    pub settings: Settings,
    pub attacker: Option<usize>,
}

pub fn family(kind: i16) -> Option<i16> {
    match kind {
        0x21 | 0x61 => Some(0),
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
