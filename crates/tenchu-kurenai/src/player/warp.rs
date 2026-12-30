use super::{Player, Resources, Start};
use crate::{
    Stage,
    character::Character,
    collision::{Query, Search},
    ground::Ground,
    math::wrap,
    mission::{HitEvent, Mission},
};
use glam::Vec3;
use tenchu_assets::Result;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Warp {
    Direct,
    Passage,
    Pursuit,
    Neutral,
    Rejoin,
    Continue,
}

impl Character {
    pub fn alive_check(&self) -> u8 {
        if self.flags & 0x10000000 != 0 {
            3
        } else if self.action_flags & 0x20 != 0
            && self.inventory.count(10036) == 0
            && self.action != 0x65
        {
            2
        } else {
            1
        }
    }

    pub fn ground_high(&self, stage: &Stage, position: Vec3) -> f32 {
        let height = Ground::new(stage).height(position).y;
        let probe = self.stage_position - Vec3::Y * 90.0;
        let distance = height - probe.y;
        let query = Query {
            mask: 0x20000,
            exclude: 0,
            player: false,
        };
        if distance >= 0.0
            && let Some(hit) = query
                .search(&stage.groups, probe, Vec3::Y * distance, Search::Line)
                .line
            && height > hit.position.y
        {
            return hit.position.y;
        }
        height
    }
}

impl Player {
    pub(super) fn abyss_check(&mut self, stage: &Stage, m: &mut Mission) -> bool {
        let c = &mut self.actor;
        if c.pitfall {
            return true;
        }
        if let Some(region) = stage.pitfall(c.stage_position.into())
            && c.stage_position.y > region.limit
        {
            if c.definition == 0x31 {
                m.semimaru_frames = 0;
                return true;
            }
            if c.action_flags & 0x40 == 0 {
                c.pitfall = true;
                self.camera_dummy_height = Some(c.stage_position.y);
                c.leave_hit_list(&mut m.combat, c.control_type == 0);
                return true;
            }
        }
        false
    }

    pub(super) fn falling_into_abyss(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.actor;
        if !c.pitfall {
            return;
        }
        let primary = c.control_type == 0;
        if primary {
            m.kill_tech_camera(c.id, true);
        }
        self.camera_action = 22;
        c.action_flags2 |= 0x10800010;
        c.action_flags = 0x8004;
        c.movement.x = 0.0;
        c.movement.z = 0.0;
        if c.movement.y < 20.0 {
            c.movement.y = 20.0;
        }
        if c.position.y - self.camera_dummy_height.unwrap_or(0.0) <= 800.0 {
            return;
        }
        c.flags |= 0x10000000;
        c.death_cause = 1;
        if c.life >= 1.0 {
            c.damage.target = Some(c.id);
            c.damage.owner = Some(c.id);
            c.damage.source = Some(c.id);
            if c.action_flags2 & 0x400000 == 0 {
                self.voice(data, m, 20, timer);
                self.actor.action_flags2 |= 0x400000;
            }
        }
        let c = &mut self.actor;
        c.previous_life = c.life;
        c.life = 0.0;
        if primary {
            m.player_life.previous = c.previous_life;
            m.player_life.current = 0.0;
        } else {
            m.hit_events.push(HitEvent::enemy_life(c));
            m.accident(c);
        }
        c.behavior_state = 0;
        c.target_distance = 10000000.0;
        self.model.render_flags |= 0x80;
        c.action_flags = 0x24;
        m.mark_dead(c);
        c.disguise_time = 0;
    }

    pub fn warp(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        point: Start,
        kind: Warp,
    ) -> Result<()> {
        if matches!(kind, Warp::Neutral | Warp::Rejoin) {
            self.actor.ground_type = 0;
        }
        if !matches!(kind, Warp::Direct | Warp::Passage | Warp::Pursuit)
            || self.actor.action_flags & 0x20040000 == 0
        {
            self.actor.action_flags = 0;
        }
        if kind == Warp::Continue || matches!(self.camera_action, 0x25 | 0x26) {
            self.camera_action = 0;
        }
        self.model.render_flags &= !0x80;
        self.actor.rotation = Vec3::Y * wrap(point.yaw);
        self.model.set_direction(self.actor.rotation);
        self.actor.position = point.position.into();
        self.model.set_position(self.actor.position);
        self.actor.stage_position = self.actor.position;
        self.actor.previous_stage_position = self.actor.position;
        if self.actor.action_flags & 0x20040000 == 0 {
            // A Survival retry or the partner rejoining a scene can replace
            // action 0x65 before it switches player_utusemi back to player_main.
            self.finish_substitution(m);
            self.neutral_motion(data, 0, 0)?;
        }
        let c = &mut self.actor;
        if c.life < 1.0 {
            c.previous_life = data.character(c).life;
            c.life = c.previous_life;
            let primary = c.control_type == 0;
            if primary {
                m.player_life.previous = c.life;
                m.player_life.current = c.life;
                m.player_life.maximum = c.life;
            }
            c.enter_hit_list(&mut m.combat, primary);
            c.flags &= !0x10000000;
            c.action_flags2 &= !0x4400000;
            if !primary && c.flags & 0x800 != 0 {
                m.enemies.alive = m.enemies.alive.wrapping_add(1);
                m.enemies.dead = m.enemies.dead.wrapping_sub(1);
                c.flags &= !0x800;
            }
            if primary {
                c.behavior_state = 17;
                if c.action_flags & 0x20000000 != 0 {
                    c.change_action(0x5b);
                }
            } else {
                c.behavior_state = 1;
                self.neutral_motion(data, 0, 0)?;
            }
            let damage = &mut self.actor.damage;
            if damage.repeated_item_hits >= 3 {
                damage.invulnerable = 60;
            }
            damage.repeated_item_hits = 0;
            damage.successive = 0;
        }
        if kind != Warp::Pursuit && (9000..10000).contains(&self.actor.category) {
            self.actor.behavior_state = 17;
            self.actor.flags |= 0x8000;
            if !matches!(self.actor.definition, 6 | 8 | 10) {
                self.weapons
                    .event(super::Event::Weapon(true), &self.actor, &mut self.model);
            }
        }
        self.actor.pitfall = false;
        self.actor.death_cause = 0;
        if kind != Warp::Pursuit {
            self.actor.behavior_step = 0;
        }
        self.clear_state();
        if matches!(kind, Warp::Passage | Warp::Rejoin) {
            // Move bones and bounds before contact and item tasks run.
            // Keep the swimmer visible and player_hofuku_main hidden.
            self.model.passage_pose();
            self.lock_target = None;
            if self.actor.action_flags & 0x40000 != 0 {
                self.camera_action = 18;
            }
        }
        self.actor
            .update_contact(&mut m.combat, self.actor.control_type == 0);
        // A late warp can move the host after its normal callback. Attached
        // projectiles read that model before the next field's actor pass.
        self.store_pose(data, m);
        m.renew_camera(&self.actor, 1);
        Ok(())
    }
}
