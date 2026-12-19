//! A clear sight test and a combat alert can occur on different ticks.
//! Only count the guard's own sighting of its current player target.
use super::{profiles::Profile, sight::Observation};
use crate::host::Memory;
use std::collections::BTreeMap;
use tenchu_assets::Result;
use tenchu_core::ai::escalation::{Encounters, Settings};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Guard {
    actor: u32,
    visible: u32,
    encounters: Encounters,
    last_dodge: Option<u32>,
    profile: Option<Profile>,
}

impl Guard {
    fn sight(&mut self, player: u32, alert: u32, stage: u32) {
        self.encounters.prepare(true, alert <= 1 && stage <= 1);
        self.visible = player;
        if player != 0 && alert == 8 {
            self.encounters.see_player();
        }
    }

    fn alert(&mut self, target: u32) {
        if self.visible != 0 && self.visible == target {
            self.encounters.see_player();
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Guards(BTreeMap<u16, Guard>);

impl Guards {
    pub(crate) fn spawn(&mut self, slot: u16) {
        self.0.remove(&slot);
    }

    pub(super) fn assign(&mut self, actor: u32, slot: u16, profile: Profile) {
        self.guard(actor, slot).profile = Some(profile);
    }

    pub(super) fn profile(&self, slot: u16) -> Option<&Profile> {
        self.0.get(&slot)?.profile.as_ref()
    }
    pub(super) fn profile_mut(&mut self, slot: u16) -> Option<&mut Profile> {
        self.0.get_mut(&slot)?.profile.as_mut()
    }
    pub(super) fn clear_overrides(&mut self) {
        for profile in self
            .0
            .values_mut()
            .filter_map(|guard| guard.profile.as_mut())
        {
            profile.clear();
        }
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
    pub(crate) fn retain(&mut self, present: u128) {
        self.0.retain(|&slot, _| present & (1u128 << slot) != 0);
    }

    fn guard(&mut self, actor: u32, slot: u16) -> &mut Guard {
        let guard = self.0.entry(slot).or_default();
        if guard.actor != actor {
            *guard = Guard {
                actor,
                ..Default::default()
            };
        }
        guard
    }

    pub(crate) fn clear_detections(&mut self) {
        for guard in self.0.values_mut() {
            guard.visible = 0;
            guard.encounters = Default::default();
        }
    }

    pub(crate) fn clear_evasions(&mut self) {
        for guard in self.0.values_mut() {
            guard.last_dodge = None;
        }
    }

    pub(super) fn evade(&mut self, actor: u32, slot: u16, tick: u32, interval: u32) -> bool {
        let guard = self.guard(actor, slot);
        if guard
            .last_dodge
            .is_some_and(|last| tick.wrapping_sub(last) < interval)
        {
            return false;
        }
        guard.last_dodge = Some(tick);
        true
    }

    pub(super) fn observe(
        &mut self,
        ram: &Memory<'_>,
        actor: u32,
        slot: u16,
        test: &Observation,
        visible: bool,
    ) -> Result<()> {
        let guard = self.guard(actor, slot);
        let target = ram.read::<u32>(actor + 1268)?;
        let player = if visible && target != 0 && crate::actors::target::player(ram, target)? {
            target
        } else {
            0
        };
        guard.sight(player, test.alert, test.stage_alert);
        Ok(())
    }

    pub(super) fn alert(&mut self, ram: &Memory<'_>, actor: u32) -> Result<()> {
        let slot = ram.read::<u16>(actor + 1220)?;
        if let Some(guard) = self.0.get_mut(&slot)
            && guard.actor == actor
        {
            guard.alert(ram.read(actor + 1268)?);
        }
        Ok(())
    }

    pub(crate) fn info(&self, slot: i32, settings: Settings) -> (u16, u16) {
        self.0.get(&(slot as u16)).map_or((0, 0), |g| {
            (g.encounters.detections, g.encounters.bonus(settings))
        })
    }

    pub(crate) fn scale(&self, owner: u32, loss: f32, settings: Settings) -> f32 {
        let bonus = self
            .0
            .values()
            .find(|g| g.actor == owner)
            .map_or(0, |g| g.encounters.bonus(settings));
        if bonus == 0 {
            loss
        } else {
            loss * (1. + f32::from(bonus) / 100.)
        }
    }
}

#[test]
fn a_shared_alarm_and_brief_loss_of_sight_do_not_count_again() {
    let mut guard = Guard::default();
    guard.sight(0, 0, 1);
    guard.alert(12);
    assert_eq!(guard.encounters.detections, 0);
    guard.sight(12, 8, 8);
    guard.sight(0, 4, 4);
    guard.sight(12, 8, 8);
    guard.sight(0, 0, 8);
    guard.sight(12, 8, 8);
    assert_eq!(guard.encounters.detections, 1);
    guard.sight(12, 0, 1);
    guard.alert(24);
    assert_eq!(guard.encounters.detections, 1);
    guard.alert(12);
    guard.sight(12, 8, 8);
    assert_eq!(guard.encounters.detections, 2);
}
