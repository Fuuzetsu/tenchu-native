use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tenchu_core::effects::RumbleAction;
#[cfg(not(target_arch = "wasm32"))]
use tenchu_kurenai::input::Pulse as KurenaiPulse;
#[cfg(not(target_arch = "wasm32"))]
use tenchu_rfd::Pulse;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vibration {
    pub intensity: u16,
    pub actions: BTreeMap<RumbleAction, u16>,
    #[cfg(not(target_arch = "wasm32"))]
    pub rfd: BTreeMap<Pulse, u16>,
    #[cfg(not(target_arch = "wasm32"))]
    pub kurenai: BTreeMap<KurenaiPulse, u16>,
}

impl Default for Vibration {
    fn default() -> Self {
        Self {
            intensity: 100,
            actions: BTreeMap::new(),
            #[cfg(not(target_arch = "wasm32"))]
            rfd: BTreeMap::new(),
            #[cfg(not(target_arch = "wasm32"))]
            kurenai: BTreeMap::new(),
        }
    }
}

impl Vibration {
    pub fn validate(&mut self) {
        self.intensity = self.intensity.min(200);
        #[cfg(not(target_arch = "wasm32"))]
        for value in self.rfd.values_mut().chain(self.kurenai.values_mut()) {
            *value = (*value).min(200);
        }
        for value in self.actions.values_mut() {
            *value = (*value).min(200);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn xbox_intensity(&self, pulse: Pulse) -> u16 {
        self.rfd.get(&pulse).copied().unwrap_or(100)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn xbox_gain(&self, pulse: Pulse) -> f32 {
        f32::from(self.intensity) * f32::from(self.xbox_intensity(pulse)) / 10_000.
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn kurenai_intensity(&self, pulse: KurenaiPulse) -> u16 {
        self.kurenai.get(&pulse).copied().unwrap_or(100)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn kurenai_feedback(&self, v: tenchu_kurenai::input::Vibration) -> ([u16; 2], f32) {
        let [small, large] = v.motors;
        let motors = [
            u16::from(large) * 257,
            if small == 0 { 0 } else { u16::MAX },
        ];
        let gain = f32::from(self.intensity) * f32::from(self.kurenai_intensity(v.pulse)) / 10_000.;
        (motors, gain)
    }

    pub fn intensity(&self, action: RumbleAction) -> u16 {
        self.actions.get(&action).copied().unwrap_or(100)
    }

    pub fn gain(&self, action: RumbleAction) -> f32 {
        f32::from(self.intensity) * f32::from(self.intensity(action)) / 10_000.0
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn kurenai_description(pulse: KurenaiPulse) -> (&'static str, &'static str) {
    use KurenaiPulse::*;
    match pulse {
        Options => (
            "Vibration test",
            "Preview when turning on vibration in the game's Options menu.",
        ),
        PlayerMotion => (
            "Player moves",
            "Feedback built into player animations, including attacks.",
        ),
        EnemyMotion => ("Enemy moves", "Feedback built into enemy animations."),
        Hit => (
            "Landing a hit",
            "Your strike connects and the target reacts.",
        ),
        Grab => (
            "Caught in a grab",
            "Taking damage while an enemy holds you.",
        ),
        Landing => ("Hard landing", "Landing after a long drop without rolling."),
        Grip => ("Grip warning", "Increasing pulses as your grip runs out."),
        Trap => ("Floor trap", "A trap opens under your character."),
        Alert => ("Enemy alert", "The detection gauge signals an alert."),
        Cutscene => (
            "Story scenes",
            "Vibration cues from in-engine scenes, including Playhouse.",
        ),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn xbox_description(pulse: Pulse) -> (&'static str, &'static str) {
    match pulse {
        Pulse::Options => (
            "Vibration test",
            "Test pulses when enabling or confirming vibration in the Xbox controls menu.",
        ),
        Pulse::Attack => (
            "Attack moves",
            "Pulses built into specific attack animations, including Tesshu’s charged strikes.",
        ),
        Pulse::Hit => (
            "Landing a hit",
            "Your attack connects and the target reacts to the hit.",
        ),
        Pulse::Grab => (
            "Caught in a grab",
            "Impacts and strikes while an opponent holds you.",
        ),
        Pulse::Slam => ("Body slam", "You hit the ground during a throw or slam."),
        Pulse::BossStep => (
            "Heavy footsteps",
            "Heavy footsteps during certain boss encounters.",
        ),
        Pulse::HardLanding => (
            "Hard landing",
            "Landing after a long fall, including a drop from the ceiling.",
        ),
        Pulse::Ceiling => (
            "Ceiling grip",
            "Increasing pulses as stamina runs down while hanging from the ceiling.",
        ),
        Pulse::Trapdoor => ("Trapdoors", "A castle trapdoor gives way."),
        Pulse::Alert => (
            "Enemy alert",
            "The warning pulse that accompanies the alert sound on the HUD.",
        ),
    }
}

pub fn description(action: RumbleAction) -> (&'static str, &'static str) {
    match action {
        RumbleAction::Attack => ("Weapon swing", "Start of an attack's active swing."),
        RumbleAction::WeaponClash => ("Weapon clash", "Your weapon collides with another weapon."),
        RumbleAction::Hit => ("Landing a hit", "Your attack connects with a person."),
        RumbleAction::HitBlocked => ("Attack blocked", "An opponent blocks your attack."),
        RumbleAction::Block => ("Blocking an attack", "You block an incoming attack."),
        RumbleAction::Damage => ("Melee damage", "You are hit by another actor's attack."),
        RumbleAction::ItemDamage => (
            "Item / trap damage",
            "You are hurt by an item, projectile, fire or trap.",
        ),
        RumbleAction::TargetHit => (
            "Animal / target hit",
            "Your attack connects with an animal or training target.",
        ),
        RumbleAction::Knockdown => (
            "Body slam / hard fall",
            "Ground impact after being knocked airborne or a damaging fall.",
        ),
        RumbleAction::StealthKill => (
            "Stealth kill",
            "Authored impact pulses during a stealth kill.",
        ),
        RumbleAction::StealthInterrupted => (
            "Uneven-ground stealth kill",
            "Impact when a stealth kill ends early because the actors are at different heights.",
        ),
        RumbleAction::JumpCollision => (
            "Jump collision",
            "A jump is interrupted by terrain contact above the floor.",
        ),
        RumbleAction::Landing => (
            "Normal landing",
            "Landing from a normal jump or short fall.",
        ),
        RumbleAction::HeavyLanding => ("Heavy landing", "Landing hard without taking fall damage."),
        RumbleAction::FlipLanding => ("Flip landing", "Landing from a flip."),
        RumbleAction::LedgeGrab => ("Ledge grab", "Catching a ledge."),
        RumbleAction::WaterEntry => ("Entering water", "Entering swimming or drowning depth."),
        RumbleAction::Carry => (
            "Carrying a body",
            "Native T2's pulse when picking up a corpse.",
        ),
        RumbleAction::Drowning => (
            "Drowning",
            "Native T2's motor pulses as health falls after running out of breath.",
        ),
        RumbleAction::Scenery => (
            "Scenery contact",
            "Native T2's floor traps and collapsing platforms.",
        ),
        RumbleAction::Detection => (
            "Enemy detection",
            "Native T2's repeated warning while guards detect the player.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Settings, menu::Item, presets};

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn kurenai_pulse_gain_follows_the_latched_port_and_isolates_other_games() {
        use crate::{
            debug::Debug,
            settings::{
                menu::{Page, rows_for},
                runtime::Runtime,
            },
        };
        use tenchu_kurenai::input::{Pad, Port};
        let mut settings: Settings = serde_json::from_str(
            r#"{"vibration":{"intensity":150,"actions":{"hit":0},"rfd":{"hit":20}}}"#,
        )
        .unwrap();
        let rows = rows_for(
            Runtime::Kurenai,
            Page::Vibration,
            &settings,
            &Debug::default(),
            false,
        );
        assert_eq!(rows.len(), KurenaiPulse::ALL.len() + 2);
        for pulse in KurenaiPulse::ALL {
            let item = Item::KurenaiVibration(pulse);
            assert!(rows.iter().any(|r| r.item == item && r.value == "100%"));
            assert!(Runtime::Kurenai.unavailable(item).is_none());
            assert!(Runtime::Darkness.unavailable(item).is_some());
            assert!(Runtime::Tenchu2.unavailable(item).is_some());
        }
        let hit = Item::KurenaiVibration(KurenaiPulse::Hit);
        assert!(hit.change_setting(&mut settings, -10));
        let mut settings: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        let mut port = Port::default();
        port.vibration.request(KurenaiPulse::Hit, 1, 200, 20);
        port.update(Pad::default());
        port.vibration.request(KurenaiPulse::Grab, 0, 32, 12);
        let restored: Port = serde_json::from_str(&serde_json::to_string(&port).unwrap()).unwrap();
        assert_eq!(
            settings.vibration.kurenai_feedback(restored.vibration),
            ([51400, u16::MAX], 0.75)
        );
        port.update(Pad::default());
        assert_eq!(
            settings.vibration.kurenai_feedback(port.vibration),
            ([8224, 0], 1.5)
        );
        assert!(hit.reset_setting(&mut settings));
        assert_eq!(
            settings.vibration.kurenai_feedback(restored.vibration).1,
            1.5
        );
        assert_eq!(settings.vibration.xbox_intensity(Pulse::Hit), 20);
        assert_eq!(settings.vibration.gain(RumbleAction::Hit), 0.);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn xbox_pulses_share_the_master_but_keep_their_own_levels() {
        use crate::{
            debug::Debug,
            settings::{
                menu::{Page, rows_for},
                runtime::Runtime,
            },
        };
        let mut settings: Settings =
            serde_json::from_str(r#"{"vibration":{"intensity":150,"actions":{"hit":0}}}"#).unwrap();
        let rows = rows_for(
            Runtime::Darkness,
            Page::Vibration,
            &settings,
            &Debug::default(),
            false,
        );
        assert_eq!(rows.len(), Pulse::ALL.len() + 2);
        for pulse in Pulse::ALL {
            let item = Item::RfdVibration(pulse);
            assert!(
                rows.iter()
                    .any(|row| row.item == item && row.value == "100%")
            );
            assert!(Runtime::Darkness.unavailable(item).is_none());
            assert!(Runtime::Tenchu2.unavailable(item).is_some());
        }
        let item = Item::RfdVibration(Pulse::Hit);
        assert!(item.change_setting(&mut settings, -10));
        let saved = serde_json::to_string(&settings).unwrap();
        let mut settings: Settings = serde_json::from_str(&saved).unwrap();
        assert_eq!(settings.vibration.xbox_gain(Pulse::Hit), 0.75);
        assert_eq!(settings.vibration.xbox_gain(Pulse::Attack), 1.5);
        assert!(item.reset_setting(&mut settings));
        assert_eq!(settings.vibration.xbox_gain(Pulse::Hit), 1.5);
        assert_eq!(settings.vibration.gain(RumbleAction::Hit), 0.);
    }

    #[test]
    fn vibration_preferences_migrate_scale_and_reset_independently() {
        let mut settings: Settings =
            serde_json::from_str(r#"{"frontend":{"rumble":false}}"#).unwrap();
        assert!(!settings.frontend.rumble);
        for action in RumbleAction::ALL {
            assert_eq!(settings.vibration.gain(action), 1.0);
            assert!(Item::VibrationAction(action).change_setting(&mut settings, -10));
            assert_eq!(settings.vibration.gain(action), 0.5);
        }
        Item::VibrationIntensity.change_setting(&mut settings, -10);
        assert_eq!(settings.vibration.gain(RumbleAction::Attack), 0.25);
        Item::VibrationAction(RumbleAction::Landing).change_setting(&mut settings, -100);
        assert_eq!(settings.vibration.gain(RumbleAction::Landing), 0.0);
        Item::VibrationAction(RumbleAction::Attack).reset_setting(&mut settings);
        assert_eq!(settings.vibration.gain(RumbleAction::Attack), 0.5);
        let encoded = serde_json::to_string(&settings).unwrap();
        let mut restored: Settings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(restored, settings);
        restored.set_visual_preset(presets::MODERN_ULTRA);
        restored.retro = true;
        assert_eq!(restored.rendering().vibration, settings.vibration);
        assert!(!restored.frontend.rumble);
        restored.vibration.intensity = u16::MAX;
        restored
            .vibration
            .actions
            .insert(RumbleAction::Attack, u16::MAX);
        restored.validate();
        assert_eq!(restored.vibration.gain(RumbleAction::Attack), 4.0);
        assert_eq!(restored.vibration.gain(RumbleAction::Landing), 0.0);
    }
}
