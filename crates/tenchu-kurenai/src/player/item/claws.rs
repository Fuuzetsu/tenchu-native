//! Player_TekagiCheck selects the claws while airborne. This bypasses
//! the normal item menu, item-use score and inventory consumption.
use super::{Mission, Player, Resources, Stage};
use crate::{
    collision::enemy_eyes,
    combat::Combat,
    input::{SQUARE, TRIANGLE},
    math::{between, normalized, sin_cos, wrap},
    player::lock,
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::Result;

impl Player {
    pub(in crate::player) fn try_claws(&mut self, stage: &Stage) -> bool {
        let actor = &mut self.actor;
        if actor.action_flags2 & 0x20480 != 0x400
            || self.climb_stamina <= 0
            || actor.definition != 1
            || actor.inventory.count(0x274e) == 0
            || self.input.buttons.held & TRIANGLE == 0
            || actor.action_flags & 0x40 != 0
        {
            return false;
        }
        let origin = actor.stage_position - Vec3::Y * 120.;
        let facing = wrap(wrap(crate::math::atan2(
            actor.wall_normal.x,
            actor.wall_normal.z,
        )));
        let (s, c) = sin_cos(facing);
        let probe = Vec3::new(-s, 0., -c) * (25. + actor.radius);
        if enemy_eyes(stage, origin, probe, 0x840000, 0x8000) {
            return false;
        }
        self.action_facing = facing;
        self.item.blend = 0;
        self.set_item_code(0x274e);
        self.actor.think(6);
        self.actor.change_action(0x61);
        self.actor.action_flags2 |= 0x10;
        true
    }

    fn claw_target(&self, combat: &Combat) -> Option<Vec3> {
        let facing = wrap(self.actor.rotation.y + PI);
        // The kick takes the first accepted hit-list entry, without ranking it.
        let target = combat.targets_for(self.actor.id).find(|t| {
            if lock::check(&self.actor, t, 360000.).is_none() {
                return false;
            }
            let d = t.position - self.actor.position;
            wrap(between(d.x, d.z, 0.) - facing).abs() < 1.2217305
        })?;
        Some(combat.poses.get(&target.id)?.bones[1].w_axis.truncate())
    }

    pub(super) fn claws(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let held = self.input.buttons.held & TRIANGLE != 0;
        match self.actor.step {
            0 => {
                self.actor.think(1);
                self.actor.action_flags = 0x4000000004;
                self.actor.action_flags2 = (self.actor.action_flags2 | 8) & !0x1c0;
                self.item.frames = 5;
                self.start_climb_warning(self.item.frames);
                m.items.held(&self.actor, &data.items, 0x274e, 7)?;
                self.set_yaw(self.action_facing);
                self.change_motion(data, 0xe6, 0)?;
                self.model.hold(true);
                self.wall.camera = wrap(self.actor.rotation.y + PI);
                self.actor.step = 1;
                return Ok(());
            }
            1 => {
                if self.motion_end() {
                    self.camera_action = 0x14;
                    self.change_motion(data, 0xe7, 0)?;
                    self.model.hold(false);
                    self.actor.step = 2;
                }
                return Ok(());
            }
            2 => {
                self.climb_stamina -= self.item.frames;
                if self.climb_stamina < 0 || !held {
                    self.item.frames = 8;
                    self.vibrate(m, crate::input::Pulse::Grip, 0, 0, 1);
                    self.actor.step = if self.climb_stamina < 0 { 4 } else { 3 };
                } else {
                    self.climb_warning(m);
                }
            }
            // Re-gripping does not restore the original stamina drain.
            3 if held && self.climb_stamina > 0 => self.actor.step = 2,
            3 | 4 => {
                self.item.frames -= 1;
                if self.item.frames <= 0 {
                    self.change_motion(data, 0xe8, 0)?;
                    self.model.hold(true);
                    self.actor.step = 5;
                    return Ok(());
                }
            }
            5 => {
                if self.motion_end() {
                    self.actor.action_flags2 |= 0x40;
                    self.actor.motion = 0x45;
                    self.actor.action_flags = 4;
                    self.actor.change_action(0x19);
                    self.camera_action = 6;
                }
                return Ok(());
            }
            10 => {
                if self.motion_end() {
                    self.change_motion(data, 0x93, 0)?;
                    self.actor.action_flags = 4;
                    self.actor.step = 11;
                }
                return Ok(());
            }
            11 => {
                if self.motion_end() {
                    self.change_motion(data, 0x94, 0)?;
                    self.actor.action_flags = 0x14;
                    self.actor.action_flags2 |= 0x40;
                    self.model.hold(false);
                    self.move_speed = 8.;
                    self.actor.step = 12;
                }
                return Ok(());
            }
            12 => {
                if self.jump_end() {
                    self.change_motion(data, 0x95, 0)?;
                    self.model.hold(true);
                    self.actor.step = 13;
                } else {
                    self.actor.movement = self.item.kick * self.move_speed;
                    self.move_speed = if self.move_speed <= 45. {
                        self.move_speed + 0.8
                    } else {
                        45.
                    };
                }
                return Ok(());
            }
            13 => {
                if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
                return Ok(());
            }
            _ => (),
        }
        if self.input.buttons.buffered & SQUARE != 0 {
            self.item.kick = if let Some(target) = self.claw_target(&m.combat) {
                let mut direction = normalized(target - self.actor.stage_position);
                if direction.y < 0.5 {
                    direction.y = 0.5;
                }
                self.set_yaw(wrap(crate::math::atan2(-direction.x, -direction.z) + PI));
                direction
            } else {
                let (s, c) = sin_cos(self.actor.rotation.y);
                normalized(Vec3::new(s, 2., c))
            };
            self.change_motion(data, 0x92, 0)?;
            self.model.hold(true);
            self.vibrate(m, crate::input::Pulse::Grip, 0, 0, 1);
            self.actor.step = 10;
        }
        Ok(())
    }
}
