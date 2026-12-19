//! Optional roles for ordinary placed guards. The shared assignment uses
//! its own seed, independent of the Xbox random stream.
use super::encounters::Guards;
use crate::{
    Game, Pad,
    actors::{actions, target},
    campaign::Hero,
    host::Memory,
};
use tenchu_assets::{ReadAt, Result};
use tenchu_core::ai::profiles::{Combat, Idle, Overrides, SHURIKEN_BUDGET, Settings};

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Profile {
    kind: u8,
    response: u8,
    later: bool,
    overrides: Overrides,
    remaining: u8,
    last_throw: Option<u32>,
    pub(super) call: super::reinforcements::Call,
}

#[derive(Clone, Copy)]
pub(super) struct Role {
    pub combat: Combat,
    pub idle: Idle,
    pub slot: u16,
}

impl Profile {
    pub(crate) fn new([kind, response]: [u8; 2], hero: Hero, stage: u8, difficulty: u32) -> Self {
        let threshold = match difficulty {
            0 => 6,
            1 => 4,
            _ => 2,
        };
        let later = hero
            .mission_slot(stage)
            .is_some_and(|index| index + 1 >= threshold);
        Self {
            kind,
            response,
            later,
            overrides: Overrides::default(),
            remaining: SHURIKEN_BUDGET,
            last_throw: None,
            call: Default::default(),
        }
    }

    pub(super) fn matches(&self, id: i32) -> bool {
        id == i32::from(self.response)
    }

    pub(super) fn role(&self, id: u16, settings: Settings) -> Option<Role> {
        if !settings.enabled || (settings.progression && !self.later) {
            return None;
        }
        Some(Role {
            combat: settings.assignment(
                usize::from(id),
                i16::from(self.kind),
                self.overrides.combat,
            ),
            idle: self.overrides.idle.unwrap_or(settings.idle),
            slot: id,
        })
    }
}

impl Guards {
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn shuriken(&self, slot: u16) -> Option<u8> {
        self.profile(slot).map(|p| p.remaining)
    }

    pub(super) fn role(
        &self,
        ram: &Memory<'_>,
        actor: u32,
        settings: Settings,
    ) -> Result<Option<Role>> {
        if !settings.enabled || ram.read::<f32>(actor + 72)? <= 0. {
            return Ok(None);
        }
        let slot = ram.read::<u16>(actor + 1220)?;
        let Some(profile) = self.profile(slot) else {
            return Ok(None);
        };
        if ram.read::<u16>(actor + 1222)? != u16::from(profile.response) {
            return Ok(None);
        }
        Ok(profile.role(slot, settings))
    }

    pub(super) fn can_throw(&self, slot: u16, tick: u32, interval: u32) -> bool {
        self.profile(slot).is_some_and(|p| {
            p.remaining != 0
                && p.last_throw
                    .is_none_or(|last| tick.wrapping_sub(last) >= interval)
        })
    }

    pub(crate) fn spend_shuriken(&mut self, slot: u16, tick: u32) -> bool {
        let Some(p) = self.profile_mut(slot) else {
            return false;
        };
        if p.remaining == 0 {
            return false;
        }
        p.remaining -= 1;
        p.last_throw = Some(tick);
        true
    }
}

impl<S: ReadAt> Game<S> {
    pub fn guard_behavior(&self, slot: i32) -> Option<(Overrides, Option<Combat>)> {
        if !self.state.playing() || self.state.mission_flags & 9 != 0 {
            return None;
        }
        let id = u16::try_from(slot).ok()?;
        let tools = &self.host.tools;
        let profile = tools.guards.profile(id)?;
        self.actors()
            .iter()
            .find(|a| a.slot == slot && a.health > 0. && profile.matches(a.id))?;
        Some((
            profile.overrides,
            profile
                .role(id, tools.tweaks.behavior)
                .map(|role| role.combat),
        ))
    }

    pub fn set_guard_behavior(&mut self, slot: i32, overrides: Overrides) -> Result<()> {
        let Some((_, Some(_))) = self.guard_behavior(slot) else {
            return Err(
                "Enable profiles and select a living patrol guard in an eligible mission.".into(),
            );
        };
        self.host
            .tools
            .guards
            .profile_mut(slot as u16)
            .unwrap()
            .overrides = overrides;
        Ok(())
    }

    pub fn clear_guard_overrides(&mut self) {
        self.host.tools.guards.clear_overrides();
    }
}

impl Profile {
    pub(super) fn clear(&mut self) {
        self.overrides = Overrides::default();
    }
}

pub(super) fn can_aim(ram: &Memory<'_>, actor: u32, standby: u32) -> Result<bool> {
    Ok(actions::available(ram, actor, 90, standby)?
        && target::player(ram, ram.read(actor + 1268)?)?)
}

impl Role {
    pub(super) fn strafe(self, seed: u16) -> u32 {
        u32::from(
            Pad::BLACK
                | if (seed ^ self.slot) & 1 == 0 {
                    Pad::LEFT
                } else {
                    Pad::RIGHT
                },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn watchman_keeps_his_budget_across_edits_and_releases_it_on_reuse() {
        let mut guards = Guards::default();
        let profile = || Profile::new([46, 23], Hero::Ayame, 1, 1);
        guards.assign(0x1234, 4, profile());
        assert!(guards.spend_shuriken(4, u32::MAX - 9));
        assert!(!guards.can_throw(4, 109, 120));
        assert!(guards.can_throw(4, 110, 120));
        assert!(guards.spend_shuriken(4, 110));
        guards.profile_mut(4).unwrap().overrides.combat = Some(Combat::Cautious);
        guards.clear_overrides();
        assert!(guards.spend_shuriken(4, 230));
        assert!(!guards.can_throw(4, 350, 120));
        assert!(!guards.spend_shuriken(4, 350));
        guards.spawn(4);
        assert!(!guards.can_throw(4, 350, 120));
        guards.assign(0x1234, 4, profile());
        assert!(guards.can_throw(4, 350, 120));
    }

    #[test]
    fn progression_uses_hero_order_and_overrides_survive_toggling() {
        let mut settings = Settings {
            enabled: true,
            progression: true,
            combat: Combat::Reckless,
            ..Default::default()
        };
        let mut p = Profile::new([46, 23], Hero::Rikimaru, 1, 0);
        let first = Profile::new([46, 23], Hero::Ayame, 1, 0);
        assert!(first.role(8, settings).is_none());
        assert_eq!(p.role(8, settings).unwrap().combat, Combat::Reckless);
        p.overrides.combat = Some(Combat::Original);
        settings.enabled = false;
        assert!(p.role(8, settings).is_none());
        settings.enabled = true;
        assert_eq!(p.role(8, settings).unwrap().combat, Combat::Original);
        p.clear();
        assert_eq!(p.role(8, settings).unwrap().combat, Combat::Reckless);
    }
}
