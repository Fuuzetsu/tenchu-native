use serde::{Deserialize, Serialize};
pub(crate) mod palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Off,
    Original,
    OriginalHd,
    Modern,
}

impl Style {
    pub const ALL: [Self; 4] = [Self::Off, Self::Original, Self::OriginalHd, Self::Modern];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Original => "Original",
            Self::OriginalHd => "Original HD",
            Self::Modern => "Modern",
        }
    }

    pub fn cycle(self, delta: i32) -> Self {
        let index = Self::ALL.iter().position(|&s| s == self).unwrap() as i32;
        Self::ALL[(index + delta).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    pub fn uses_original(self) -> bool {
        matches!(self, Self::Original | Self::OriginalHd)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedBlood")]
pub struct Blood {
    pub palette: u16,
    pub color: [u8; 3],
    pub hit: Style,
    pub drips: Style,
    pub death: Style,
    pub ground: Style,
    pub gush_style: Style,
    pub severed_style: Style,
    pub player_death: bool,
    pub kurenai_player_pools: bool,
    pub retain_original: bool,
    pub fade_seconds: u16,
    pub water_seconds: u16,
    pub water_flow: u16,
    pub conform_retained: bool,
    pub model_stains: bool,
    pub weapons: bool,
    pub weapon_metal_only: bool,
    pub weapon_coverage: u16,
    pub weapon_flow: u16,
    pub runoff: bool,
    pub footprints: bool,
    pub smears: bool,
    pub amount: u16,
    pub death_size: u16,
    pub seconds: u16,
    pub spurts: u16,
    pub death_gush: u16,
    pub gush_seconds: u16,
    pub severed: u16,
    pub severed_seconds: u16,
    pub marks: u32,
    pub memory_mib: u32,
}

impl Default for Blood {
    fn default() -> Self {
        Self {
            palette: 0,
            color: [133, 6, 11],
            hit: Style::Original,
            drips: Style::Off,
            death: Style::Original,
            ground: Style::Original,
            gush_style: Style::Modern,
            severed_style: Style::Modern,
            player_death: false,
            kurenai_player_pools: true,
            retain_original: false,
            fade_seconds: 0,
            water_seconds: 0,
            water_flow: 100,
            conform_retained: true,
            model_stains: false,
            weapons: false,
            weapon_metal_only: false,
            weapon_coverage: 100,
            weapon_flow: 0,
            runoff: false,
            footprints: false,
            smears: false,
            amount: 100,
            death_size: 100,
            seconds: 3,
            spurts: 0,
            death_gush: 0,
            gush_seconds: 6,
            severed: 0,
            severed_seconds: 3,
            marks: 8192,
            memory_mib: 256,
        }
    }
}

impl Blood {
    pub fn mark_limit(self) -> usize {
        if self.marks == 0 {
            usize::MAX
        } else {
            self.marks as usize
        }
    }

    pub fn vertex_limit(self) -> usize {
        if self.memory_mib == 0 {
            return usize::MAX;
        }
        let vertices = u64::from(self.memory_mib) * 1024 * 1024
            / std::mem::size_of::<crate::render_mesh::Vertex>() as u64;
        usize::try_from(vertices).unwrap_or(usize::MAX)
    }

    pub fn timed_original(self) -> bool {
        self.fade_seconds != 0 && !self.retain_original
    }

    pub fn modern() -> Self {
        Self {
            marks: 0,
            retain_original: true,
            hit: Style::Modern,
            drips: Style::Modern,
            death: Style::Modern,
            ground: Style::Modern,
            player_death: true,
            model_stains: true,
            weapons: true,
            weapon_metal_only: true,
            runoff: true,
            footprints: true,
            smears: true,
            water_seconds: 4,
            severed: 100,
            ..Self::default()
        }
    }

    pub fn exaggerated() -> Self {
        Self {
            amount: 200,
            death_size: 200,
            seconds: 20,
            spurts: 200,
            death_gush: 200,
            gush_seconds: 15,
            severed: 200,
            severed_seconds: 15,
            weapon_coverage: 200,
            weapon_flow: 150,
            marks: 0,
            memory_mib: 1024,
            ..Self::modern()
        }
    }

    pub fn preset(self) -> Option<usize> {
        [Self::default(), Self::modern(), Self::exaggerated()]
            .iter()
            .position(|b| *b == self)
    }

    pub(crate) fn ground_changed(self, settings: &Self) -> bool {
        self.water() != settings.water()
            || self.conform_retained != settings.conform_retained
            || self.ground != settings.ground
            || self.fade_seconds != settings.fade_seconds
            || self.retain_original != settings.retain_original
    }

    pub fn retained_ground(self) -> bool {
        self.amount != 0
            && (self.ground == Style::Modern
                || self.ground.uses_original() && (self.retain_original || self.timed_original()))
    }

    pub fn water(self) -> bool {
        self.amount != 0 && self.water_seconds != 0 && self.ground != Style::Off
    }

    pub fn wounds(self) -> bool {
        self.amount != 0 && (self.model_stains || self.drips != Style::Off && self.seconds != 0)
    }

    pub fn custom_death(self, player: bool) -> bool {
        self.amount != 0
            && self.death != Style::Off
            && if player {
                self.player_death
            } else {
                self.death == Style::Modern || self.retain_original || self.timed_original()
            }
    }

    pub fn gush(self, player: bool) -> bool {
        self.amount != 0
            && self.gush_style != Style::Off
            && self.death_gush != 0
            && self.gush_seconds != 0
            && self.death != Style::Off
            && (!player || self.player_death)
    }

    pub fn severed_bleeding(self) -> bool {
        self.amount != 0
            && self.severed_style != Style::Off
            && self.severed != 0
            && self.severed_seconds != 0
    }

    pub fn active(self) -> bool {
        self.amount != 0
            && (self.water()
                || self.retained_ground()
                || self.custom_death(false)
                || self.custom_death(true)
                || self.gush(false)
                || self.severed_bleeding()
                || self.weapons
                || self.wounds())
    }

    pub fn validate(&mut self) {
        self.palette = self.palette.min(3);
        self.amount = self.amount.min(200);
        self.death_size = self.death_size.clamp(10, 200);
        self.seconds = self.seconds.min(60);
        self.fade_seconds = self.fade_seconds.min(60);
        self.water_seconds = self.water_seconds.min(30);
        self.water_flow = self.water_flow.min(200);
        self.spurts = self.spurts.min(200);
        self.death_gush = self.death_gush.min(200);
        self.gush_seconds = self.gush_seconds.min(15);
        self.severed = self.severed.min(200);
        self.severed_seconds = self.severed_seconds.min(15);
        self.weapon_coverage = self.weapon_coverage.min(200);
        self.weapon_flow = self.weapon_flow.min(200);
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct SavedBlood {
    palette: u16,
    color: Option<[u8; 3]>,
    enabled: bool,
    spray: bool,
    hit: Option<Style>,
    drips: Option<Style>,
    death: Option<Style>,
    ground: Option<Style>,
    gush_style: Option<Style>,
    severed_style: Option<Style>,
    player_death: Option<bool>,
    kurenai_player_pools: Option<bool>,
    retain_original: Option<bool>,
    fade_seconds: Option<u16>,
    water_seconds: u16,
    water_flow: Option<u16>,
    conform_retained: Option<bool>,
    model_stains: Option<bool>,
    weapons: bool,
    weapon_metal_only: bool,
    weapon_coverage: Option<u16>,
    weapon_flow: Option<u16>,
    runoff: bool,
    footprints: bool,
    smears: bool,
    amount: Option<u16>,
    death_size: Option<u16>,
    seconds: Option<u16>,
    spurts: Option<u16>,
    death_gush: Option<u16>,
    gush_seconds: Option<u16>,
    severed: Option<u16>,
    severed_seconds: Option<u16>,
    marks: Option<u32>,
    memory_mib: Option<u32>,
}

impl From<SavedBlood> for Blood {
    fn from(saved: SavedBlood) -> Self {
        let default = if saved.enabled {
            Self::modern()
        } else {
            Self::default()
        };
        Self {
            palette: saved.palette,
            color: saved.color.unwrap_or(default.color),
            hit: saved.hit.unwrap_or(if saved.spray {
                Style::Modern
            } else {
                Style::Original
            }),
            drips: saved.drips.unwrap_or(default.drips),
            death: saved.death.unwrap_or(default.death),
            ground: saved.ground.unwrap_or(default.ground),
            gush_style: saved.gush_style.unwrap_or(default.gush_style),
            severed_style: saved.severed_style.unwrap_or(default.severed_style),
            player_death: saved.player_death.unwrap_or(default.player_death),
            kurenai_player_pools: saved
                .kurenai_player_pools
                .unwrap_or(default.kurenai_player_pools),
            retain_original: saved.retain_original.unwrap_or(default.retain_original),
            fade_seconds: saved.fade_seconds.unwrap_or_default(),
            water_seconds: saved.water_seconds,
            water_flow: saved.water_flow.unwrap_or(100),
            conform_retained: saved.conform_retained.unwrap_or(default.conform_retained),
            model_stains: saved.model_stains.unwrap_or(default.model_stains),
            weapons: saved.weapons,
            weapon_metal_only: saved.weapon_metal_only,
            weapon_coverage: saved.weapon_coverage.unwrap_or(100),
            weapon_flow: saved.weapon_flow.unwrap_or_default(),
            runoff: saved.runoff,
            footprints: saved.footprints,
            smears: saved.smears,
            amount: saved.amount.unwrap_or(default.amount),
            death_size: saved.death_size.unwrap_or(default.death_size),
            seconds: saved.seconds.unwrap_or(default.seconds),
            spurts: saved.spurts.unwrap_or_default(),
            death_gush: saved.death_gush.unwrap_or_default(),
            gush_seconds: saved.gush_seconds.unwrap_or(default.gush_seconds),
            severed: saved.severed.unwrap_or(default.severed),
            severed_seconds: saved.severed_seconds.unwrap_or(default.severed_seconds),
            marks: saved.marks.unwrap_or(default.marks),
            memory_mib: saved.memory_mib.unwrap_or(default.memory_mib),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retention_budgets_migrate_and_accept_large_or_unlimited_values() {
        let old: Blood = serde_json::from_str(r#"{"marks":65535,"retain_original":true}"#).unwrap();
        assert_eq!(old.marks, 65535);
        assert_eq!(old.memory_mib, 256);
        for (marks, memory_mib) in [(1, 1), (200_000, 4096), (u32::MAX, u32::MAX), (0, 0)] {
            let mut blood: Blood = serde_json::from_value(serde_json::json!({
                "marks": marks, "memory_mib": memory_mib
            }))
            .unwrap();
            blood.validate();
            assert_eq!((blood.marks, blood.memory_mib), (marks, memory_mib));
            assert_eq!(
                serde_json::from_slice::<Blood>(&serde_json::to_vec(&blood).unwrap()).unwrap(),
                blood
            );
            if marks == 0 {
                assert_eq!(blood.mark_limit(), usize::MAX);
            }
            if memory_mib == 0 {
                assert_eq!(blood.vertex_limit(), usize::MAX);
            }
        }
        assert!(!Blood::default().retain_original);
        assert_eq!(Blood::modern().marks, 0);
        assert_eq!(Blood::exaggerated().memory_mib, 1024);
    }

    #[test]
    fn temporary_fade_is_opt_in_and_retention_overrides_it() {
        let legacy: Blood =
            serde_json::from_str(r#"{"ground":"original_hd","retain_original":false}"#).unwrap();
        assert_eq!(legacy.fade_seconds, 0);
        let mut selected: Blood = serde_json::from_str(r#"{"fade_seconds":65535}"#).unwrap();
        selected.validate();
        assert_eq!(selected.fade_seconds, 60);
        let saved = serde_json::to_vec(&selected).unwrap();
        assert_eq!(serde_json::from_slice::<Blood>(&saved).unwrap(), selected);
        assert!(selected.timed_original());
        selected.retain_original = true;
        assert!(!selected.timed_original());
    }

    #[test]
    fn legacy_preferences_migrate_and_independent_choices_roundtrip() {
        for enabled in [false, true] {
            for spray in [false, true] {
                let old = serde_json::json!({"enabled": enabled, "spray": spray, "marks": 12000});
                let blood: Blood = serde_json::from_value(old).unwrap();
                assert_eq!(
                    blood.hit,
                    if spray {
                        Style::Modern
                    } else {
                        Style::Original
                    }
                );
                assert_eq!(blood.retained_ground(), enabled);
                assert_eq!(blood.player_death, enabled);
                assert_eq!(blood.model_stains, enabled);
                assert_eq!(blood.marks, 12000);
                assert!(!blood.runoff, "Existing saved preferences keep runoff off");
                assert!(!blood.footprints && !blood.smears);
                assert_eq!(blood.water_seconds, 0);
                assert_eq!(blood.spurts, 0);
                assert_eq!((blood.death_gush, blood.gush_seconds), (0, 6));
                assert_eq!((blood.weapon_coverage, blood.weapon_flow), (100, 0));
            }
        }
        let blood = Blood {
            palette: 3,
            color: [230, 12, 20],
            hit: Style::Off,
            drips: Style::Original,
            ground: Style::Original,
            death: Style::OriginalHd,
            retain_original: true,
            player_death: false,
            death_size: 45,
            spurts: 120,
            death_gush: 140,
            gush_seconds: 9,
            weapon_coverage: 140,
            weapon_flow: 80,
            ..Blood::modern()
        };
        let encoded = serde_json::to_value(blood).unwrap();
        assert!(encoded.get("spray").is_none() && encoded.get("enabled").is_none());
        assert_eq!(serde_json::from_value::<Blood>(encoded).unwrap(), blood);
        assert!(blood.retained_ground() && blood.custom_death(false) && !blood.custom_death(true));
        assert_eq!(
            serde_json::from_str::<Blood>("{}").unwrap(),
            Blood::default()
        );
    }
}
