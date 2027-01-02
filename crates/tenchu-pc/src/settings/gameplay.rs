use super::{Settings, runtime::Runtime};
use crate::debug::Debug;

pub struct Preset {
    pub name: &'static str,
    pub help: &'static str,
    pub active: bool,
    pub sight: u16,
    pub cutscenes: u16,
    pub practice: bool,
}

impl Preset {
    pub fn cutscene_speed(&self, settings: &Settings) -> u16 {
        if settings.fast_preset_cutscenes {
            self.cutscenes
        } else {
            1
        }
    }
}

pub const PRESETS: [Preset; 5] = [
    Preset {
        name: "Original",
        help: "Original activation, 100% sight and 1x cutscenes. Disables practice tools; inventory is kept.",
        active: false,
        sight: 100,
        cutscenes: 1,
        practice: false,
    },
    Preset {
        name: "Living world",
        help: "All enemies keep thinking. Original sight range and no cheats.",
        active: true,
        sight: 100,
        cutscenes: 4,
        practice: false,
    },
    Preset {
        name: "Keen guards",
        help: "All enemies keep thinking with 125% sight range. Practice tools stay off.",
        active: true,
        sight: 125,
        cutscenes: 4,
        practice: false,
    },
    Preset {
        name: "Relaxed stealth",
        help: "All enemies keep thinking with 75% sight range. Practice tools stay off.",
        active: true,
        sight: 75,
        cutscenes: 4,
        practice: false,
    },
    Preset {
        name: "Practice",
        help: "During a mission: god mode, never noticed and click-to-teleport. All enemies active, 100% sight; inventory is kept.",
        active: true,
        sight: 100,
        cutscenes: 1,
        practice: true,
    },
];

pub fn current(settings: &Settings, debug: &Debug) -> Option<usize> {
    current_for(Runtime::Gaisen, settings, debug)
}

pub(crate) fn kurenai_walking(settings: &Settings, debug: &Debug) -> super::Walking {
    if debug.kurenai.seeded {
        debug.kurenai.walking
    } else {
        settings.kurenai_walking
    }
}

pub(crate) fn kurenai_bleeding(
    settings: &Settings,
    debug: &Debug,
) -> tenchu_core::game::bleeding::Settings {
    if debug.kurenai.seeded {
        debug.kurenai.bleeding
    } else {
        settings.kurenai_bleeding
    }
}

pub(crate) fn kurenai_options(
    settings: &Settings,
    debug: &Debug,
) -> tenchu_kurenai::practice::Options {
    let k = &debug.kurenai;
    let walking = kurenai_walking(settings, debug);
    tenchu_kurenai::practice::Options {
        actions: if k.seeded {
            k.actions
        } else {
            settings.kurenai_actions
        },
        reinforcement_call: if k.seeded {
            k.reinforcement_call
        } else {
            settings.kurenai_reinforcement_call
        },
        reinforcement_limit: if k.seeded {
            k.reinforcement_limit
        } else {
            settings.kurenai_reinforcement_limit
        },
        behavior: if k.seeded {
            k.behavior
        } else {
            settings.kurenai_behavior
        },
        walk_threshold: walking.enabled.then_some(walking.threshold),
        god_mode: debug.god_mode,
        stealth: debug.stealth,
        sight_percent: debug.sight_percent,
        keep_active: if k.seeded {
            k.keep_active
        } else {
            settings.keep_enemies_active
        },
        damage_escalation: if k.seeded {
            k.damage_escalation
        } else {
            settings.kurenai_damage_escalation
        },
        strict_corpse_sight: if k.seeded {
            k.strict_corpse_sight
        } else {
            settings.kurenai_strict_corpse_sight
        },
        quick_shuriken_dodge: if k.seeded {
            k.quick_shuriken_dodge
        } else {
            settings.kurenai_quick_shuriken_dodge
        },
        independent_attacks: if k.seeded {
            k.independent_attacks
        } else {
            settings.kurenai_independent_attacks
        },
        attack_assist: if k.seeded {
            k.attack_assist
        } else {
            settings.kurenai_attack_assist
        },
        multi_target: if k.seeded {
            k.multi_target
        } else {
            settings.kurenai_multi_target_attacks
        },
    }
}

pub fn current_for(runtime: Runtime, settings: &Settings, debug: &Debug) -> Option<usize> {
    let k = &debug.kurenai;
    let seeded = runtime == Runtime::Kurenai && k.seeded;
    let armor = runtime == Runtime::Kurenai && k.initial_armor[k.player];
    PRESETS.iter().position(|p| {
        let rules = match runtime {
            Runtime::Taizen => {
                !settings.environment_sight.enabled
                    && !settings.independent_attacks
                    && !settings.behavior_profiles.enabled
                    && !settings.bleeding.enabled
                    && !settings.walking.enabled
                    && !settings.damage_escalation.enabled()
                    && !settings.quick_shuriken_dodge
            }
            Runtime::Kurenai => {
                let opts = kurenai_options(settings, debug);
                opts.keep_active == p.active
                    && !opts.behavior.enabled
                    && (!opts.keep_active
                        || (opts.reinforcement_limit == 0
                            && opts.reinforcement_call == Default::default()))
                    && opts.actions == Default::default()
                    && opts.walk_threshold.is_none()
                    && !kurenai_bleeding(settings, debug).enabled
                    && !opts.damage_escalation.enabled()
                    && !opts.strict_corpse_sight
                    && !opts.quick_shuriken_dodge
                    && !opts.independent_attacks
                    && !opts.multi_target
                    && !opts.attack_assist
            }
            Runtime::Darkness => {
                !settings.rfd_bleeding.enabled
                    && !settings.rfd_sheathing.enabled
                    && !settings.rfd_walking.enabled
                    && !settings.rfd_back_special
                    && !settings.rfd_camera_relative
                    && settings.rfd_circle_action == Default::default()
                    && settings.rfd_movesets == [0; 2]
                    && settings.rfd_styles.iter().all(String::is_empty)
                    && !settings.rfd_guard_controls
                    && !settings.rfd_strict_corpse_sight
                    && !settings.rfd_attack_assist
                    && !settings.rfd_multi_target_attacks
                    && !settings.rfd_independent_attacks
                    && !settings.rfd_quick_shuriken_dodge
                    && !settings.rfd_behavior.enabled
                    && settings.rfd_reinforcement_limit == 0
                    && settings.rfd_reinforcement_call == Default::default()
                    && !settings.rfd_damage_escalation.enabled()
                    && settings.rfd_executions.chance == 0
                    && !settings.rfd_dismemberment.active()
                    && settings.rfd_stealth_heads == super::RFD_STEALTH_HEADS
            }
            _ => original_ps1_rules(settings, p.active),
        };
        rules
            && (runtime == Runtime::Kurenai || settings.keep_enemies_active == p.active)
            && debug.sight_percent == p.sight
            && (seeded || settings.cutscene_speed == p.cutscene_speed(settings))
            && debug.speed == 100
            && debug.god_mode == p.practice
            && debug.stealth == p.practice
            && debug.click_teleport == p.practice
            && !debug.click_kill
            && debug.armor == armor
    })
}

fn original_ps1_rules(settings: &Settings, active: bool) -> bool {
    !settings.environment_sight.enabled
        && !settings.independent_attacks
        && !settings.quick_shuriken_dodge
        && !settings.strict_corpse_sight
        && !settings.guard_controls
        && !settings.unarmed_guard
        && settings.circle_action == Default::default()
        && !settings.walking.enabled
        && !settings.sheathing.enabled
        && !settings.bleeding.enabled
        && !settings.dismemberment.active()
        && !settings.damage_escalation.enabled()
        && !settings.attack_assist
        && !settings.behavior_profiles.enabled
        && !settings.multi_target_attacks
        && !settings.full_enemy_melee_damage
        && !settings.back_special
        && settings.stealth_choice == Default::default()
        && !settings.corpse_dragging
        && settings.enemy_executions.chance == 0
        && !settings.native_stealth_terrain
        && (!active
            || (settings.reinforcement_limit == 0
                && settings.reinforcement_call == Default::default()))
}
