//! Optional local practice controls. The host reapplies these switches to
//! local sessions. Inventory edits and temporary equipment belong to the
//! character and therefore survive a checkpoint.
mod bag;
pub use bag::SupplyBag;
mod stow;
use crate::{character::Character, mission::Mission, world::World};
pub use stow::Sheathing;
pub(crate) use stow::Stance;
use tenchu_assets::{Result, kurenai::player::Hero};
use tenchu_core::ai::escalation::{Encounters, Settings};

/// Supply IDs in Kurenai item-menu order by numeric ID. The hook, weapons,
/// armour, keys, progression items and special equipment are never edited.
pub const SUPPLIES: [u8; 31] = [
    1, 2, 3, 4, 5, 6, 8, 9, 10, 12, 15, 16, 17, 18, 19, 20, 31, 32, 33, 36, 38, 39, 40, 50, 52, 53,
    54, 56, 57, 59, 61,
];
pub type Counts = [Option<u8>; SUPPLIES.len()];

pub fn allows(hero: Hero, id: u8) -> bool {
    match id {
        12 | 15 | 16 | 54 | 56 | 57 => hero == Hero::Rin,
        17..=19 | 59 | 61 => hero == Hero::Ayame,
        _ => id == 0 || SUPPLIES.contains(&id),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StealthStyle {
    #[default]
    Approach,
    Front,
    Back,
    Left,
    Right,
    FromAbove,
    Uneven,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Actions {
    pub circle: tenchu_core::input::CircleAction,
    pub r1_guard: bool,
    pub back_special: bool,
    pub repeat_jumps: bool,
    pub align_aim: bool,
    pub sheathing: Sheathing,
    pub stealth_style: StealthStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub actions: Actions,
    pub behavior: tenchu_core::ai::profiles::Settings,
    pub reinforcement_call: tenchu_core::roster::ReinforcementCall,
    pub reinforcement_limit: u16,
    pub god_mode: bool,
    pub stealth: bool,
    pub keep_active: bool,
    pub multi_target: bool,
    pub attack_assist: bool,
    pub walk_threshold: Option<u16>,
    pub independent_attacks: bool,
    pub damage_escalation: Settings,
    pub quick_shuriken_dodge: bool,
    pub strict_corpse_sight: bool,
    pub sight_percent: u16,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            actions: Default::default(),
            behavior: Default::default(),
            reinforcement_call: Default::default(),
            reinforcement_limit: 0,
            god_mode: false,
            stealth: false,
            keep_active: false,
            multi_target: false,
            attack_assist: false,
            walk_threshold: None,
            independent_attacks: false,
            damage_escalation: Default::default(),
            quick_shuriken_dodge: false,
            strict_corpse_sight: false,
            sight_percent: 100,
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Guard {
    visible: Option<usize>,
    encounters: Encounters,
}

impl Mission {
    pub fn set_practice(&mut self, options: Options) {
        if !options.damage_escalation.enabled() {
            self.guards.clear();
        }
        if !options.actions.sheathing.controls.enabled {
            self.stances = Default::default();
        }
        self.practice = options;
    }

    pub fn detections(&self, id: usize) -> Option<(u16, u16)> {
        let settings = self.practice.damage_escalation;
        let guard = self.guards.get(&id)?;
        settings.enabled().then(|| {
            (
                guard.encounters.detections,
                guard.encounters.bonus(settings),
            )
        })
    }

    // The patrol can confirm an earlier sighting on a later task tick.
    // Reactions to noises and shared alarms can set the same combat flags.
    pub(crate) fn guard_view(&mut self, c: &Character, visible: Option<usize>) {
        if !self.practice.damage_escalation.enabled() || c.companion() || c.chase_exempt {
            return;
        }
        let guard = self.guards.entry(c.id).or_default();
        guard
            .encounters
            .prepare(true, c.behavior_state == 1 && self.master.precaution <= 1);
        guard.visible = visible;
        if c.behavior_state == 17 {
            self.guard_alert(c);
        }
    }

    pub(crate) fn guard_alert(&mut self, c: &Character) {
        if self.practice.damage_escalation.enabled()
            && !self.in_cutscene
            && self.game.cutscene_status & 4 == 0
            && let Some(g) = self.guards.get_mut(&c.id)
            && g.visible.is_some()
            && g.visible == c.target
        {
            g.encounters.see_player();
        }
    }

    pub(crate) fn ignore_player(&self) -> bool {
        self.practice.stealth && !self.in_cutscene && self.game.cutscene_status & 4 == 0
    }
}

impl World {
    pub fn refill_health(&mut self, slot: usize) -> Result<()> {
        let (actor, life) = match (slot, self.partner.as_deref_mut()) {
            (0, _) => (&mut self.player.actor, &mut self.mission.player_life),
            (1, Some(p)) => (&mut p.player.actor, &mut p.player_life),
            _ => return Err("Select a local Kurenai player.".into()),
        };
        if actor.life < 1. || actor.action_flags2 & 0x800000 != 0 {
            return Err("Refill health before the player is defeated.".into());
        }
        actor.previous_life = actor.life;
        actor.life = actor.maximum_life;
        life.previous = actor.previous_life;
        life.current = actor.life;
        life.maximum = actor.maximum_life;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Character;

    #[test]
    fn invulnerability_leaves_hit_state_and_timer_sample_intact() {
        let mut m = Mission::new(1, 1);
        m.practice.god_mode = true;
        let mut c = Character {
            life: 12.,
            maximum_life: 100.,
            disguise_time: 5,
            control_type: 0,
            ..Default::default()
        };
        let mut reads = 0;
        assert!(!m.lose_life(&mut c, 300., None, 0, &mut || {
            reads += 1;
            2
        }));
        assert_eq!(
            (c.life, c.previous_life, m.player_life.current),
            (12., 12., 12.)
        );
        assert_eq!((c.disguise_time, reads), (0, 1));
        c.control_type = 2;
        assert!(!m.lose_life(&mut c, 1., None, 0, &mut || 2));
        assert!(c.life < 12.);
        c.control_type = 0;
        m.practice.god_mode = false;
        assert!(m.lose_life(&mut c, 300., None, 0, &mut || 2));
    }
}
