use super::{Enemy, Roster};
use crate::{Stage, character::Character, mission::Mission, player::Resources};
use glam::Vec3;

impl Enemy {
    // _enemyThinkField keeps looking at the hero it spotted, even
    // reasserting the sight bit between checks while confirming the alarm.
    pub(crate) fn confirming_sighting(&self, m: &Mission) -> bool {
        let c = &self.unit.actor;
        c.behavior_state == 7
            && c.flags & 0x80000000 != 0
            && c.guard.mode != 45
            && !c.chase_exempt
            && m.master.precaution != 17
    }

    pub fn can_move(&self, include_alert: bool, distance: f32) -> bool {
        self.state.noise_group != 0
            || (include_alert && self.unit.actor.behavior_state != 1)
            || self.state.player_distance <= distance
    }

    fn active(&mut self, data: &Resources, m: &mut Mission, visible: bool, paired: bool) -> bool {
        let state = &mut self.state;
        let c = &mut self.unit.actor;
        // A local F1 defeat can be requested outside the active rooms.
        // Wait for the actual death action to signal the mission objective.
        state.finish_defeat &= c.life < 1. && c.action_flags & 0x20 == 0;
        let visible = if state.sleep || c.flags & 0x10000000 != 0 {
            state.active_hold = 0;
            false
        } else if visible {
            state.active_hold = 10;
            true
        } else if state.active_hold > 0 {
            state.active_hold -= 1;
            true
        } else {
            state.finish_defeat
        };
        if visible {
            if c.flags & 0x4000 != 0 {
                if c.flags & 0x2000 != 0 {
                    c.enter_hit_list(&mut m.combat, false);
                } else if c.behavior_state == 0 && c.category < 9000 {
                    m.combat.corpses.enter(c.id);
                }
                c.flags &= !0x6000;
                c.update_contact(&mut m.combat, false);
                self.unit.store_pose(data, m);
            }
        } else if c.flags & 0x4000 == 0 {
            c.flags |= 0x4000;
            if c.action_flags2 & 0x1000 == 0 {
                // enemyIsActive unlinks the contact. A grab or attached item
                // can still read this actor's last model transform.
                let retained = paired || m.items.uses_model(&m.combat, c.id);
                c.unlink_contact(&mut m.combat, false, retained);
                c.flags |= 0x2000;
            } else if c.behavior_state == 0 && c.category < 9000 {
                m.combat.corpses.delete(c.id);
            }
        }
        visible
    }

    // enemy_pause checks room membership without running enemy_main's
    // distance, perception, contact-read or motion updates.
    pub(crate) fn pause(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        player: &Character,
        other: Option<&Character>,
    ) {
        if self.state.retire_step.is_some() {
            return;
        }
        let c = &self.unit.actor;
        let position = c.stage_position.into();
        let visible = m.practice.keep_active
            || stage.object_visible(player.position.into(), position)
            || other.is_some_and(|p| stage.object_visible(p.position.into(), position));
        let paired = c.paired_with(player) || other.is_some_and(|p| c.paired_with(p));
        if self.active(data, m, visible, paired)
            && !m.practice.keep_active
            && !self.can_move(false, 3500.)
        {
            // enemy_pause checks the last measured distance even for an
            // alerted guard. The next running pose clears this draw flag.
            self.unit.model.skipped_request = true;
        }
    }

    pub(crate) fn sense_distance(&self, distance: f32, nearest: &mut f32) {
        let c = &self.unit.actor;
        if !c.companion() && c.life >= 1. && !self.state.sleep && *nearest > distance {
            *nearest = distance;
        }
    }

    pub fn begin_tick(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        player: &Character,
    ) -> bool {
        let c = &mut self.unit.actor;
        let distance = (c.position - player.position).length();
        self.state.player_distance = distance;
        // enemyGuard latches automatic blocks through the current combo.
        // A handoff to another attacking hero cannot extend that combo
        // past the last swing of the hero who triggered it.
        if !c.companion()
            && c.flags & 0x20 != 0
            && (player.action_flags & 0x10 == 0
                || m.combat.players[1].as_ref().is_some_and(|other| {
                    c.damage.owner == Some(other.id) && other.action_flags & 0x10 == 0
                }))
        {
            c.flags &= !0x20;
        }
        if m.game.cutscene_status & 1 != 0 {
            return false;
        }
        self.sense_distance(distance, &mut m.master.distance);
        let paired = self.unit.actor.paired_with(player);
        let position = self.unit.actor.stage_position.into();
        // A pair or an ongoing sighting can keep a target in a different
        // block while the other hero keeps this guard's room active.
        let visible = m.practice.keep_active
            || stage.object_visible(player.position.into(), position)
            || (paired || self.confirming_sighting(m))
                && m.combat.players[1]
                    .as_ref()
                    .is_some_and(|other| stage.object_visible(other.position.into(), position));
        if !self.active(data, m, visible, paired) {
            return false;
        }
        let c = &mut self.unit.actor;
        if !c.companion() {
            m.pending_precaution = m.pending_precaution.max(c.behavior_state as u8);
        }
        c.read_contact(&mut m.combat, false);
        c.action_flags2 &= !0x800;
        c.previous_stage_position = c.stage_position;
        c.movement = Vec3::ZERO;
        c.rotation = self.unit.model.rotation;
        true
    }

    pub fn noise(&self, m: &Mission) -> Option<super::Noise> {
        if !self.unit.actor.companion() && m.ignore_player() {
            return None;
        }
        m.master
            .noise_at(self.unit.actor.stage_position, self.state.noise_group)
    }
}

impl Roster {
    pub fn corpses_in_range<'a>(
        &'a self,
        m: &'a Mission,
        origin: Vec3,
        range_squared: f32,
    ) -> impl Iterator<Item = (&'a Enemy, f32)> + 'a {
        m.combat.corpses.ids().filter_map(move |id| {
            let enemy = self.get(id.checked_sub(0x100)?)?;
            let square = (enemy.unit.actor.position - origin).length_squared();
            (square <= range_squared).then_some((enemy, square))
        })
    }
}
