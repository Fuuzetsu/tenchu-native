use super::{Effect, Player, Resources};
use crate::{
    Stage,
    math::{between, wrap},
    mission::Mission,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI};
use tenchu_assets::{Result, kurenai::sequence::Event};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Substitution {
    pub task: bool,
    dummy: usize,
    human: bool,
    origin: Vec3,
    destination: Vec3,
    base: f32,
    facing: f32,
    attempt: usize,
}

impl Player {
    fn warp_search(
        &mut self,
        m: &mut Mission,
        stage: &Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        const ANGLES: [f32; 6] = [0.0, FRAC_PI_2, -FRAC_PI_2, PI, -FRAC_PI_8, FRAC_PI_8];
        let w = &mut self.substitution;
        let c = &mut self.actor;
        let limit = if w.human { 6 } else { 8 };
        if c.time == 0 {
            w.destination = c.stage_position;
            if !w.human {
                w.facing = wrap(m.random.integer(8, timer()) as f32 * FRAC_PI_4);
            }
            w.attempt = 0;
            c.time = 1;
        }
        match c.time {
            1 => {
                if w.human {
                    w.facing = wrap(w.base + ANGLES[w.attempt]);
                }
                if c.warp_probe(stage, &mut w.origin, &mut w.destination, w.facing) {
                    if !w.human {
                        w.attempt += 1;
                    }
                    c.time = 2;
                } else {
                    if !w.human {
                        w.facing = wrap(w.base + FRAC_PI_4);
                    }
                    w.attempt += 1;
                    if w.attempt >= limit {
                        w.destination = c.stage_position;
                        c.time = 3;
                    }
                }
                false
            }
            2 => {
                w.attempt += 1;
                if w.attempt < limit {
                    return false;
                }
                c.time = 3;
                true
            }
            3 => true,
            _ => false,
        }
    }

    pub(super) fn finish_substitution(&mut self, m: &mut Mission) {
        if self.substitution.task {
            self.substitution.task = false;
            self.weapons
                .event(Event::Weapon(true), &self.actor, &mut self.model);
            if let Some(dummy) = m.items.owned_dummy(self.actor.id, self.substitution.dummy) {
                dummy.fade_dummy();
            }
        }
    }

    pub(super) fn substitute(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            let c = &mut self.actor;
            if c.control_type == 0 {
                m.score.no_items = false;
            }
            c.position = c.stage_position;
            let w = &mut self.substitution;
            // The killer may already be dead and carried. Its object still
            // owns the position and facing copied by CmnJob_ItemUseUtusemi.
            let source = c
                .damage
                .last_source
                .and_then(|id| m.combat.partner(id))
                .filter(|o| {
                    crate::combat::human_category(c.damage.last_category)
                        && o.id != c.id
                        && o.definition != 0x31
                });
            w.human = source.is_some();
            w.origin = source.map_or(c.stage_position, |o| o.position.with_y(c.stage_position.y));
            w.base = source.map_or(c.rotation.y, |o| {
                m.combat
                    .poses
                    .get(&o.id)
                    .map_or(o.yaw, |pose| pose.object_yaw)
            });
            // GetItemTask returns null when both players exhaust the pool.
            // A missing task has already disappeared, as after Item_AllDelete.
            w.dummy = m.items.dummy(c.id).unwrap_or_default();
            c.action_flags &= !0x100;
            w.task = true;
            c.step = 1;
        }
        let step = self.actor.step;
        match step {
            1 => {
                if m.items
                    .owned_dummy(self.actor.id, self.substitution.dummy)
                    .is_none_or(|dummy| dummy.body.flags & 0x10000 != 0)
                {
                    self.actor.action_flags = 0x100;
                    self.weapons
                        .event(Event::Weapon(false), &self.actor, &mut self.model);
                    self.actor.status_delay = 180;
                    self.actor.time = 0;
                    self.actor.step = 2;
                }
            }
            2 => {
                let old = self.actor.status_delay;
                self.actor.status_delay = old.wrapping_sub(1);
                if old < 0 {
                    self.actor.step = if self.substitution.human { 3 } else { 4 };
                }
            }
            3 | 4 => {
                if self.warp_search(m, stage, timer) {
                    self.actor.step = 5;
                }
            }
            5 | 6 => {
                m.start_clash_flash(&self.actor, 0, 10);
                self.effects.push(Effect::Fade {
                    kind: 0,
                    frames: 10,
                });
                let c = &mut self.actor;
                c.action_flags &= !0x100;
                c.enter_hit_list(&mut m.combat, c.control_type == 0);
                c.previous_life = c.life;
                m.player_life.previous = c.life;
                c.life = m.player_life.maximum;
                c.wound.heal(false);
                m.player_life.current = c.life;
                c.previous_stage_position = self.substitution.destination;
                self.finish_substitution(m);
                self.model.render_flags &= !0x80;
                self.clear_state();
                self.change_motion(data, 0x49, 0)?;
                let v = self.substitution.origin - self.substitution.destination;
                self.actor.rotation.y = between(v.x, v.z, 0.0);
                self.model.set_direction(self.actor.rotation);
                self.actor.position = self.actor.previous_stage_position;
                self.model.set_position(self.actor.position);
                self.camera_action = 0;
                m.renew_camera(&self.actor, 0);
                self.actor.step = 7;
            }
            7 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }
}
