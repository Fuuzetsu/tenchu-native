use super::{Effect, Player, Resources};
use crate::{
    input::CIRCLE,
    math::wrap,
    mission::{ActorResponse, HitEvent, Mission},
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{Result, kurenai::sequence::Event};

mod ailment;
mod arcana;
mod cord;
pub use cord::Cord;
mod crash;
mod death;
mod grapple;
mod launch;
mod poison;
mod recovery;
mod top;
mod upper;
mod water;
pub(super) use launch::Knockdown;

impl Player {
    pub(super) fn guard_hit(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let action = self.actor.action;
        if self.actor.step == 0 {
            self.actor.think(if action == 0x31 { 10 } else { 6 });
            if !matches!(action, 0x31 | 0x49) {
                self.events.push(Event::AnimateShape {
                    channel: 1,
                    animation: 3,
                });
            }
            self.camera_action = 0;
            let c = &mut self.actor;
            if matches!(action, 0x1d | 0x3c | 0x48 | 0x49) {
                c.action_flags2 |= 8;
            }
            c.action_flags = match action {
                0x1d => 0x100000,
                0x1e => 0x200000,
                0x3c => 0x400200000,
                _ => 0,
            };
            let motion = match action {
                0x1d => 16,
                0x1e => 15,
                0x1f => 17,
                0x31 => 70,
                0x3c if c.motion == 0x97 => 0x106,
                0x3c => 0x97,
                0x48 => 192,
                0x49 => 193,
                _ => unreachable!(),
            };
            if action == 0x48 && c.control_type == 0 {
                c.action_flags2 |= 0x200;
            }
            self.change_motion(
                data,
                motion,
                if matches!(action, 0x48 | 0x49) { 4 } else { 0 },
            )?;
            let c = &mut self.actor;
            match action {
                0x1d => {
                    c.command_speed = if c.damage.flags & 0x1000 != 0 {
                        -15.0
                    } else {
                        -7.0
                    };
                    if let Some(sound) = c.guard_sound() {
                        m.hit_events.push(c.sound_event(sound));
                    }
                    if c.control_type != 0 {
                        c.previous_life = c.life;
                        m.hit_events.push(HitEvent::enemy_life(c));
                    }
                    c.flags |= 0x20;
                    self.impact(m, false);
                }
                0x1f => {
                    self.model.hold(true);
                    c.command_speed = -13.0;
                    m.hit_events.push(c.sound_event(39));
                }
                0x31 => self.model.hold(true),
                0x49 => c.flags |= 0x200000,
                _ => (),
            }
            self.actor.step = 1;
        } else if self.actor.step == 1 && self.motion_end() {
            match action {
                0x1d => {
                    self.actor.action_flags &= !0x100000;
                    if self.actor.control_type == 0 && self.input.buttons.held & CIRCLE != 0 {
                        self.actor.change_action(0);
                    } else {
                        return self.return_neutral(data, 13);
                    }
                }
                0x1e => {
                    self.actor.action_flags &= !0x200000;
                    self.neutral_motion(data, 4, 4)?;
                }
                0x1f => {
                    self.actor.action_flags &= !0x200000;
                    self.neutral_motion(data, 8, 8)?;
                    self.actor.guard.boost = 50;
                }
                0x31 => {
                    self.return_neutral(data, 26)?;
                    self.actor.guard.boost = 50;
                }
                0x3c => self.neutral_motion(data, 2, 2)?,
                0x48 => {
                    self.actor.action_flags2 &= !0x200;
                    self.return_neutral(data, 13)?;
                }
                0x49 => {
                    self.return_neutral(data, 13)?;
                }
                _ => unreachable!(),
            }
        }
        if matches!(action, 0x1d | 0x1f) {
            self.add_movement(self.actor.rotation.y, self.actor.command_speed);
            self.actor.command_speed *= 0.8;
        }
        Ok(())
    }

    fn impact(&mut self, m: &mut Mission, hit: bool) {
        self.impact_from(m, self.actor.damage.owner, hit);
    }

    fn impact_from(&mut self, m: &mut Mission, source: Option<usize>, hit: bool) {
        if hit {
            if let Some(owner) = source
                && let Some(port) = m
                    .combat
                    .player_owners()
                    .iter()
                    .position(|&p| p == Some(owner))
            {
                self.vibrate_at(m, port as u8, crate::input::Pulse::Hit, 0, 100, 18);
            }
            self.model.set_slow_frames(4);
        }
        if let Some(owner) = m.combat.damage_owner(source)
            && matches!(owner.category,1..10|1000..10000)
        {
            if owner.id == self.actor.id {
                self.model.set_slow_frames(4);
            } else {
                m.actor_response(owner.id, ActorResponse::Slow);
            }
        }
    }

    pub(super) fn enemy_damage(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let first = m.hit_events.len();
        let changed = m.damage_hit(
            &mut self.actor,
            &mut self.model,
            stage,
            self.input.buttons.held,
            &data.rates,
            timer,
        );
        if m.hit_events[first..]
            .iter()
            .any(|event| matches!(event, HitEvent::BearDamage(..)))
        {
            // Bear_DeadCheck skips SetDamageWork and passes a source pointer
            // as enemyDamageSE's bone. boneGetPosition clamps it to the root.
            self.hit_effects(data, m, 0, timer);
        }
        changed
    }

    fn hit_effects(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        bone: usize,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &self.actor;
        let flags = c.damage.flags;
        let position = self.model.bone_position(bone);
        let yaw = m
            .combat
            .damage_owner(c.damage.owner)
            .map_or(c.rotation.y, |o| wrap(PI + m.combat.object_yaw(o)));
        let sampled = flags & 0x2000 == 0 || flags & 0x400000 != 0;
        let mut effect = |id| {
            self.effects.push(Effect::Hit {
                id,
                position: (sampled || id == 0xa3).then_some(position),
                direction: sampled.then_some(Vec3::Y * yaw),
            })
        };
        if flags & 0x2000 == 0 {
            effect(0x36);
            m.hit_events.push(self.actor.sound_event(0x2e));
        }
        if flags & 0x400000 != 0 {
            effect(0x3c);
        }
        if flags & 0x4000 != 0 {
            effect(0x40);
            m.particles.ignite(c.id);
        }
        if flags & 0x8000000 != 0 {
            effect(0xa3);
        }
        // The optional enemy streak selects its layer before the sound draw.
        if flags & 0x2000 == 0 {
            m.hit_spray(self, data, position, Vec3::Y * yaw, timer);
        }
        if flags & 0x400000 != 0 {
            let eye = m.quake.eye.unwrap_or(m.items.eye);
            let point = position + crate::math::normalized(eye - position) * 40.;
            m.particles.hit(60, c.id, point, Vec3::Y * yaw);
        }
        let sound = match flags & 0x3f {
            1 | 2 => data.sounds[0][(m.random.draw(timer()) & 3) as usize],
            12 | 14..=16 => data.sounds[0][0],
            3 | 6 | 7 => data.sounds[6][3],
            4 | 5 => data.sounds[6][(m.random.draw(timer()) & 3) as usize],
            8 | 9 => data.sounds[6][2],
            11 => 0x2a,
            _ => return,
        };
        if sound != u16::MAX {
            m.hit_events.push(self.actor.sound_event(sound));
        }
    }

    fn damage_init(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        self.camera_action = 0;
        let c = &mut self.actor;
        c.think(10);
        c.action_flags = 0x400;
        c.action_flags2 = (c.action_flags2 | 8) & !0x8000100;
        self.model.hold(true);
        c.flags &= !0x40;
        c.damage.successive = 0;
        c.damage.invulnerable = 4;
        self.injury(data, m)
    }

    fn injury(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let c = &mut self.actor;
        m.injured(data, c)?;
        if c.control_type == 0 {
            m.hit_events.push(HitEvent::Noise {
                position: c.stage_position,
                range_squared: 6250000.0,
                kind: 2,
                difficulty: 7,
            });
        }
        Ok(())
    }
}

impl Player {
    fn damage_params(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        (motion, voice, bone, blend): (i32, i32, usize, i16),
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.damage.flags & 0x40000 != 0 {
            let owner = self.actor.damage.owner;
            m.poison(&mut self.actor, &self.model, 20, 0, 2, owner);
        }
        if motion >= 0 {
            self.change_motion(data, motion, blend)?;
        }
        if self.actor.control_type != 0 {
            m.hit_events.push(HitEvent::enemy_life(&self.actor));
        }
        if voice >= 0 {
            self.voice(data, m, voice as usize, timer);
        }
        if self.actor.rotation.x != 0.0 {
            self.actor.rotation.x = 0.0;
            self.actor.action_flags2 |= 0x800;
        }
        self.hit_effects(data, m, bone, timer);
        Ok(())
    }

    fn normal_choice(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.actor;
        c.flags |= 8;
        let front = c.damage.flags & 0x1000 == 0;
        let voice = if front { 21 } else { 22 };
        let (motion, bone, transition, speed) = if c.damage.flags & 0x3f == 14 {
            (29, 2, 20, 0.0)
        } else {
            let owner = m
                .combat
                .damage_owner(c.damage.owner)
                .ok_or("Missing Kurenai damage owner")?;
            let (motion, bone, speed) = if c.flags & 0x40000000 == 0 {
                (33, 9, 9.0)
            } else if c.stage_position.y - 50.0 < owner.position.y {
                (31, 9, -9.0)
            } else {
                (32, 20, -9.0)
            };
            let motion = if front { motion } else { motion + 3 };
            (motion, bone, (motion - 17) as u8, speed)
        };
        c.damage.return_blend = transition;
        c.command_speed = speed;
        c.command_damping = 0.87;
        self.model.hold(true);
        self.damage_params(data, m, (motion, voice, bone, 0), timer)?;
        self.actor.command_move_on(speed, 0.87, 0.0);
        Ok(())
    }

    pub(super) fn light_damage(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let stamp = self.actor.action == 0x28;
        if self.actor.step == 0 {
            self.damage_init(data, m)?;
            if stamp {
                self.actor.action_flags |= 0x8000000000;
                self.damage_params(data, m, (29, 21, 2, 0), timer)?;
            } else {
                self.normal_choice(data, m, timer)?;
                self.actor.time = 1;
            }
            self.impact(m, true);
            self.actor.step = 1;
        } else {
            if !stamp && self.actor.step == 1 {
                if self.actor.control_type == 0 {
                    if self.actor.time == 0 {
                        self.normal_choice(data, m, timer)?;
                        self.actor.time = 1;
                    }
                } else if self.actor.damage.invulnerable < 1 {
                    if self.actor.flags & 0x8000 != 0 {
                        self.actor.flags |= 0x80000000;
                    }
                    self.actor.step = 2;
                }
            }
            if self.motion_end() {
                self.actor.action_flags &= !0x400;
                self.return_neutral(
                    data,
                    if stamp {
                        20
                    } else {
                        self.actor.damage.return_blend.into()
                    },
                )?;
                m.injured(data, &mut self.actor)?;
                self.actor.guard.boost = 50;
            }
        }
        Ok(())
    }
}
