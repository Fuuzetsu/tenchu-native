use super::{Actor, Enemy, HitEvent, Mission, Resources, Stage};
use crate::{
    character::Character,
    combat::Opponent,
    input::CIRCLE,
    math::{between, wrap},
    mission::{ActorResponse, GameMode, grab_blocked},
};
use glam::Vec3;
use std::f32::consts::FRAC_PI_3;
use tenchu_assets::Result;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Fixed,
    Reversible,
    Special,
}

impl Kind {
    fn select(t: &Opponent) -> Option<Self> {
        if !t.human() {
            return None;
        }
        match t.model_resource {
            0x14 | 0x22..=0x24 | 0x33 => None,
            0x11 => Some(Self::Special),
            0x28..=0x2b => Some(Self::Fixed),
            _ if Character::ready_to_guard(t.action, t.motion, t.category) => {
                Some(Self::Reversible)
            }
            _ => Some(Self::Fixed),
        }
    }
}

struct Candidate<'a> {
    target: &'a Opponent,
    angle: f32,
    bone: Vec3,
    delay: i16,
    player: bool,
}

impl Actor {
    fn can_grab(&self, data: &Resources, stage: &Stage, other: Candidate) -> bool {
        let t = other.target;
        if t.life < 1.
            || t.action_flags & 0x1000085e364 != 0
            || other.player && t.action_flags & 0x100400 != 0
            || t.strike.active()
            || other.delay > 0
            || t.action_flags2 & 0x8800000 != 0
            || t.flags & 0x4000 != 0
        {
            return false;
        }
        let c = &self.actor;
        let def = data.character(c);
        let delta = t.stage_position - c.stage_position;
        let reach = (c.radius + def.offset_reach) + t.radius;
        let yaw = self.model.angles.y;
        let mut dest = other.bone;
        if matches!(c.definition, 1 | 11) {
            dest.y += def.bottom;
        }
        !(delta.y.abs() > 20.
            || delta.x * delta.x + delta.z * delta.z > reach * reach
            || wrap(other.angle - yaw).abs() < 2. * FRAC_PI_3
            || between(delta.x, delta.z, yaw).abs() > FRAC_PI_3
            || grab_blocked(stage, c.stage_position, c.radius, dest))
    }

    pub(in crate::player) fn try_grab(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        if self.input.buttons.buffered & CIRCLE == 0
            || !data.character(&self.actor).actions[0x42]
            || self.input.level < 2
            || wrap(self.move_direction - self.model.angles.y).abs() > 0.34906584
            || self.actor.status & 0x10 != 0
            || m.master.precaution != 17
        {
            return Ok(false);
        }
        for index in 0..m.combat.targets.len() {
            if m.combat.pair_unavailable(self.actor.id, index) {
                continue;
            }
            let t = m.combat.targets[index];
            let Some(kind) = Kind::select(&t) else {
                continue;
            };
            // The lock bit is written even on candidates rejected for range or facing.
            let lock = kind != Kind::Reversible;
            if lock != (t.flags & 0x800000 != 0) {
                m.actor_response(t.id, ActorResponse::GrabLock(lock));
                if lock {
                    m.combat.targets[index].flags |= 0x800000;
                } else {
                    m.combat.targets[index].flags &= !0x800000;
                }
            }
            let Some(pose) = m.combat.poses.get(&t.id) else {
                continue;
            };
            if !self.can_grab(
                data,
                stage,
                Candidate {
                    target: &t,
                    angle: pose.angles.y,
                    bone: pose.bones[1].w_axis.truncate(),
                    delay: pose.grab_delay,
                    player: false,
                },
            ) {
                continue;
            }
            let reverse = if kind == Kind::Reversible && self.actor.control_type == 0 {
                if m.mode == GameMode::Survival && (1000..9000).contains(&self.actor.category) {
                    return Err("Kurenai survival grab has no initialized partner pair".into());
                }
                let [level, episode] = m
                    .reaction_rates(&data.rates)
                    .ok_or("Missing Kurenai grab rates")?;
                let chance = level.offset_reversal
                    * (data.character(&self.actor).reversal_rate + episode.offset_reversal);
                m.random.integer(100, timer()) < (chance as i32)
            } else {
                false
            };
            let (source, target) = if reverse {
                (t.id, self.actor.id)
            } else {
                (self.actor.id, t.id)
            };
            let response = |other| ActorResponse::Grapple {
                source,
                target,
                other,
                special: kind == Kind::Special,
            };
            m.apply_response(&mut self.actor, &mut self.model, response(t.definition));
            m.actor_response(t.id, response(self.actor.definition));
            return Ok(true);
        }
        Ok(false)
    }
}

impl Enemy {
    pub(super) fn attempt_grab(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
    ) -> bool {
        let def = data.character(&self.unit.actor);
        if !def.actions[0x42] {
            return false;
        }
        let mut t = Opponent::default();
        player.actor.write_contact(&mut t, true);
        let Some(kind) = Kind::select(&t) else {
            return false;
        };
        m.apply_response(
            &mut player.actor,
            &mut player.model,
            ActorResponse::GrabLock(kind != Kind::Reversible),
        );
        player.actor.update_contact(&mut m.combat, true);
        if !self.unit.can_grab(
            data,
            stage,
            Candidate {
                target: &t,
                angle: player.model.angles.y,
                bone: player.model.bone_position(1),
                delay: player.offset_prohibition,
                player: true,
            },
        ) {
            return false;
        }
        let c = &mut self.unit.actor;
        let source = c.id;
        let target = player.actor.id;
        c.previous_life = c.life;
        m.hit_events.push(HitEvent::enemy_life(c));
        let response = |other| ActorResponse::Grapple {
            source,
            target,
            other,
            special: kind == Kind::Special,
        };
        m.apply_response(c, &mut self.unit.model, response(t.definition));
        m.apply_response(&mut player.actor, &mut player.model, response(c.definition));
        if (self.state.buttons & 4 != 0 || c.guard.mode == 5) && def.actions[0x46] {
            c.alternate_grab = true;
            player.actor.alternate_grab = true;
        }
        player.actor.update_contact(&mut m.combat, true);
        true
    }
}
