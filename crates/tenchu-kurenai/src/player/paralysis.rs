use super::{Player, Resources, Stage, jump::FallEnd, wrap};
use crate::{
    input::CIRCLE,
    mission::{ActorResponse, GameMode, Mission, grab_blocked},
};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;

impl Player {
    pub(super) fn try_guard(&mut self, data: &Resources, stage: &Stage, m: &mut Mission) -> bool {
        if self.input.buttons.held & CIRCLE == 0 {
            return false;
        }
        if self.actor.abilities & 0x1000 != 0
            && m.master.precaution <= 7
            && let Some(id) = self.paralysis_target(stage, m)
        {
            self.model.relax_hands();
            let c = &mut self.actor;
            c.damage.target = Some(id);
            c.damage.source = Some(c.id);
            c.action_flags |= 0x200;
            c.action_flags2 = (c.action_flags2 & !0x200100) | 0x18;
            c.change_action(0x68);
            m.actor_response(
                id,
                ActorResponse::Paralyze {
                    source: c.id,
                    definition: c.definition,
                },
            );
            if let Some(t) = m.combat.object_mut(Some(id)) {
                t.action = 0x69;
                t.step = 0;
                t.action_flags2 |= 8;
                t.flags &= !0x80000400;
                t.action_flags |= 0x40000000000;
            }
            return true;
        }
        if !data.definition.actions[0] {
            return false;
        }
        self.actor.change_action(0);
        true
    }

    fn paralysis_target(&self, stage: &Stage, m: &Mission) -> Option<usize> {
        let c = &self.actor;
        m.combat.targets_for(c.id).find_map(|t| {
            if t.life < 1.
                || !(100..5100).contains(&t.category)
                || t.action_flags & 0x5000001e224 != 0
                || t.flags & 0x8000 != 0
                || !matches!(t.stealth_category(m.mode == GameMode::Survival), 1 | 3)
            {
                return None;
            }
            let d = c.stage_position - t.stage_position;
            let bone = m.combat.poses.get(&t.id)?.bones[1].w_axis.truncate();
            (d.y.abs() < 60.
                && d.x * d.x + d.z * d.z <= 30625.
                && wrap(crate::math::atan2(-d.x, -d.z) - (PI + c.rotation.y)).abs() < FRAC_PI_2
                && !grab_blocked(stage, c.stage_position, c.radius, bone))
            .then_some(t.id)
        })
    }

    pub(super) fn paralysis_attack(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let id = self
            .actor
            .damage
            .target
            .ok_or("Missing Kurenai paralysis victim")?;
        if self.actor.step == 0 {
            self.actor.think(11);
            if m.combat
                .partner(id)
                .ok_or("Missing Kurenai paralysis partner")?
                .step
                == 0
            {
                return Ok(());
            }
            self.actor.step = 1;
        }
        match self.actor.step {
            1 => {
                self.item.paralysis_kunai =
                    Some(m.spread_item(&self.actor, &data.items, 0x2780)?);
                self.tech_camera_target(m, Some(id), 43);
                self.camera_action = 0;
                self.actor.action_flags2 |= 8;
                self.model.hold(true);
                self.actor.action_flags = 0x2000;
                let pose = m
                    .combat
                    .poses
                    .get(&id)
                    .ok_or("Missing Kurenai paralysis pose")?;
                self.actor.position = pose.translation;
                self.model.set_position(pose.translation);
                self.actor.rotation = pose.angles;
                self.model.set_direction(pose.angles);
                self.change_motion(data, 233, 0)?;
                self.actor.action_flags2 &= !0x200;
                self.actor.step = 2;
            }
            2 | 3 => {
                if self.actor.step == 2 && self.motion_event & 1 != 0 {
                    let task = self
                        .item
                        .paralysis_kunai
                        .take()
                        .and_then(|id| m.items.item_mut(id))
                        .ok_or("Missing Kurenai paralysis kunai")?;
                    task.body.flags |= 0x4000;
                    self.actor.step = 3;
                }
                if !self.grab_released(data, m, id, 0x69)? && self.motion_end() {
                    self.actor.flags &= !0x30040;
                    self.neutral_motion(data, 4, 4)?;
                }
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn paralysis_victim(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        group: u16,
    ) -> Result<()> {
        let id = self
            .actor
            .damage
            .source
            .ok_or("Missing Kurenai paralysis attacker")?;
        if matches!(self.actor.step, 1 | 2) && self.grab_released(data, m, id, 0x68)? {
            return Ok(());
        }
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(12);
                self.camera_action = 0;
                self.actor.action_flags = 0x40000000000;
                self.actor.action_flags2 |= 0x18;
                self.model.hold(true);
                let d = m
                    .combat
                    .partner(id)
                    .ok_or("Missing Kurenai paralysis source")?
                    .stage_position
                    - self.actor.stage_position;
                self.action_facing = wrap(crate::math::atan2(d.x, d.z));
                self.set_yaw(self.action_facing);
                self.target_motion(data, 234, 0)?;
                self.start_fixed_fall(0.77, 0.2);
                self.actor.behavior_state = 1;
                self.actor.step = 1;
            }
            1 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.change_motion(data, 225, 0)?;
                self.model.hold(false);
                self.actor.action_flags2 &= !0x200;
                self.actor.step = 2;
            }
            2 if m.master.precaution >= 8
                || self.actor.flags & 0x1000000 != 0
                || m.master
                    .noise_at(self.actor.stage_position, group)
                    .is_some_and(|n| n.kind == 2) =>
            {
                self.change_motion(data, 226, 0)?;
                self.actor.step = 3;
            }
            3 if self.motion_end() => {
                self.actor.flags &= !0x30040;
                self.neutral_motion(data, 4, 4)?;
            }
            _ => (),
        }
        Ok(())
    }
}
