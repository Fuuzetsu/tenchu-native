use super::{Enemy, Roster};
use crate::{
    Stage, character::Character, collision::enemy_eyes, math::wrap, mission::Mission,
    motion::Model, player::Resources,
};
use glam::Vec3;
use tenchu_assets::Result;

impl Character {
    pub(crate) fn sees_object(
        &self,
        stage: &Stage,
        model: &Model,
        position: Vec3,
        angle: f32,
    ) -> bool {
        let delta = self.position - position;
        // enemyLookRangeCheck wraps each operand, leaving the difference unwrapped.
        let heading = wrap(crate::math::atan2(delta.x, delta.z));
        if (heading - wrap(self.rotation.y)).abs() >= angle {
            return false;
        }
        let eye = model.bone_position(9);
        enemy_eyes(stage, eye, position - Vec3::Y * 30. - eye, !0x10, 0x10)
    }

    pub(crate) fn animal(&self) -> bool {
        matches!(self.category, 5100..9000 | 9300)
    }
}

impl Enemy {
    pub(super) fn reset_behavior(&mut self, state: u16) {
        let c = &mut self.unit.actor;
        c.behavior_state = state;
        c.behavior_step = 0;
        c.item_evasion_cooldown = 0;
        self.state.behavior_time = 0;
    }

    pub(super) fn notify(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        state: u8,
        level: i16,
    ) -> Result<()> {
        m.alert(data, &mut self.unit.actor, state, level)?;
        self.reset_behavior(u16::from(state));
        self.state.placement_flags |= 0x400;
        Ok(())
    }

    pub(super) fn scheduled(&self, m: &Mission, mask: u32) -> bool {
        m.total_count.wrapping_add(self.state.placement as u32) & mask == 0
    }

    pub(super) fn distraction(&mut self, stage: &Stage, m: &Mission) -> bool {
        let c = &self.unit.actor;
        if c.behavior_state < 5
            && let Some(p) = m.items.nearest_incense(c.position)
        {
            self.state.goal = p;
            self.unit.actor.flags |= 0x100;
            self.reset_behavior(3);
        } else if self.scheduled(m, 31)
            && let Some(p) =
                m.items
                    .visible_rice(stage, c, &self.unit.model, self.state.ignore_rice)
        {
            self.state.goal = p;
            self.reset_behavior(2);
        } else if m.items.fireworks_frames != 0 && !c.animal() {
            self.reset_behavior(4);
        } else {
            return false;
        }
        true
    }

    pub fn find_body(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        m: &Mission,
    ) -> Option<Vec3> {
        let c = &self.unit.actor;
        let sight = data.character(c).sight_range;
        let strict = |body: &Enemy| {
            if !m.practice.strict_corpse_sight {
                return true;
            }
            let eye = self.unit.model.bone_position(9);
            let target = body.unit.model.bone_position(1);
            enemy_eyes(stage, eye, target - eye, !0x10, 0x10)
        };
        let mut best = sight * sight;
        let mut found = None;
        for (corpse, distance) in roster.corpses_in_range(m, c.position, best) {
            let bit = 1u32.wrapping_shl(corpse.state.placement as u32);
            if self.state.corpse_memory & bit != 0 {
                continue;
            }
            let t = &corpse.unit.actor;
            if c.animal() != t.animal() {
                self.state.corpse_memory |= bit;
            } else if (c.position.y - t.position.y).abs() < 100.
                && distance < best
                && c.sees_object(
                    stage,
                    &self.unit.model,
                    t.position,
                    std::f32::consts::FRAC_PI_2,
                )
                && strict(corpse)
            {
                found = Some((t.position, bit));
                best = distance;
            }
        }
        if let Some((position, bit)) = found {
            self.state.corpse_memory |= bit;
            return Some(position);
        }
        let mut hanging = None;
        for slot in 0..roster.slot_count() {
            let Some(target) = roster.get(slot) else {
                continue;
            };
            let t = &target.unit.actor;
            if t.flags & 0x4000 != 0
                || !matches!(t.motion, 0xe4 | 0xe5)
                || (c.stage_position.y - t.stage_position.y).abs() >= 300.
            {
                continue;
            }
            let distance = (c.stage_position - t.stage_position).length_squared();
            if distance < best
                && c.sees_object(stage, &self.unit.model, t.position, 1.3962634)
                && strict(target)
            {
                best = distance;
                hanging = Some(t.stage_position);
            }
        }
        hanging
    }

    pub(super) fn evidence(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
    ) -> Result<bool> {
        if self.scheduled(m, 31)
            && let Some(p) = self.find_body(roster, data, stage, m)
        {
            self.state.goal = p;
            self.notify(data, m, 11, 2)?;
            self.unit.actor.flags |= 0x100;
            return Ok(true);
        }
        let Some(noise) = self.noise(m) else {
            return Ok(false);
        };
        let state = self.unit.actor.behavior_state;
        match noise.kind {
            1 if state < 7 && (state != 5 || self.state.investigation_frames == 0) => {
                self.reset_behavior(5);
                self.state.patrol.wait = 360;
                self.state.placement_flags |= 0x400;
            }
            2 => self.notify(data, m, 8, 0)?,
            _ => return Ok(false),
        }
        self.unit.actor.flags |= 0x100;
        self.state.goal = noise.position;
        if self.unit.actor.guard.mode == 45 {
            self.state.investigation_frames = 10;
        }
        Ok(true)
    }
}
