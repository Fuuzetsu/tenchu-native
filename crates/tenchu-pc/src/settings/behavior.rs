use super::{edit::cycle as choose, menu::Item};
use tenchu_core::ai::profiles::{Combat, Idle, Overrides, Settings as Profiles};

pub(crate) fn change_actor(overrides: &mut Overrides, item: Item, direction: i32, reset: bool) {
    match item {
        Item::ActorCombat => {
            overrides.combat = if reset {
                None
            } else {
                choose(
                    overrides.combat,
                    &[None]
                        .into_iter()
                        .chain(Combat::ALL.map(Some))
                        .collect::<Vec<_>>(),
                    direction,
                )
            }
        }
        _ => {
            overrides.idle = if reset {
                None
            } else {
                choose(
                    overrides.idle,
                    &[None]
                        .into_iter()
                        .chain(Idle::ALL.map(Some))
                        .collect::<Vec<_>>(),
                    direction,
                )
            }
        }
    }
}

pub(crate) fn change(settings: &mut Profiles, item: Item, direction: i32, reset: bool) {
    let defaults = Profiles::default();
    match item {
        Item::BehaviorProfiles => settings.enabled = !reset && !settings.enabled,
        Item::BehaviorCombat => {
            settings.combat = if reset {
                defaults.combat
            } else {
                choose(settings.combat, &Combat::ALL, direction)
            }
        }
        Item::BehaviorIdle => {
            settings.idle = if reset {
                defaults.idle
            } else {
                choose(settings.idle, &Idle::ALL, direction)
            }
        }
        Item::BehaviorQuickTurns => settings.quick_turns = reset || !settings.quick_turns,
        Item::BehaviorShuriken => {
            settings.watchman_shuriken = !reset && !settings.watchman_shuriken
        }
        Item::BehaviorProgression => settings.progression = !reset && !settings.progression,
        Item::BehaviorSeed => {
            settings.seed = if reset {
                defaults.seed
            } else {
                (i32::from(settings.seed) + direction).clamp(0, 65535) as u16
            }
        }
        _ => unreachable!(),
    }
}
