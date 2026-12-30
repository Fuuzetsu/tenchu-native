//! Optional F1 guard roles. Resolve the shared assignment against the
//! original placement and feed decisions into Kurenai's own AI commands.
use super::{Enemy, Roster};
use crate::{
    Stage,
    math::wrap,
    mission::{GameMode, Mission},
    player::{Actor, Resources},
    save::mission_number,
    world::World,
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::{Result, kurenai::patrol::Placement};
use tenchu_core::ai::profiles::{Combat, Idle, Overrides, SHURIKEN_BUDGET};

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Profile {
    pub(super) call: super::reinforcements::Call,
    overrides: Overrides,
    pub(crate) remaining: u8,
    pub(crate) last_throw: Option<u32>,
    #[serde(skip)]
    pub(crate) request: Option<u32>,
}

impl Profile {
    pub(super) fn new(
        row: &Placement,
        actor: &crate::character::Character,
        m: &Mission,
    ) -> Option<Self> {
        if !matches!(
            m.mode,
            GameMode::Story | GameMode::AllMissions | GameMode::Direct
        ) || !(0..18).contains(&m.episode)
            || !(17..=39).contains(&row.guard_mode)
            || !(1000..5100).contains(&actor.category)
            || row.noise_group != 0
            || row
                .routes
                .iter()
                .flat_map(|r| r.commands.iter().take(r.declared))
                .any(|cmd| matches!(cmd.code, 7 | 14 | 25 | 28 | 29))
        {
            return None;
        }
        Some(Self {
            call: Default::default(),
            overrides: Overrides::default(),
            remaining: SHURIKEN_BUDGET,
            last_throw: None,
            request: None,
        })
    }
}

impl Enemy {
    pub(super) fn role(&self, m: &Mission) -> Option<(Combat, Idle)> {
        let settings = m.practice.behavior;
        if !settings.enabled
            || m.in_cutscene
            || m.game.cutscene_status & 1 != 0
            || m.game.event_active
            || m.game.flags & 4 != 0
        {
            return None;
        }
        let profile = self.state.profile.as_ref()?;
        let c = &self.unit.actor;
        if c.life < 1. || c.chase_exempt || self.state.retire_step.is_some() {
            return None;
        }
        if settings.progression
            && mission_number(m.episode as u8)
                < match m.difficulty {
                    0 => 6,
                    1 => 4,
                    _ => 2,
                }
        {
            return None;
        }
        Some((
            settings.assignment(
                self.state.placement,
                c.definition as i16,
                profile.overrides.combat,
            ),
            profile.overrides.idle.unwrap_or(settings.idle),
        ))
    }

    pub(super) fn idle_profile(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<bool> {
        let Some((_, idle)) = self.role(m) else {
            return Ok(false);
        };
        let c = &self.unit.actor;
        if idle == Idle::Original
            || c.flags & 0x8000 != 0
            || !matches!(c.action, 5..=7)
            || (c.action == 5 && c.step >= 5)
        {
            return Ok(false);
        }
        if idle == Idle::Patrol && c.flags & 0x40000 != 0 {
            return Ok(false);
        }
        if idle == Idle::TracePlayer {
            let d = c.position - player.actor.position;
            self.turn_toward(wrap(crate::math::atan2(d.x, d.z)), data.character(c).turn);
        }
        if !self.change_status(roster, data, stage, player, m)? {
            self.distraction(stage, m);
        }
        Ok(true)
    }

    pub(super) fn patrol_turn(&self, m: &Mission, turn: f32) -> f32 {
        if m.practice.behavior.quick_turns
            && matches!(self.role(m), Some((_, Idle::Patrol)))
            && self.state.patrol.wall_step == 0
        {
            let c = &self.unit.actor;
            let d = c.position - self.state.goal;
            let angle = wrap(crate::math::atan2(d.x, d.z) - c.rotation.y).abs();
            if angle > FRAC_PI_2 {
                return angle;
            }
        }
        turn
    }

    pub(super) fn profile_combat(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let Some((mut combat, _)) = self.role(m) else {
            return false;
        };
        let c = &self.unit.actor;
        if combat == Combat::Original
            || c.flags & 0x80000000 == 0
            || c.target != Some(player.actor.id)
            || !matches!(c.behavior_step, 0 | 1 | 10 | 12)
            || c.action != 1
            || c.step != 4
            || c.flags & 0x30000 != 0
        {
            return false;
        }
        let range = c.target_distance;
        let def = data.character(c);
        let attacking = player.actor.strike.active() || player.actor.action_flags & 0x10 != 0;
        let phase = m.total_count.wrapping_add(self.state.placement as u32 * 13) % 90;
        if combat == Combat::Watchman {
            if attacking || c.life < c.maximum_life / 3. {
                combat = Combat::Cautious;
            } else if m.practice.behavior.watchman_shuriken
                && (500.0..1500.).contains(&range)
                && def.actions[0x61]
                && def.motions[120].is_some()
                && def.motions[121].is_some()
                && let Some(profile) = self.state.profile.as_mut()
                && profile.remaining > 0
                && profile
                    .last_throw
                    .is_none_or(|tick| m.total_count.wrapping_sub(tick) >= 120)
            {
                profile.request = Some(m.total_count);
                self.state.buttons = 0x10;
                return true;
            } else if range > def.ranges[0] + 200. {
                combat = Combat::Reckless;
            } else {
                combat = Combat::Flanker;
            }
        }
        match combat {
            Combat::Coward => {
                if m.practice.reinforcement_call.count != 0 {
                    self.request_help(false);
                }
                self.unit.actor.behavior_step = 85;
                self.unit.actor.item_evasion_cooldown = 60;
                self.state.escape_step = 0;
                self.state.behavior_time = 50;
            }
            Combat::Cautious if attacking || phase >= 30 => {
                self.select_move(
                    roster,
                    stage,
                    if range < def.ranges[0] + 50. { 2 } else { 0 },
                    30,
                    m,
                    timer,
                );
            }
            Combat::Flanker if range <= def.ranges[0] + 100. && phase < 45 => {
                self.select_move(roster, stage, 3, 30, m, timer);
            }
            _ if range < def.kill_range
                && range < def.ranges[2]
                && (player.actor.position.y - c.stage_position.y).abs() < 220. =>
            {
                self.unit.actor.behavior_step = 40;
            }
            _ => return false,
        }
        true
    }
}

impl World {
    pub fn guard_behavior(&self, id: usize) -> Option<(Overrides, Option<Combat>)> {
        let enemy = self.roster.get(id.checked_sub(0x100)?)?;
        if enemy.unit.actor.life < 1. || enemy.state.retire_step.is_some() {
            return None;
        }
        let overrides = enemy.state.profile.as_ref()?.overrides;
        Some((overrides, enemy.role(&self.mission).map(|r| r.0)))
    }

    pub fn set_guard_behavior(&mut self, id: usize, overrides: Overrides) -> Result<()> {
        let profile = self
            .roster
            .by_id_mut(id)
            .filter(|e| e.unit.actor.life >= 1. && e.state.retire_step.is_none())
            .and_then(|e| e.state.profile.as_mut())
            .ok_or("Select a living patrol guard in a local mission.")?;
        profile.overrides = overrides;
        Ok(())
    }
}
