//! Portable, data-only rules for custom RFD co-op rounds. Shared missions
//! identify actor types, never model slots, scripts or executable addresses.
use crate::Result;
use serde::{Deserialize, Serialize};

pub const STAGE: u8 = 21;
pub const MAX_WAVES: usize = 60;
pub const MAX_WAVE_SIZE: usize = 6;
// The stage roster has 128 entries and counts retired actors too.
pub const MAX_ENEMIES: usize = 120;
pub const MAX_VALUE: u16 = 9999;
pub const MAX_PERCENT: u16 = 500;
pub const NAME_LENGTH: usize = 48;

pub struct Profile {
    pub kind: u8,
    pub name: &'static str,
    pub response: u8,
    pub slots: &'static [u16],
}

const fn profile(kind: u8, name: &'static str, response: u8, slots: &'static [u16]) -> Profile {
    Profile {
        kind,
        name,
        response,
        slots,
    }
}

// Stage 21's ten placements, followed by compatible campaign profiles.
// Additional banks supply weapons and shared motions as in the Xbox resource lists.
pub const PROFILES: &[Profile] = &[
    profile(33, "Nasu", 18, &[23]),
    profile(44, "Tajima", 16, &[30]),
    profile(30, "Jinnai", 13, &[20]),
    profile(41, "Jinnai (alternate)", 14, &[20]),
    profile(29, "Chimera", 12, &[19]),
    profile(83, "Rikimaru double", 55, &[3]),
    profile(25, "Onikage (alternate)", 8, &[16, 17]),
    profile(27, "Onikage", 10, &[17]),
    profile(42, "Tenrai", 5, &[14]),
    profile(43, "Tenrai (transformed)", 6, &[13]),
    profile(24, "Tatsumaru", 7, &[15]),
    profile(28, "Armoured swordsman", 11, &[18]),
    profile(46, "Samurai", 23, &[32]),
    profile(47, "Samurai (bow)", 24, &[32, 33]),
    profile(48, "Samurai (spear)", 25, &[32, 34]),
    profile(49, "Ronin", 26, &[35, 32]),
    profile(52, "Guard", 29, &[36]),
    profile(54, "Kunoichi", 31, &[37]),
    profile(55, "Ninja", 32, &[39, 36]),
    profile(62, "Animated armour", 38, &[43]),
    profile(64, "Monk warrior", 40, &[45]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    pub hp: u16,
    pub damage: u16,
}

impl Default for Scale {
    fn default() -> Self {
        Self {
            hp: 100,
            damage: 100,
        }
    }
}

impl Scale {
    fn validate(self) -> Result<()> {
        if !(1..=MAX_PERCENT).contains(&self.hp) || self.damage > MAX_PERCENT {
            return Err(format!(
                "HP must scale by 1–{MAX_PERCENT}% and damage by 0–{MAX_PERCENT}%"
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    pub kind: u8,
    pub hp: Option<u16>,
    pub damage: Option<u16>,
    #[serde(default)]
    pub scale: Scale,
}

impl Enemy {
    pub fn new(kind: u8) -> Self {
        Self {
            kind,
            hp: None,
            damage: None,
            scale: Scale::default(),
        }
    }

    pub fn profile(&self) -> Result<&'static Profile> {
        PROFILES
            .iter()
            .find(|p| p.kind == self.kind)
            .ok_or_else(|| format!("Unsupported wave enemy {}", self.kind))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    #[serde(default)]
    pub scale: Scale,
    pub enemies: Vec<Enemy>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    pub version: u8,
    pub name: String,
    #[serde(default)]
    pub scale: Scale,
    pub waves: Vec<Wave>,
}

impl Default for Mission {
    fn default() -> Self {
        Self {
            version: 1,
            name: "Five rounds".into(),
            scale: Scale::default(),
            waves: [[33, 44], [30, 41], [29, 83], [25, 27], [42, 43]]
                .map(|pair| Wave {
                    scale: Scale::default(),
                    enemies: pair.map(Enemy::new).into(),
                })
                .into(),
        }
    }
}

impl Mission {
    pub fn total(&self) -> usize {
        self.waves.iter().map(|wave| wave.enemies.len()).sum()
    }

    pub fn validate(&self) -> Result<()> {
        if self.version != 1 {
            return Err("Unsupported wave mission version".into());
        }
        if self.name.trim().is_empty()
            || self.name.chars().count() > NAME_LENGTH
            || self.name.chars().any(char::is_control)
        {
            return Err(format!(
                "Use a mission name with 1–{NAME_LENGTH} printable characters"
            ));
        }
        self.scale.validate()?;
        if !(1..=MAX_WAVES).contains(&self.waves.len()) || self.total() > MAX_ENEMIES {
            return Err(format!(
                "Use 1–{MAX_WAVES} waves with at most {MAX_ENEMIES} enemies in total"
            ));
        }
        for wave in &self.waves {
            wave.scale.validate()?;
            if !(1..=MAX_WAVE_SIZE).contains(&wave.enemies.len()) {
                return Err(format!("Each wave needs 1–{MAX_WAVE_SIZE} enemies"));
            }
            for enemy in &wave.enemies {
                enemy.profile()?;
                enemy.scale.validate()?;
                if enemy.hp.is_some_and(|hp| !(1..=MAX_VALUE).contains(&hp))
                    || enemy.damage.is_some_and(|damage| damage > MAX_VALUE)
                {
                    return Err(format!(
                        "Set HP to 1–{MAX_VALUE} and damage to 0–{MAX_VALUE}, or use native values"
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wave_missions_require_supported_nonempty_groups_and_bounded_stats() {
        let mut m = Mission::default();
        m.validate().unwrap();
        m.waves[0].enemies[0].hp = Some(0);
        assert!(m.validate().is_err());
        m.waves[0].enemies[0].hp = None;
        m.waves[0].scale.damage = MAX_PERCENT + 1;
        assert!(m.validate().is_err());
        m.waves[0].scale.damage = 0;
        m.validate().unwrap();
        m.waves[0].enemies.clear();
        assert!(m.validate().is_err());
        m.waves[0].enemies = vec![Enemy::new(46); MAX_WAVE_SIZE + 1];
        assert!(m.validate().is_err());
        m.waves[0].enemies.pop();
        m.waves = vec![m.waves[0].clone(); MAX_ENEMIES / MAX_WAVE_SIZE];
        m.validate().unwrap();
        m.waves.push(m.waves[0].clone());
        assert!(m.validate().is_err());
        m.waves.clear();
        assert!(m.validate().is_err());
    }
}
