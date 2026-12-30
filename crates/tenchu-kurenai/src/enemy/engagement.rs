use super::{Enemy, Roster};
use crate::{
    mission::Mission,
    player::{Actor, Resources},
};
use tenchu_assets::Result;

impl Enemy {
    fn unavailable(&self) -> bool {
        let c = &self.unit.actor;
        c.life < 1. || c.flags & 0x4000 != 0 || c.target_distance < 0.
    }

    pub fn claim_chase(&self, roster: &mut Roster, m: &mut Mission) -> bool {
        let c = &self.unit.actor;
        if c.chase_exempt {
            return true;
        }
        let slots = &mut m.master.combat_slots;
        let own = c.id - 0x100;
        if slots.iter().flatten().any(|&i| {
            i == own
                || roster
                    .get(i)
                    .is_some_and(|e| e.state.placement == self.state.placement)
        }) {
            return true;
        }
        let mut candidate = own;
        let mut distance = c.target_distance;
        for slot in slots {
            if let Some(i) = *slot
                && let Some(other) = roster.get_mut(i)
            {
                if other.unavailable() {
                    other.unit.actor.target_distance = 100000.;
                }
                if other.unit.actor.target_distance > distance {
                    *slot = Some(candidate);
                    candidate = i;
                    distance = other.unit.actor.target_distance;
                }
            } else {
                *slot = Some(candidate);
                return true;
            }
        }
        // Keep the closest three up to date when extra pursuers are allowed.
        candidate != own || m.practice.independent_attacks
    }

    pub fn shot_wait(&self, roster: &Roster, m: &mut Mission) -> i32 {
        let mut count = 0;
        for slot in &mut m.master.combat_slots {
            let Some(i) = *slot else { continue };
            let actor = if self.unit.actor.id == 0x100 + i {
                Some(self)
            } else {
                roster.get(i)
            };
            if actor.is_none_or(Self::unavailable) {
                *slot = None;
            } else {
                count += 1;
            }
        }
        if m.practice.independent_attacks {
            0
        } else {
            (count - 1) * 20
        }
    }

    fn chase_possible(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        if !self.claim_chase(roster, m) && !matches!(self.state.behavior_time, 40 | 41) {
            m.alert(data, &mut self.unit.actor, 14, 5)?;
            self.unit.actor.behavior_state = 13;
            self.unit.voice(data, m, 9, timer);
            self.unit.actor.behavior_step = 1;
            self.state.behavior_time = 40;
            self.unit.actor.item_evasion_cooldown = 0;
            return Ok(false);
        }
        Ok(roster
            .actor(self.unit.actor.target, player)
            .is_none_or(|t| t.actor.action_flags & 0x8020 == 0))
    }

    fn battle_target(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        (player, technique): (&Actor, bool),
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let c = &mut self.unit.actor;
        if c.flags & 0x8000 == 0 {
            if (9000..10000).contains(&c.category) {
                c.flags |= 0x8000;
            } else {
                self.state.buttons = 0x200;
                return Ok(false);
            }
        }
        if self.boss_event(roster, m, technique) {
            return Ok(false);
        }
        let c = &mut self.unit.actor;
        let t = roster
            .actor(c.target, player)
            .ok_or("Missing Kurenai combat target")?;
        if c.chase_exempt {
            self.state.goal = t.actor.position;
            c.flags |= 0x100;
            if c.flags & 0x80000000 == 0 {
                c.behavior_state = 16;
                c.behavior_step = 0;
                self.state.behavior_time = 50;
                c.item_evasion_cooldown = 0;
                return Ok(false);
            }
        } else if c.flags & 0x80000000 != 0 {
            if c.flags & 0x08000000 == 0 {
                self.state.goal = t.actor.stage_position;
                c.flags |= 0x100;
            }
            self.state.target_memory = 120;
            if c.behavior_state == 14 {
                if m.voice_cooldown[9] < 1 {
                    self.unit.voice(data, m, 10, timer);
                }
            } else if !self.chase_possible(roster, data, player, m, timer)? {
                return Ok(false);
            }
            let c = &mut self.unit.actor;
            m.alert(data, c, 17, 5)?;
            if (self.state.behavior_time as u16) < 50 {
                c.behavior_step = 0;
            }
            c.behavior_state = 17;
            if c.action == 1 {
                self.look_target(roster, player, 0.1);
            }
        } else {
            if c.flags & 0x08000000 != 0 {
                self.state.target_memory = 0;
            }
            if self.state.target_memory > 0 {
                self.state.target_memory -= 1;
                self.state.goal = t.actor.stage_position;
                c.flags |= 0x100;
            }
            if c.behavior_state == 17 {
                m.alert(data, c, 14, 5)?;
                c.behavior_state = 14;
                if m.voice_cooldown[10] < 1 {
                    self.unit.voice(data, m, 9, timer);
                }
                if self.unit.actor.behavior_step as u16 > 1 {
                    self.unit.actor.behavior_step = 0;
                }
            }
        }
        let c = &self.unit.actor;
        Ok(c.flags & 0x10000 == 0 || c.behavior_step == 60)
    }

    pub(super) fn engage(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        stage: &crate::Stage,
        (player, technique, other): (&Actor, bool, Option<&super::OtherHero<'_>>),
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if !self.battle_target(roster, data, (player, technique), m, timer)? {
            return Ok(());
        }
        if self.unit.actor.behavior_step == 10
            && self.try_escape(roster, data, stage, player, m, timer)?
        {
            return Ok(());
        }
        if self.unit.actor.flags & 0x80000000 != 0 && self.evade_aim(roster, player, m, timer)? {
            return Ok(());
        }
        if self.communication(roster, data, player, other, m, timer)
            || self.profile_combat(roster, data, stage, player, m, timer)
        {
            return Ok(());
        }
        let c = &mut self.unit.actor;
        if c.behavior_step == 0 {
            self.state.behavior_time = 50;
            c.behavior_step = 1;
        }
        if c.behavior_step != 1 {
            return self.tactics(roster, data, stage, player, m, timer);
        }
        if c.flags & 0x80000000 != 0
            && c.target_distance < data.character(c).kill_range
            && let Some(target) = roster.actor(c.target, player)
            && (target.actor.position.y - c.stage_position.y).abs() < 220.
        {
            c.behavior_step = 10;
        } else {
            let lost = c.behavior_state == 14;
            self.pursue(
                roster,
                data,
                stage,
                m,
                super::pursuit::Pursuit::TARGET,
                timer,
            );
            if lost {
                self.update_alert(roster, data, stage, player, m, timer)?;
            }
        }
        Ok(())
    }
}

impl Roster {
    pub(super) fn running(&self) -> impl Iterator<Item = &Enemy> {
        (0..self.slot_count()).filter_map(|i| self.get(i))
    }
}
