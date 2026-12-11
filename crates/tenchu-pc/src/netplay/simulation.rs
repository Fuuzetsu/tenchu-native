use crate::{settings::Settings, source::DiscSource};
use tenchu_assets::{Result, game::GameAssets};
use tenchu_core::game::Game;

/// Only simulation rules travel with the lobby. Device graphics, audio, camera
/// preferences and bindings stay local; debug edits and asset swaps are excluded.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Simulation {
    pub keep_enemies_active: bool,
    pub independent_attacks: bool,
    pub quick_shuriken_dodge: bool,
    pub strict_corpse_sight: bool,
    pub guard_controls: bool,
    pub guard_draw: bool,
    pub unarmed_guard: bool,
    pub circle_action: tenchu_core::input::CircleAction,
    pub walking: crate::settings::Walking,
    pub sheathing: tenchu_core::game::sheathing::Settings,
    pub bleeding: tenchu_core::game::bleeding::Settings,
    pub dismemberment: tenchu_core::game::dismemberment::Settings,
    pub damage_escalation: tenchu_core::ai::escalation::Settings,
    pub multi_target_attacks: bool,
    pub full_enemy_melee_damage: bool,
    pub back_special: bool,
    pub corpse_dragging: bool,
    pub enemy_executions: tenchu_core::game::executions::Settings,
    pub attack_assist: bool,
    pub behavior_profiles: tenchu_core::ai::profiles::Settings,
    pub reinforcement_limit: u16,
    pub reinforcement_call: tenchu_core::roster::ReinforcementCall,
    pub sight_percent: u16,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::from_settings(&Settings::default(), 0)
    }
}

impl Simulation {
    pub fn from_settings(s: &Settings, hero: usize) -> Self {
        Self {
            keep_enemies_active: s.keep_enemies_active,
            independent_attacks: s.independent_attacks,
            quick_shuriken_dodge: s.quick_shuriken_dodge,
            strict_corpse_sight: s.strict_corpse_sight,
            guard_controls: s.guard_controls,
            guard_draw: s.guard_draw,
            unarmed_guard: s.unarmed_guard,
            circle_action: s.circle_action,
            walking: s.walking,
            sheathing: s.sheathing_for(hero),
            bleeding: s.bleeding,
            dismemberment: s.dismemberment,
            damage_escalation: s.damage_escalation,
            multi_target_attacks: s.multi_target_attacks,
            full_enemy_melee_damage: s.full_enemy_melee_damage,
            back_special: s.back_special,
            corpse_dragging: s.corpse_dragging,
            enemy_executions: s.enemy_executions,
            attack_assist: s.attack_assist,
            behavior_profiles: s.behavior_profiles,
            reinforcement_limit: s.reinforcement_limit,
            reinforcement_call: s.reinforcement_call,
            sight_percent: s.sight_percent,
        }
    }

    pub fn validate(&self) -> Result<()> {
        let mut walking = self.walking;
        walking.validate();
        let mut sheathing = self.sheathing;
        sheathing.validate();
        let mut bleeding = self.bleeding;
        bleeding.validate();
        let mut dismemberment = self.dismemberment;
        dismemberment.validate();
        let mut escalation = self.damage_escalation;
        escalation.validate();
        if walking != self.walking
            || sheathing != self.sheathing
            || bleeding != self.bleeding
            || dismemberment != self.dismemberment
            || escalation != self.damage_escalation
            || self.sight_percent > 400
            || self.reinforcement_limit > 1000
            || self.reinforcement_call.count > tenchu_core::roster::ReinforcementCall::MAX_COUNT
            || self.enemy_executions.chance > 100
            || self.enemy_executions.decapitation > 100
            || !(25..=500).contains(&self.enemy_executions.range_percent)
        {
            return Err("Invalid shared gameplay rules".into());
        }
        if self.sheathing.enabled
            && self.sheathing.unarmed
            && self.sheathing.unarmed_style.tenchu2_kind().is_some()
        {
            return Err("Network rooms support Gaisen unarmed styles; imported T2 styles require shared asset support".into());
        }
        Ok(())
    }

    pub fn apply(&self, game: &mut Game, assets: &GameAssets<DiscSource>) -> Result<()> {
        self.validate()?;
        game.roster.keep_all_active = self.keep_enemies_active;
        game.roster.reinforcement_limit =
            (self.reinforcement_limit != 0).then_some(usize::from(self.reinforcement_limit));
        game.roster.reinforcement_call = self.reinforcement_call;
        game.intelligence.sight_percent = self.sight_percent;
        game.intelligence.independent_attacks = self.independent_attacks;
        game.intelligence.quick_shuriken_dodge = self.quick_shuriken_dodge;
        game.intelligence.strict_corpse_sight = self.strict_corpse_sight;
        game.intelligence.guard_controls = self.guard_controls;
        game.intelligence.guard_draw = self.guard_draw;
        game.intelligence.unarmed_guard = self.unarmed_guard;
        game.intelligence.circle_action = self.circle_action;
        crate::walking::configure(game, assets, self.walking.enabled)?;
        crate::sheathing::configure(game, assets, self.sheathing)?;
        game.set_bleeding(self.bleeding);
        game.combat.dismemberment = self.dismemberment;
        game.set_damage_escalation(self.damage_escalation);
        game.combat.multi_target = self.multi_target_attacks;
        game.combat.full_enemy_melee_damage = self.full_enemy_melee_damage;
        game.combat.back_special = self.back_special;
        game.combat.dragging.configure(self.corpse_dragging);
        game.combat.attack_assist = self.attack_assist;
        game.set_behavior_profiles(self.behavior_profiles);
        crate::enemy_executions::restore(game, assets, self.enemy_executions)?;
        Ok(())
    }
}
