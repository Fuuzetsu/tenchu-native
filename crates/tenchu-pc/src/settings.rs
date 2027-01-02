mod experiment;
mod menu_buttons;
pub mod taizen;
pub use experiment::Experiment;
pub use menu_buttons::MenuButtons;
pub(crate) mod behavior;
mod blood;
pub(crate) mod edit;
pub mod menu;
pub mod overlay;
pub mod runtime;
pub(crate) mod surface;
pub(crate) use blood::palette as blood_palette;
pub use blood::{Blood, Style as BloodStyle};
pub(crate) mod sight;
mod sky;
pub use sky::Sky;
pub(crate) use sky::backdrop;
mod weather;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use weather::Forecast;
pub use weather::{Climate, Conditions, Weather, WeatherMode};
mod water;
pub use water::Water;
mod models;
pub use models::Models;
mod effects;
pub use effects::Effects;
mod motion;
pub use motion::Motion;
pub mod gameplay;
pub mod library;
mod rendering;
pub(crate) use rendering::Rendering;
mod post;
pub mod presets;
pub use post::Post;
mod vibration;
pub use vibration::Vibration;
mod navigation;
pub use navigation::Navigation;
mod walking;
pub use walking::Walking;
pub mod mix;
pub(crate) mod styles;
pub(crate) mod unarmed;

use serde::{Deserialize, Serialize};
use tenchu_assets::darkness::arena::FIGHTERS;
mod store;
pub use store::Store;

pub const RFD_EXECUTIONS: [&str; 4] = ["Match player", "Rikimaru", "Ayame", "Tesshu"];
pub const RFD_STEALTH_HEADS: [u16; 6] = [15, 15, 15, 20, 30, 30];

pub(crate) fn rfd_movesets() -> impl Iterator<Item = &'static str> {
    std::iter::once("Original").chain(FIGHTERS.iter().map(|f| f.name))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KurenaiSplit {
    #[default]
    SideBySide,
    Stacked,
    Auto,
}

impl KurenaiSplit {
    const ALL: [Self; 3] = [Self::SideBySide, Self::Stacked, Self::Auto];

    fn label(self) -> &'static str {
        match self {
            Self::SideBySide => "Side by side",
            Self::Stacked => "Stacked",
            Self::Auto => "Auto fit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(skip)]
    pub taizen: taizen::Options,
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub pinned_settings: std::collections::BTreeSet<String>,
    pub network_name: String,
    pub experiment: Experiment,
    pub enemy_replacements: crate::enemy_replacements::Saved,
    pub check_for_updates: bool,
    pub ask_which_game: bool,
    pub touch: crate::touch::Settings,
    pub show_fps: bool,
    pub show_performance: bool,
    pub pause_on_defocus: bool,
    pub pause_in_menu: bool,
    pub music_while_paused: bool,
    pub circle_confirm: bool,
    pub triangle_cancel: bool,
    pub mission_hints: bool,
    pub t1_menu: crate::tenchu1::MenuArt,
    pub t2_game_over: bool,
    pub wait_after_death: bool,
    pub live_death_scene: bool,
    pub keep_enemies_active: bool,
    pub independent_attacks: bool,
    pub quick_shuriken_dodge: bool,
    pub strict_corpse_sight: bool,
    pub rfd_strict_corpse_sight: bool,
    pub rfd_attack_assist: bool,
    pub rfd_multi_target_attacks: bool,
    pub rfd_independent_attacks: bool,
    pub rfd_quick_shuriken_dodge: bool,
    pub rfd_behavior: tenchu_core::ai::profiles::Settings,
    pub rfd_reinforcement_limit: u16,
    pub rfd_reinforcement_call: tenchu_core::roster::ReinforcementCall,
    pub rfd_damage_escalation: tenchu_core::ai::escalation::Settings,
    pub guard_controls: bool,
    pub guard_draw: bool,
    pub unarmed_guard: bool,
    pub circle_action: tenchu_core::input::CircleAction,
    pub walking: Walking,
    pub rfd_walking: Walking,
    pub kurenai_walking: Walking,
    pub kurenai_actions: tenchu_kurenai::practice::Actions,
    pub kurenai_reinforcement_limit: u16,
    pub kurenai_reinforcement_call: tenchu_core::roster::ReinforcementCall,
    pub kurenai_behavior: tenchu_core::ai::profiles::Settings,
    pub rfd_back_special: bool,
    pub rfd_camera_relative: bool,
    pub rfd_align_aim: bool,
    pub rfd_circle_action: tenchu_core::input::CircleAction,
    pub rfd_guard_controls: bool,
    pub rfd_guard_draw: bool,
    pub rfd_unarmed_guard: bool,
    pub sheathing: tenchu_core::game::sheathing::Settings,
    pub prefer_t2_fists: bool,
    pub hero_unarmed_styles: [Option<tenchu_core::game::sheathing::UnarmedStyle>; 3],
    pub bleeding: tenchu_core::game::bleeding::Settings,
    pub rfd_sheathing: tenchu_core::game::sheathing::Settings,
    pub rfd_executions: tenchu_core::game::executions::Settings,
    pub rfd_execution_animations: usize,
    pub rfd_dismemberment: tenchu_core::game::dismemberment::Settings,
    pub rfd_bleeding: tenchu_core::game::bleeding::Settings,
    pub dismemberment: tenchu_core::game::dismemberment::Settings,
    pub native_stealth_heads: [u16; 4],
    pub native_blade_heads: [u16; 5],
    pub rfd_death_chance: u16,
    pub rfd_stealth_heads: [u16; 6],
    pub native_stealth_terrain: bool,
    pub damage_escalation: tenchu_core::ai::escalation::Settings,
    pub multi_target_attacks: bool,
    pub full_enemy_melee_damage: bool,
    pub back_special: bool,
    pub stealth_choice: tenchu_core::game::executions::StealthChoice,
    pub corpse_dragging: bool,
    pub enemy_executions: tenchu_core::game::executions::Settings,
    pub attack_assist: bool,
    pub behavior_profiles: tenchu_core::ai::profiles::Settings,
    pub reinforcement_limit: u16,
    pub reinforcement_call: tenchu_core::roster::ReinforcementCall,
    pub sight_percent: u16,
    pub environment_sight: sight::Rules,
    pub retro: bool,
    pub fullscreen: bool,
    pub vsync: bool,
    pub show_hud: bool,
    pub rfd_keyboard_first: bool,
    pub show_trial_timer: bool,
    pub sharp_text: bool,
    pub bleeding_details: bool,
    pub subtitle_language: Option<tenchu_assets::script::Language>,
    pub rfd_bodies: [String; 2],
    pub rfd_movesets: [usize; 2],
    pub rfd_styles: [String; 2],
    pub kurenai_styles: [String; 2],
    pub rfd_weapons: [usize; 2],
    pub rfd_voices: [usize; 2],
    pub rfd_extra_voices: bool,
    pub rfd_subtitles: tenchu_assets::darkness::events::Subtitles,
    pub english_shuriken: bool,
    pub volume: u16,
    pub burning_sound: tenchu_core::audio::BurningSound,
    pub vibration: Vibration,
    pub navigation: Navigation,
    #[serde(skip_serializing_if = "library::Profiles::empty")]
    pub graphics_profiles: library::Profiles,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub visual_preset: String,
    pub graphics: Graphics,
    pub rfd_fast_loading: bool,
    pub rfd_widescreen: bool,
    pub kurenai_mouse_camera: bool,
    pub kurenai_widescreen: bool,
    pub kurenai_split: KurenaiSplit,
    pub kurenai_partner_marker: bool,
    pub kurenai_menu_guide: bool,
    pub kurenai_english_menus: bool,
    pub kurenai_english_subtitles: bool,
    pub kurenai_imported_bodies: [String; 2],
    pub kurenai_bodies: [Option<u16>; 2],
    pub kurenai_weapons: [Option<u16>; 2],
    pub kurenai_voices: [tenchu_assets::kurenai::player::Hero; 2],
    pub kurenai_all_areas: bool,
    pub kurenai_multi_target_attacks: bool,
    pub kurenai_independent_attacks: bool,
    pub kurenai_quick_shuriken_dodge: bool,
    pub kurenai_strict_corpse_sight: bool,
    pub kurenai_bleeding: tenchu_core::game::bleeding::Settings,
    pub kurenai_damage_escalation: tenchu_core::ai::escalation::Settings,
    pub kurenai_attack_assist: bool,
    pub kurenai_hud_size: u16,
    pub rfd_all_areas: bool,
    pub rfd_unlock_multiplayer: bool,
    pub cutscene_speed: u16,
    pub fast_preset_cutscenes: bool,
    pub rewind_seconds: u16,
    pub rewind_speed: u16,
    pub player_model: String,
    pub model_moveset: bool,
    pub model_transitions: bool,
    pub model_stealth_kills: bool,
    pub mix_stealth_kills: bool,
    pub moveset_model: String,
    pub mixed_styles: Vec<mix::Preset>,
    pub combat_styles: [Option<String>; 3],
    pub weapon_model: String,
    pub voice_model: String,
    pub alternate_death_chance: u16,
    pub death_source: crate::visuals::death::Source,
    pub death_excluded: crate::visuals::death::catalog::Exclusions,
    pub model_moveset_options: tenchu_core::game::moveset::Options,
    pub model_directory: String,
    pub frontend: crate::frontend::Preferences,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            taizen: Default::default(),
            pinned_settings: Default::default(),
            network_name: "Ninja".into(),
            experiment: Default::default(),
            enemy_replacements: Default::default(),
            check_for_updates: true,
            ask_which_game: false,
            touch: Default::default(),
            show_fps: false,
            show_performance: false,
            pause_on_defocus: true,
            pause_in_menu: true,
            music_while_paused: false,
            circle_confirm: false,
            triangle_cancel: false,
            mission_hints: false,
            t1_menu: Default::default(),
            t2_game_over: true,
            wait_after_death: false,
            live_death_scene: false,
            keep_enemies_active: false,
            independent_attacks: false,
            quick_shuriken_dodge: false,
            strict_corpse_sight: false,
            rfd_strict_corpse_sight: false,
            rfd_attack_assist: false,
            rfd_multi_target_attacks: false,
            rfd_independent_attacks: false,
            rfd_quick_shuriken_dodge: false,
            rfd_behavior: Default::default(),
            rfd_reinforcement_limit: 0,
            rfd_reinforcement_call: Default::default(),
            rfd_damage_escalation: Default::default(),
            guard_controls: false,
            guard_draw: false,
            unarmed_guard: false,
            circle_action: Default::default(),
            walking: Walking::default(),
            rfd_walking: Walking::default(),
            kurenai_walking: Walking::default(),
            kurenai_actions: Default::default(),
            kurenai_reinforcement_limit: 0,
            kurenai_reinforcement_call: Default::default(),
            kurenai_behavior: Default::default(),
            rfd_back_special: false,
            rfd_camera_relative: false,
            rfd_align_aim: true,
            rfd_circle_action: Default::default(),
            rfd_guard_controls: false,
            rfd_guard_draw: false,
            rfd_unarmed_guard: true,
            sheathing: Default::default(),
            prefer_t2_fists: true,
            hero_unarmed_styles: [None; 3],
            bleeding: Default::default(),
            rfd_sheathing: Default::default(),
            rfd_executions: Default::default(),
            rfd_execution_animations: 0,
            rfd_dismemberment: Default::default(),
            rfd_bleeding: Default::default(),
            dismemberment: Default::default(),
            native_stealth_heads: [0; 4],
            native_blade_heads: [0; 5],
            rfd_death_chance: 0,
            rfd_stealth_heads: RFD_STEALTH_HEADS,
            native_stealth_terrain: false,
            damage_escalation: Default::default(),
            multi_target_attacks: false,
            full_enemy_melee_damage: false,
            back_special: false,
            stealth_choice: Default::default(),
            corpse_dragging: false,
            enemy_executions: Default::default(),
            attack_assist: false,
            behavior_profiles: Default::default(),
            reinforcement_limit: 0,
            reinforcement_call: Default::default(),
            sight_percent: 100,
            environment_sight: Default::default(),
            retro: false,
            fullscreen: false,
            vsync: true,
            show_hud: true,
            rfd_keyboard_first: false,
            show_trial_timer: true,
            sharp_text: false,
            bleeding_details: false,
            subtitle_language: None,
            rfd_bodies: Default::default(),
            rfd_movesets: [0; 2],
            rfd_styles: Default::default(),
            kurenai_styles: Default::default(),
            rfd_weapons: [0; 2],
            rfd_voices: [0; 2],
            rfd_extra_voices: true,
            rfd_subtitles: Default::default(),
            english_shuriken: false,
            volume: 100,
            burning_sound: Default::default(),
            vibration: Vibration::default(),
            navigation: Navigation::default(),
            graphics_profiles: Default::default(),
            visual_preset: String::new(),
            graphics: Graphics::default(),
            rfd_fast_loading: true,
            rfd_widescreen: false,
            kurenai_mouse_camera: false,
            kurenai_widescreen: false,
            kurenai_split: KurenaiSplit::default(),
            kurenai_partner_marker: true,
            kurenai_menu_guide: false,
            kurenai_english_menus: false,
            kurenai_english_subtitles: false,
            kurenai_imported_bodies: Default::default(),
            kurenai_bodies: [None; 2],
            kurenai_weapons: [None; 2],
            kurenai_voices: [
                tenchu_assets::kurenai::player::Hero::Rin,
                tenchu_assets::kurenai::player::Hero::Ayame,
            ],
            kurenai_all_areas: false,
            kurenai_multi_target_attacks: false,
            kurenai_independent_attacks: false,
            kurenai_quick_shuriken_dodge: false,
            kurenai_strict_corpse_sight: false,
            kurenai_bleeding: Default::default(),
            kurenai_damage_escalation: Default::default(),
            kurenai_attack_assist: false,
            kurenai_hud_size: 100,
            rfd_all_areas: false,
            rfd_unlock_multiplayer: false,
            cutscene_speed: 1,
            fast_preset_cutscenes: false,
            rewind_seconds: 0,
            rewind_speed: 200,
            player_model: String::new(),
            model_moveset: false,
            model_transitions: false,
            model_stealth_kills: false,
            mix_stealth_kills: false,
            moveset_model: String::new(),
            mixed_styles: Vec::new(),
            combat_styles: Default::default(),
            weapon_model: String::new(),
            voice_model: String::new(),
            alternate_death_chance: 0,
            death_source: Default::default(),
            death_excluded: Default::default(),
            model_moveset_options: Default::default(),
            model_directory: String::new(),
            frontend: crate::frontend::Preferences::default(),
        }
    }
}

impl Settings {
    pub(crate) fn kurenai_model(&self, hero: usize) -> String {
        self.kurenai_bodies[hero].map_or_else(
            || self.kurenai_imported_bodies[hero].clone(),
            |id| format!("pack:kurenai/{id}"),
        )
    }

    pub(crate) fn style_id(&self) -> Option<&str> {
        self.model_moveset
            .then_some(if self.moveset_model.is_empty() {
                &self.player_model
            } else {
                &self.moveset_model
            })
    }

    pub fn restore_gameplay(&mut self, saved: &Self, game: &tenchu_core::game::Game) {
        self.restore_playback_preferences(saved);
        self.restore_simulation(saved, game);
    }

    pub(crate) fn restore_playback_preferences(&mut self, saved: &Self) {
        self.prefer_t2_fists = saved.prefer_t2_fists;
        self.hero_unarmed_styles = saved.hero_unarmed_styles;
        self.wait_after_death = saved.wait_after_death;
        self.live_death_scene = saved.live_death_scene;
        self.navigation.clone_from(&saved.navigation);
        self.cutscene_speed = saved.cutscene_speed;
        self.environment_sight = saved.environment_sight;
        self.player_model.clone_from(&saved.player_model);
        self.model_moveset = saved.model_moveset;
        self.model_transitions = saved.model_transitions;
        self.model_stealth_kills = saved.model_stealth_kills;
        self.mix_stealth_kills = saved.mix_stealth_kills;
        self.stealth_choice = saved.stealth_choice;
        self.moveset_model.clone_from(&saved.moveset_model);
        self.mixed_styles.clone_from(&saved.mixed_styles);
        self.combat_styles.clone_from(&saved.combat_styles);
        self.weapon_model.clone_from(&saved.weapon_model);
        self.voice_model.clone_from(&saved.voice_model);
        self.model_moveset_options = saved.model_moveset_options;
    }

    fn restore_simulation(&mut self, saved: &Self, game: &tenchu_core::game::Game) {
        self.keep_enemies_active = game.roster.keep_all_active;
        self.reinforcement_limit = game.roster.reinforcement_limit.unwrap_or(0) as u16;
        self.reinforcement_call = game.roster.reinforcement_call;
        self.independent_attacks = game.intelligence.independent_attacks;
        self.quick_shuriken_dodge = game.intelligence.quick_shuriken_dodge;
        self.strict_corpse_sight = game.intelligence.strict_corpse_sight;
        self.guard_controls = game.intelligence.guard_controls;
        self.guard_draw = game.intelligence.guard_draw;
        self.unarmed_guard = game.intelligence.unarmed_guard;
        self.circle_action = game.intelligence.circle_action;
        self.sheathing = game.player().sheathing.as_ref().map_or_else(
            || tenchu_core::game::sheathing::Settings {
                enabled: false,
                ..saved.sheathing
            },
            |s| s.settings,
        );
        self.sheathing.unarmed_style = saved.sheathing.unarmed_style;
        self.bleeding = game.player().bleeding.as_ref().map_or(
            tenchu_core::game::bleeding::Settings {
                enabled: false,
                ..saved.bleeding
            },
            |s| s.settings,
        );
        self.dismemberment = game.combat.dismemberment;
        self.walking = saved.walking;
        self.walking.enabled = game.walking.is_some();
        self.damage_escalation = game.intelligence.damage_escalation;
        self.multi_target_attacks = game.combat.multi_target;
        self.full_enemy_melee_damage = game.combat.full_enemy_melee_damage;
        self.back_special = game.combat.back_special;
        self.corpse_dragging = game.combat.dragging.enabled;
        self.enemy_executions = game.combat.executions.settings;
        self.attack_assist = game.combat.attack_assist;
        self.behavior_profiles = game.intelligence.profiles;
        self.sight_percent = game.intelligence.sight_percent;
    }

    pub(crate) fn validate(&mut self) {
        for s in [&mut self.enemy_executions, &mut self.rfd_executions] {
            s.chance = s.chance.min(100);
            s.decapitation = s.decapitation.min(100);
            s.range_percent = s.range_percent.clamp(25, 500);
        }
        if self.rfd_execution_animations >= RFD_EXECUTIONS.len() {
            self.rfd_execution_animations = 0;
        }
        self.bleeding.validate();
        self.rfd_dismemberment.validate();
        self.rfd_bleeding.validate();
        self.rfd_sheathing.validate();
        self.dismemberment.validate();
        self.native_stealth_heads = self.native_stealth_heads.map(|chance| chance.min(100));
        self.native_blade_heads = self.native_blade_heads.map(|chance| chance.min(100));
        for id in &mut self.rfd_movesets {
            if *id > FIGHTERS.len() {
                *id = 0;
            }
        }
        for id in &mut self.rfd_weapons {
            if *id >= tenchu_assets::darkness::characters::WEAPON_CHOICES {
                *id = 0;
            }
        }
        for id in &mut self.rfd_voices {
            if *id >= tenchu_assets::darkness::sounds::bank_count(true) {
                *id = 0;
            }
        }
        self.rfd_death_chance = self.rfd_death_chance.min(100);
        self.rfd_stealth_heads = self.rfd_stealth_heads.map(|chance| chance.min(100));
        self.walking.validate();
        self.rfd_walking.validate();
        self.kurenai_walking.validate();
        self.kurenai_actions.sheathing.controls.validate();
        self.sheathing.validate();
        self.rewind_seconds = self.rewind_seconds.min(30);
        self.rewind_speed = self.rewind_speed.clamp(25, 800);
        self.alternate_death_chance = self.alternate_death_chance.min(100);
        self.volume = self.volume.min(100);
        self.burning_sound.volume = self.burning_sound.volume.min(100);
        self.burning_sound.range = self.burning_sound.range.clamp(500, 30000);
        self.vibration.validate();
        self.navigation.validate();
        self.sight_percent = self.sight_percent.min(400);
        self.environment_sight.validate();
        self.damage_escalation.validate();
        self.rfd_damage_escalation.validate();
        self.kurenai_bleeding.validate();
        self.kurenai_damage_escalation.validate();
        self.rfd_reinforcement_limit = self
            .rfd_reinforcement_limit
            .min(tenchu_assets::darkness::layout::ACTOR_SLOTS);
        self.rfd_reinforcement_call.count = self
            .rfd_reinforcement_call
            .count
            .min(tenchu_core::roster::ReinforcementCall::MAX_COUNT);
        self.kurenai_reinforcement_limit = self
            .kurenai_reinforcement_limit
            .min(tenchu_kurenai::enemy::REINFORCEMENT_LIMIT);
        self.kurenai_reinforcement_call.count = self
            .kurenai_reinforcement_call
            .count
            .min(tenchu_core::roster::ReinforcementCall::MAX_COUNT);
        self.reinforcement_limit = self.reinforcement_limit.min(1000);
        self.reinforcement_call.count = self
            .reinforcement_call
            .count
            .min(tenchu_core::roster::ReinforcementCall::MAX_COUNT);
        if ![0, 1, 2, 4, 8, 16].contains(&self.cutscene_speed) {
            self.cutscene_speed = 1;
        }
        self.validate_kurenai_view();
        self.graphics.validate();
    }

    pub(crate) fn validate_kurenai_view(&mut self) {
        self.kurenai_hud_size = self.kurenai_hud_size.clamp(75, 125);
        for (models, choices) in [
            (&mut self.kurenai_bodies, menu::KURENAI_BODIES.as_slice()),
            (&mut self.kurenai_weapons, menu::KURENAI_WEAPONS.as_slice()),
        ] {
            for model in models {
                if !choices.iter().any(|(id, _)| id == model) {
                    *model = None;
                }
            }
        }
    }

    pub(crate) fn rfd_style(&self, slot: usize) -> &str {
        if self.rfd_styles[slot].is_empty() {
            rfd_movesets()
                .nth(self.rfd_movesets[slot])
                .unwrap_or("Original")
        } else {
            &self.rfd_styles[slot]
        }
    }

    pub fn rendering(&self) -> std::borrow::Cow<'_, Self> {
        if !self.retro {
            return std::borrow::Cow::Borrowed(self);
        }
        let mut original = self.clone();
        original.retro = false;
        original.graphics = Graphics {
            asset_pack: false,
            ..Default::default()
        };
        original.sharp_text = false;
        original.kurenai_widescreen = false;
        original.kurenai_all_areas = false;
        original.kurenai_hud_size = 100;
        original.kurenai_imported_bodies = Default::default();
        original.kurenai_bodies = [None; 2];
        original.kurenai_weapons = [None; 2];
        original.player_model.clear();
        original.rfd_bodies = Default::default();
        original.rfd_weapons = [0; 2];
        original.alternate_death_chance = 0;
        std::borrow::Cow::Owned(original)
    }

    pub fn apply_activation(&self, roster: &mut tenchu_core::roster::Roster) {
        roster.keep_all_active = self.keep_enemies_active;
        roster.reinforcement_limit =
            (self.reinforcement_limit != 0).then_some(usize::from(self.reinforcement_limit));
        roster.reinforcement_call = self.reinforcement_call;
    }

    pub fn set_visual_preset(&mut self, index: u16) {
        self.retro = false;
        self.visual_preset.clear();
        self.graphics.set_preset(index);
        self.sharp_text = presets::sharp_text(index);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    #[cfg(test)]
    #[serde(skip)]
    pub(crate) rendering: Rendering,
    pub blood: Blood,
    pub weapon_reflections: u16,
    pub shop_lighting: bool,
    pub sky: Sky,
    pub weather: Weather,
    pub water: Water,
    pub models: Models,
    pub motion: Motion,
    pub effects: Effects,
    pub interpolation: bool,
    pub hide_cinematic_bars: bool,
    pub recover_eyes: bool,
    pub stealth_camera: bool,
    pub stealth_blur: bool,
    pub wall_overlap: bool,
    pub hud_art: crate::tenchu1::HudArt,
    pub fog: bool,
    pub fog_distance: u16,
    // Older profiles, including Modern presets, only stored the fog switch.
    #[serde(default)]
    pub kurenai_stage_blur: Option<bool>,
    pub kurenai_compact_flames: bool,
    pub distant_doors: bool,
    pub textures: bool,
    pub shading: bool,
    pub exposure: u16,
    pub bilinear: bool,
    pub mipmaps: bool,
    pub anisotropy: u16,
    pub magnification: u16,
    pub surface_detail: u16,
    pub surface_strength: u16,
    pub asset_pack: bool,
    pub upscale: u16,
    pub smooth_models: bool,
    pub model_detail: u16,
    pub samples: u32,
    pub render_height: u16,
    pub lighting: Lighting,
    pub blob_shadows: bool,
    pub rfd_stencil_shadows: bool,
    // Earlier profiles used lighting.shadows for both sky and PS2 shadows.
    #[serde(default)]
    pub kurenai_character_shadows: Option<bool>,
    pub post: Post,
}

impl Default for Graphics {
    fn default() -> Self {
        Self {
            #[cfg(test)]
            rendering: Rendering::default(),
            blood: Blood::default(),
            weapon_reflections: 0,
            shop_lighting: false,
            sky: Sky::default(),
            weather: Weather::default(),
            water: Water::default(),
            models: Models::default(),
            motion: Motion::default(),
            effects: Effects::default(),
            interpolation: false,
            hide_cinematic_bars: false,
            recover_eyes: false,
            stealth_camera: false,
            stealth_blur: true,
            wall_overlap: true,
            hud_art: Default::default(),
            fog: true,
            fog_distance: 100,
            kurenai_stage_blur: Some(true),
            kurenai_compact_flames: false,
            distant_doors: true,
            textures: true,
            shading: true,
            exposure: 100,
            bilinear: false,
            mipmaps: false,
            anisotropy: 1,
            magnification: 0,
            surface_detail: 0,
            surface_strength: 50,
            asset_pack: true,
            upscale: 1,
            smooth_models: false,
            model_detail: 0,
            samples: 1,
            render_height: 0,
            lighting: Lighting::default(),
            blob_shadows: true,
            rfd_stencil_shadows: true,
            kurenai_character_shadows: Some(true),
            post: Post::default(),
        }
    }
}

pub const RENDER_HEIGHTS: [u16; 10] = [0, 360, 480, 540, 720, 900, 1080, 1440, 1800, 2160];

pub fn resolution_label(height: u16) -> String {
    if height == 0 {
        "Native".into()
    } else {
        format!("{height}p")
    }
}

impl Graphics {
    pub(crate) fn render_size(&self, [width, height]: [u32; 2], limit: u32) -> [u32; 2] {
        if self.render_height == 0 || width == 0 || height == 0 {
            return [width, height];
        }
        let h = u32::from(self.render_height).min(limit);
        let w = (width * h + height / 2) / height;
        if w > limit {
            [limit, ((height * limit + width / 2) / width).max(1)]
        } else {
            [w.max(1), h]
        }
    }

    pub(crate) fn stage_blur(&self) -> bool {
        self.kurenai_stage_blur.unwrap_or(self.fog)
    }

    pub(crate) fn kurenai_shadows(&self) -> bool {
        self.kurenai_character_shadows
            .unwrap_or(self.lighting.shadows)
    }

    pub(crate) fn rendering(&self) -> Rendering {
        // Tests retain the old paths for image comparisons; saved settings cannot disable these.
        #[cfg(test)]
        return self.rendering;
        #[cfg(not(test))]
        Rendering::default()
    }

    pub(crate) fn validate(&mut self) {
        self.fog_distance = self.fog_distance.clamp(25, 400);
        self.exposure = self.exposure.clamp(25, 300);
        if ![1, 2, 4, 8, 16].contains(&self.anisotropy) {
            self.anisotropy = 1;
        }
        if !RENDER_HEIGHTS.contains(&self.render_height) {
            self.render_height = 0;
        }
        if ![1, 2, 4].contains(&self.upscale) {
            self.upscale = 1;
        }
        self.model_detail = self.model_detail.min(2);
        self.magnification = self.magnification.min(3);
        self.surface_detail = self.surface_detail.min(2);
        self.surface_strength = self.surface_strength.min(100);
        self.post.validate();
        self.blood.validate();
        self.weapon_reflections = self.weapon_reflections.min(200);
        self.sky.validate();
        self.weather.validate();
        self.water.validate();
        self.models.validate();
        self.motion.validate();
        self.effects.validate();
        if ![1, 2, 4, 8, 16].contains(&self.samples) {
            self.samples = 1;
        }
        self.lighting.validate();
        self.kurenai_character_shadows
            .get_or_insert(self.lighting.shadows);
        self.kurenai_stage_blur.get_or_insert(self.fog);
    }

    pub fn animated_presentation(&self) -> bool {
        self.interpolation
            || self.sky.enabled && self.sky.speed != 0
            || (self.weather.mode.precipitates() || self.weather.mode == WeatherMode::Random)
                && self.weather.amount != 0
            || self.water.enabled && self.water.flow != 0
            || self.motion.actors()
            || self.motion.wind != 0
            || self.effects.active()
    }

    pub fn filtering(&self) -> u16 {
        if self.mipmaps {
            2 + self.anisotropy.ilog2() as u16
        } else {
            u16::from(self.bilinear)
        }
    }

    pub fn set_filtering(&mut self, level: u16) {
        self.bilinear = level != 0;
        self.mipmaps = level >= 2;
        self.anisotropy = 1 << level.saturating_sub(2).min(4);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lighting {
    pub enabled: bool,
    pub shadows: bool,
    pub fires: bool,
    pub radius: u16,
    pub intensity: u16,
    pub ambient: u16,
    pub resolution: u32,
    pub count: u16,
    pub shadow_count: u16,
    pub lamps: bool,
    pub markers: bool,
    pub softness: u16,
    pub source_size: u16,
    pub flame_motion: u16,
    pub heat_shimmer: u16,
    pub sky_tint: u16,
    pub directional: Directional,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            enabled: false,
            shadows: true,
            fires: true,
            radius: 12,
            intensity: 150,
            ambient: 60,
            resolution: 512,
            count: 2,
            shadow_count: 2,
            lamps: true,
            markers: false,
            softness: 0,
            source_size: 100,
            flame_motion: 0,
            heat_shimmer: 0,
            sky_tint: 0,
            directional: Directional::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Directional {
    pub intensity: u16,
    pub color: u16,
    pub azimuth: u16,
    pub elevation: u16,
    pub radius: u16,
    pub resolution: u32,
}

impl Default for Directional {
    fn default() -> Self {
        Self {
            intensity: 0,
            color: 1,
            azimuth: 315,
            elevation: 45,
            radius: 30,
            resolution: 2048,
        }
    }
}

impl Lighting {
    /// Six depth faces per point. At most 192 MiB, or 104 MiB on GL
    /// including its readable copy and one padding layer per array.
    pub(crate) fn kurenai_shadow_resolution(&self, gl: bool) -> u32 {
        let limit = if self.shadow_count <= 2 { 2048 } else { 1024 };
        self.resolution.min(if gl { limit / 2 } else { limit })
    }

    fn validate(&mut self) {
        self.radius = self.radius.clamp(2, 50);
        self.intensity = self.intensity.min(400);
        self.ambient = self.ambient.min(100);
        self.softness = self.softness.min(8);
        self.source_size = self.source_size.min(400);
        self.flame_motion = self.flame_motion.min(100);
        self.heat_shimmer = self.heat_shimmer.min(100);
        self.sky_tint = self.sky_tint.min(100);
        self.directional.validate();
        self.count = self.count.min(crate::lighting::MAX_LIGHTS as u16);
        self.shadow_count = self
            .shadow_count
            .min(crate::lighting::MAX_SHADOW_LIGHTS as u16);
        if ![256, 512, 1024, 2048].contains(&self.resolution) {
            self.resolution = 512;
        }
    }
}

impl Directional {
    fn validate(&mut self) {
        self.intensity = self.intensity.min(200);
        self.color = self.color.min(2);
        self.azimuth %= 360;
        self.elevation = self.elevation.clamp(10, 85);
        self.radius = self.radius.clamp(10, 60);
        if ![512, 1024, 2048, 4096].contains(&self.resolution) {
            self.resolution = 2048;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn retro_is_a_rendering_view_and_restores_all_preferences() {
        let mut settings = Settings {
            keep_enemies_active: true,
            full_enemy_melee_damage: true,
            back_special: true,
            corpse_dragging: true,
            native_stealth_heads: [17, 34, 51, 68],
            native_blade_heads: [10, 20, 30, 40, 50],
            rfd_strict_corpse_sight: true,
            rfd_attack_assist: true,
            rfd_multi_target_attacks: true,
            rfd_independent_attacks: true,
            rfd_quick_shuriken_dodge: true,
            rfd_stealth_heads: [0, 10, 20, 30, 40, 100],
            rfd_walking: Walking {
                enabled: true,
                threshold: 75,
            },
            native_stealth_terrain: true,
            sight_percent: 125,
            cutscene_speed: 4,
            subtitle_language: Some(tenchu_assets::script::Language::English),
            volume: 25,
            player_model: "pack:custom".into(),
            model_moveset: true,
            moveset_model: "disc:135".into(),
            sheathing: tenchu_core::game::sheathing::Settings {
                enabled: true,
                unarmed: true,
                unarmed_style: tenchu_core::game::sheathing::UnarmedStyle::WangXiaohai,
                ..Default::default()
            },
            hero_unarmed_styles: [
                Some(tenchu_core::game::sheathing::UnarmedStyle::Tatsumaru),
                Some(tenchu_core::game::sheathing::UnarmedStyle::Onikage),
                None,
            ],
            alternate_death_chance: 50,
            model_moveset_options: tenchu_core::game::moveset::Options {
                player_movement: true,
                no_idle_taunts: true,
            },
            ..Default::default()
        };
        settings.set_visual_preset(presets::MODERN_HIGH);
        settings.graphics.weather.mode = WeatherMode::Snow;
        let selected = settings.clone();
        settings.retro = true;
        let original = settings.rendering();
        assert_eq!(
            original.graphics,
            Graphics {
                asset_pack: false,
                ..Default::default()
            }
        );
        assert_eq!(original.sight_percent, 125);
        assert!(original.keep_enemies_active);
        assert_eq!(original.cutscene_speed, 4);
        assert_eq!(original.subtitle_language, selected.subtitle_language);
        assert_eq!(original.volume, 25);
        assert!(original.player_model.is_empty());
        assert_eq!(original.moveset_model, settings.moveset_model);
        assert_eq!(original.sheathing, selected.sheathing);
        assert!(original.full_enemy_melee_damage);
        assert!(original.back_special);
        assert!(original.corpse_dragging);
        assert_eq!(original.native_stealth_heads, selected.native_stealth_heads);
        assert_eq!(original.native_blade_heads, selected.native_blade_heads);
        assert_eq!(original.rfd_stealth_heads, selected.rfd_stealth_heads);
        assert!(original.rfd_strict_corpse_sight);
        assert!(original.rfd_attack_assist);
        assert!(original.rfd_multi_target_attacks);
        assert!(original.rfd_independent_attacks && original.rfd_quick_shuriken_dodge);
        assert_eq!(original.rfd_walking, selected.rfd_walking);
        assert_eq!(
            original.native_stealth_terrain,
            selected.native_stealth_terrain
        );
        assert_eq!(original.hero_unarmed_styles, selected.hero_unarmed_styles);
        assert_eq!(original.alternate_death_chance, 0);
        assert_eq!(
            original.model_moveset_options,
            settings.model_moveset_options
        );
        let stored = serde_json::to_vec(&settings).unwrap();
        settings = serde_json::from_slice(&stored).unwrap();
        assert_eq!(settings.sheathing, selected.sheathing);
        assert!(settings.full_enemy_melee_damage);
        assert!(settings.back_special);
        assert!(settings.corpse_dragging);
        assert_eq!(settings.native_stealth_heads, selected.native_stealth_heads);
        assert_eq!(settings.native_blade_heads, selected.native_blade_heads);
        assert_eq!(settings.rfd_stealth_heads, selected.rfd_stealth_heads);
        assert!(settings.rfd_strict_corpse_sight);
        assert!(settings.rfd_attack_assist);
        assert!(settings.rfd_multi_target_attacks);
        assert!(settings.rfd_independent_attacks && settings.rfd_quick_shuriken_dodge);
        assert_eq!(settings.rfd_walking, selected.rfd_walking);
        assert_eq!(
            settings.native_stealth_terrain,
            selected.native_stealth_terrain
        );
        assert_eq!(settings.hero_unarmed_styles, selected.hero_unarmed_styles);
        settings.retro = false;
        assert_eq!(settings, selected);
        assert!(matches!(
            settings.rendering(),
            std::borrow::Cow::Borrowed(_)
        ));
        settings.set_visual_preset(presets::MODERN_ULTRA);
        assert_eq!(settings.sheathing, selected.sheathing);
        assert!(settings.full_enemy_melee_damage);
        assert!(settings.back_special);
        assert!(settings.corpse_dragging);
        assert_eq!(settings.native_stealth_heads, selected.native_stealth_heads);
        assert_eq!(settings.native_blade_heads, selected.native_blade_heads);
        assert_eq!(
            settings.native_stealth_terrain,
            selected.native_stealth_terrain
        );
        assert_eq!(settings.hero_unarmed_styles, selected.hero_unarmed_styles);
        assert_eq!(settings.graphics.weather.mode, WeatherMode::Snow);
        assert_eq!(settings.sight_percent, 125);
        assert_eq!(settings.subtitle_language, selected.subtitle_language);
        assert!(menu::Item::SubtitleLanguage.reset_setting(&mut settings));
        assert_eq!(settings.subtitle_language, None);
        assert_eq!(settings.alternate_death_chance, 50);
        assert!(menu::Item::AlternateDeathChance.reset_setting(&mut settings));
        assert_eq!(settings.alternate_death_chance, 0);
    }

    #[test]
    fn settings_upgrade_and_atomic_replacement_do_not_touch_campaign_saves() {
        let root = std::env::temp_dir().join(format!("tenchu-settings-{}", std::process::id()));
        let store = Store {
            path: root.join("config/settings.json"),
        };
        let mut initial = Settings::default();
        initial.set_visual_preset(presets::MODERN_LOW);
        assert_eq!(store.load().unwrap(), initial);
        let settings = Settings {
            show_fps: true,
            pause_on_defocus: false,
            volume: 25,
            subtitle_language: Some(tenchu_assets::script::Language::Japanese),
            ..Settings::default()
        };
        store.write(&settings).unwrap();
        assert_eq!(store.load().unwrap(), settings);
        fs::write(&store.path, br#"{"show_fps":true,"volume":200,"future":1}"#).unwrap();
        let loaded = store.load().unwrap();
        assert!(loaded.show_fps && loaded.pause_on_defocus);
        assert_eq!(loaded.volume, 100);
        assert_eq!(loaded.subtitle_language, None);
        assert_eq!(loaded.graphics.lighting, Lighting::default());
        assert_eq!(loaded.reinforcement_call, Default::default());
        assert_eq!(loaded.native_stealth_heads, [0; 4]);
        assert_eq!(loaded.native_blade_heads, [0; 5]);
        assert_eq!(loaded.rfd_stealth_heads, RFD_STEALTH_HEADS);
        assert_eq!(loaded.rfd_walking, Walking::default());
        assert!(!loaded.native_stealth_terrain);
        fs::write(
            &store.path,
            br#"{"reinforcement_call":{"count":65535,"random":true},"native_stealth_heads":[0,1,100,65535],"rfd_stealth_heads":[5,7,10,100,101,65535],"rfd_walking":{"enabled":true,"threshold":65535}}"#,
        )
        .unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(
            loaded.reinforcement_call.count,
            tenchu_core::roster::ReinforcementCall::MAX_COUNT
        );
        assert!(loaded.reinforcement_call.random);
        assert_eq!(loaded.native_stealth_heads, [0, 1, 100, 100]);
        assert_eq!(loaded.rfd_stealth_heads, [5, 7, 10, 100, 100, 100]);
        assert_eq!(
            loaded.rfd_walking,
            Walking {
                enabled: true,
                threshold: 95
            }
        );
        fs::write(&store.path, br#"{"cutscene_speed":7,"graphics":{"lighting":{"enabled":true,"count":99,"radius":0,"intensity":65535,"ambient":200,"resolution":99999}}}"#).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.cutscene_speed, 1);
        assert_eq!(
            loaded.graphics.lighting,
            Lighting {
                enabled: true,
                count: crate::lighting::MAX_LIGHTS as u16,
                radius: 2,
                intensity: 400,
                ambient: 100,
                ..Lighting::default()
            }
        );
        fs::write(&store.path, br#"{"graphics":{"rendering":{"half_resolution_ao":false,"adaptive_shadows":false,"cached_blood":false,"quarter_resolution_shadows":false},"weather":{"mode":"Rain"}}}"#).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.graphics.rendering(), Rendering::default());
        assert_eq!(loaded.graphics.weather.mode, WeatherMode::Rain);
        store.write(&loaded).unwrap();
        let saved: serde_json::Value =
            serde_json::from_slice(&fs::read(&store.path).unwrap()).unwrap();
        assert!(saved["graphics"].get("rendering").is_none());
        fs::write(&store.path, b"{").unwrap();
        assert!(store.load().is_err());
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn drawing_height_follows_the_view_and_survives_quality_presets() {
    use menu::Item::RenderResolution;
    use runtime::Runtime;
    let mut s = Settings::default();
    for runtime in [
        Runtime::Gaisen,
        Runtime::Tenchu2,
        Runtime::Darkness,
        Runtime::Kurenai,
    ] {
        assert_eq!(runtime.unavailable(RenderResolution), None);
    }
    assert_eq!(s.graphics.render_size([1301, 745], 4096), [1301, 745]);
    assert!(RenderResolution.change_setting(&mut s, 1));
    s.set_visual_preset(presets::MODERN_HIGH);
    assert_eq!(s.graphics.preset(), presets::MODERN_HIGH);
    assert_eq!(s.graphics.render_size([1920, 1080], 4096), [640, 360]);
    assert_eq!(s.graphics.render_size([800, 600], 4096), [480, 360]);
    s.graphics.render_height = 2160;
    assert_eq!(s.graphics.render_size([3840, 1080], 4096), [4096, 1152]);
    s.retro = true;
    assert_eq!(
        s.rendering().graphics.render_size([800, 600], 4096),
        [800, 600]
    );
    assert!(RenderResolution.reset_setting(&mut s));
    assert_eq!(s.graphics.render_height, 0);
}
