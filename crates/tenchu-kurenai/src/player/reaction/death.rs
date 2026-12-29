use super::{Effect, Event, HitEvent, Mission, Player, Resources, Result};
use crate::{
    math::{sin_cos, wrap},
    player::jump::FallEnd,
};

impl Player {
    pub(in crate::player) fn tech_camera(&mut self, m: &mut Mission, mode: u8) {
        self.tech_camera_target(m, None, mode);
    }

    pub(in crate::player) fn tech_camera_target(
        &mut self,
        m: &mut Mission,
        target: Option<usize>,
        mode: u8,
    ) {
        self.request_camera(m, self.actor.id, target, self.actor.action, mode);
    }

    pub(in crate::player) fn attacker_camera(&mut self, m: &mut Mission, id: usize, mode: u8) {
        if let Some(source) = m.combat.partner(id) {
            self.request_camera(m, id, Some(self.actor.id), source.action, mode);
        }
    }

    fn request_camera(
        &mut self,
        m: &mut Mission,
        actor: usize,
        target: Option<usize>,
        action: i32,
        mode: u8,
    ) {
        if m.tech_camera_enabled && m.camera_flags & 0x10 == 0 {
            m.camera_flags |= 4;
            self.actor.flags &= !0x400;
            self.model.bone10 = Default::default();
            m.hit_events.push(HitEvent::TechCamera {
                actor,
                target,
                action,
                mode,
            });
            if let Some(id) = if self.actor.id == actor {
                target
            } else {
                Some(actor)
            } {
                m.actor_response(id, super::ActorResponse::TechniqueTarget);
            }
        }
    }

    fn start_death(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.actor;
        c.think(6);
        c.behavior_state = 1;
        c.action_flags2 |= 0x800008;
        m.end_poison(c);
        c.damage.source = Some(c.id);
        c.damage.target = Some(c.id);
        let (motion, camera) = if c.damage.flags & 0x3f == 15 && c.damage.flags & 0x40000 != 0 {
            (27, 37)
        } else {
            let pair = if c.flags & 0x40000000 == 0 {
                (19, 34)
            } else if m.random.draw(timer()) & 1 != 0 {
                (20, 35)
            } else {
                (21, 36)
            };
            self.hit_effects(data, m, 1, timer);
            self.actor.action_flags2 |= 0x40000;
            pair
        };
        self.model.hold(true);
        if self.actor.action_flags & 0x8020 == 0 {
            m.mark_dead(&mut self.actor);
            if self.actor.action_flags2 & 0x400000 == 0 {
                if !(9000..=9200).contains(&self.actor.category)
                    || m.combat
                        .object(self.actor.target)
                        .is_some_and(|o| o.life >= 1.0)
                {
                    self.voice(data, m, 20, timer);
                }
                self.actor.action_flags2 |= 0x400000;
            }
        }
        self.actor.action_flags = 0x8000;
        self.actor.behavior_state = 0;
        self.actor.target_distance = 10000000.0;
        self.model.render_flags |= 0x80080;
        if self.actor.control_type != 0 {
            m.hit_events.push(HitEvent::LifeGauge {
                actor: self.actor.id,
                reset: false,
            });
        } else {
            self.tech_camera(m, camera);
            self.actor.action_flags2 |= 0x800000;
        }
        self.start_fixed_fall(5.0, 0.2);
        self.actor.flags |= 0x40;
        self.change_motion(data, motion, 2)?;
        self.impact(m, true);
        self.actor.time = 0;
        self.actor.step = 1;
        Ok(())
    }

    pub(in crate::player) fn death(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        cutscene_status: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let primary = self.actor.control_type == 0;
        if self.actor.action == 0x20 {
            if self.actor.step == 0 {
                return self.start_death(data, m, timer);
            }
            if self.actor.step == 1 {
                if self.model.blending() {
                    return Ok(());
                }
                self.actor.step = 2;
            }
            if self.actor.step == 2 {
                if !primary {
                    self.actor.action_flags2 &= !0x800000;
                }
                self.actor.step = 3;
            }
            if self.actor.step == 3
                && self.model.frame > f32::from(data.resolve(self.selected_motion)?.end) * 0.5
            {
                self.actor.leave_hit_list(&mut m.combat, primary);
                self.actor.step = 4;
            }
        } else if self.actor.step == 0 {
            self.actor.think(6);
            self.actor.behavior_state = 1;
            self.actor.time = 0;
            self.start_fixed_fall(5.0, 0.2);
            m.mark_dead(&mut self.actor);
            self.actor.flags |= 0x40;
            self.actor.leave_hit_list(&mut m.combat, primary);
            self.actor.step = 1;
            return Ok(());
        }
        self.dead_loop(data, m, cutscene_status, timer)
    }

    fn settle(&mut self, m: &mut Mission) {
        self.end_fixed_fall();
        let c = &mut self.actor;
        if c.action_flags2 & 0x4000000 == 0 {
            let position = self.model.bone_position(20);
            m.particles.kill_blood(c.id, &self.model);
            self.effects.push(Effect::Hit {
                id: 55,
                position: Some(position),
                direction: Some(self.model.rotation),
            });
            self.sounds.push(45);
            m.hit_events.push(HitEvent::GroundEffect {
                kind: 55,
                position: position.with_y(c.stage_position.y - 1.0),
            });
            self.sounds.push(46);
            c.action_flags2 |= 0x4000000;
        }
        c.behavior_state = 0;
        c.target_distance = 10000000.0;
        self.model.render_flags |= 0x80080;
        if matches!(c.category, 1000..9000 | 100) {
            m.combat.corpses.enter(c.id);
            m.hit_events.push(HitEvent::Corpse(c.id));
        }
        c.status_delay = 60;
        c.time = 2;
        for channel in [0, 1] {
            self.events.push(Event::AnimateShape {
                channel,
                animation: 2,
            });
        }
        c.flags |= 0x40;
        c.leave_hit_list(&mut m.combat, c.control_type == 0);
    }

    pub(in crate::player) fn dead_loop(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        cutscene_status: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let primary = self.actor.control_type == 0;
        if self.actor.time == 0 {
            m.end_poison(&mut self.actor);
            self.actor.action_flags |= 0x8000;
            self.actor.drop_step = 0;
            self.actor.time = 1;
        }
        if self.actor.time == 1 {
            if matches!(self.fixed_fall(), FallEnd::Ground) {
                self.settle(m);
            }
            if self.model.frame > f32::from(data.resolve(self.selected_motion)?.end) * 0.66 {
                self.drop_items(m, timer)?;
            }
            return Ok(());
        }
        if self.actor.time == 2 {
            if !self.drop_items(m, timer)? {
                return Ok(());
            }
            if !primary && m.episode < 18 && self.actor.flags & 0x400000 == 0 {
                let item = match data.character(&self.actor).weapon {
                    20 => Some(10085),
                    19 => Some(10086),
                    25 => Some(10087),
                    _ => None,
                };
                if let Some(item) = item {
                    let position = self.model.bone_position(1);
                    m.items
                        .drop_weapon(&self.actor, item, position, &mut m.combat)?;
                    m.hit_events.push(HitEvent::DropWeapon {
                        actor: self.actor.id,
                        item,
                        position,
                    });
                    self.actor.flags |= 0x400000;
                }
            }
            self.actor.time = 3;
        }
        if self.actor.time == 3 {
            let delay = self.actor.status_delay;
            self.actor.status_delay = delay.wrapping_sub(1);
            if delay > 0 {
                return Ok(());
            }
            self.actor.time = 4;
        }
        if self.actor.time == 4 {
            self.actor.flags &= 0x7cfcffff;
            if primary && self.actor.flags & 0x10000000 == 0 && self.actor.inventory.scatter(10036)
            {
                self.actor.change_action(0x65);
                return Ok(());
            }
            self.actor.action_flags2 |= 0x40000000;
            self.actor.time = 5;
        }
        match self.actor.time {
            5 => {
                if primary {
                    m.call_win_pose(&self.actor, cutscene_status);
                }
                self.actor.time = 6;
            }
            6 => {
                if primary {
                    if !m.win_pose_done() {
                        return Ok(());
                    }
                    self.tech_camera(m, 41);
                }
                self.actor.action_flags |= 0x20;
                self.actor.time = 7;
            }
            7 => {
                if self.actor.action_flags2 & 0x4000 == 0 {
                    self.action_facing = 0.0;
                    self.actor.rebound_facing = 0.017453292;
                    self.actor.status_delay = 300;
                    self.actor.time = 100;
                } else {
                    self.actor.time = 8;
                }
            }
            8 | 9 => {
                if self.actor.time == 8 {
                    if self.actor.action_flags & 4 == 0 {
                        return Ok(());
                    }
                    self.actor.action_flags2 = (self.actor.action_flags2 | 0x40) & !0x4000;
                    self.air.speed = 0.0;
                    self.actor.time = 9;
                }
                self.actor.item_evasion_cooldown = 0;
                if self.actor.action_flags2 & 0x80 != 0 {
                    self.actor.action_flags2 &= !0xc0;
                    self.actor.action_flags &= !4;
                    self.actor.time = 7;
                } else {
                    self.air.speed += 0.8;
                    self.actor.movement.y += self.air.speed;
                }
            }
            100 if self.actor.motion == 208 => {
                self.actor.movement.y = sin_cos(self.action_facing).0 * 0.1;
                self.action_facing = wrap(self.action_facing + self.actor.rebound_facing);
                self.actor.action_flags2 |= 0x10000000;
                self.actor.status_delay = self.actor.status_delay.wrapping_sub(1);
                if self.actor.status_delay <= 0 {
                    m.hit_events.push(HitEvent::GroundEffect {
                        kind: 146,
                        position: self.model.bone_position(1),
                    });
                    self.actor.status_delay = 360;
                }
            }
            _ => (),
        }
        Ok(())
    }
}
