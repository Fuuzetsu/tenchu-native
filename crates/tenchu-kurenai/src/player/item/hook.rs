use super::{HitEvent, Mission, Player, Resources};
use crate::{
    Stage,
    input::{R1, SQUARE, TRIANGLE},
    items::Anchor,
    math::{between, normalized},
    player::View,
};
use glam::Vec3;
use tenchu_assets::Result;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Grapple {
    pub anchor: Anchor,
    pub short: bool,
    pub pull_target: Vec3,
    pub(super) height: f32,
    camera_yaw: f32,
}

impl Player {
    fn equip_hook(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let water = self.actor.action_flags & 0x20000000 != 0;
        self.camera_action = 0x24;
        self.actor.action_flags = if water {
            0x200020000000
        } else {
            0x200000000000
        };
        let id = m.items.held(&self.actor, &data.items, 0x2710, 7)?;
        if water {
            m.items.item_mut(id).unwrap().mode = 9;
        }
        self.item.held = Some(id);
        self.item.motion = if water { 0xd1 } else { 0x81 };
        self.item.saved_motion = if water { 0xd2 } else { 0x82 };
        self.model.hold(true);
        self.change_motion(data, self.item.motion, self.item.blend)?;
        m.hit_events.push(HitEvent::Sound(self.actor.id, 10));
        self.item.grapple.short = false;
        self.item.grapple.anchor.kind = self.item.code;
        self.action_facing = 0.;
        self.air.steer_delay = 0;
        self.actor.step = 1;
        Ok(())
    }

    fn cast(&mut self, stage: &Stage, m: &mut Mission) -> Result<()> {
        let hand = self.model.bone_position(9);
        let origin = self.actor.stage_position.with_y(hand.y);
        let g = &mut self.item.grapple;
        let delta = g.anchor.point - self.actor.stage_position;
        g.short = delta.x * delta.x + delta.z * delta.z <= 22500.;
        let hook = self
            .item
            .held
            .and_then(|id| m.items.item_mut(id))
            .ok_or("Kurenai hook missing at launch")?;
        hook.launch_hook(stage, hand, origin, &mut g.anchor, g.short, g.camera_yaw);
        m.hit_events.push(HitEvent::Sound(self.actor.id, 0x54));
        self.camera_dummy_height = Some(self.actor.stage_position.y);
        self.actor.step = 5;
        Ok(())
    }

    fn hook_status(&mut self, m: &mut Mission) {
        let mut hook = self.item.held.and_then(|id| m.items.item_mut(id));
        if let Some(hook) = hook.as_mut()
            && hook.body.flags & 0x4000 != 0
            && self.motion_end()
        {
            self.model.hold(false);
            self.actor.action_flags = (self.actor.action_flags & !0x200000000000) | 0x80;
            self.actor.change_action(0x64);
            hook.user_action = 0x64;
            if self.actor.action_flags & 0x20000000 != 0
                && self.item.grapple.anchor.point.y > self.actor.stage_position.y - 100.
            {
                self.camera_action = 0;
                self.actor.step = 6;
                return;
            }
        } else if hook.is_none_or(|h| h.hook_failed()) {
            self.model.hold(false);
            self.kill_held(m);
            self.camera_action = 0;
            self.actor.step = 6;
            return;
        }
        self.item_turn();
    }

    pub(super) fn hook_action(
        &mut self,
        data: &Resources,
        stage: &Stage,
        view: View,
        m: &mut Mission,
    ) -> Result<()> {
        let delta = view.target - view.eye;
        let direction = normalized(delta);
        let can_aim = direction.y.atan2(1.) < -0.10471976;
        let mut hit = false;
        match self.actor.step {
            0 => return self.equip_hook(data, m),
            1 => {
                if self.motion_end() {
                    self.actor.step = 2;
                }
            }
            2 => {
                let frames = self.air.steer_delay;
                self.air.steer_delay += 1;
                if frames >= 8 {
                    self.actor.step = 3;
                }
            }
            3 => {
                if can_aim && let Some(hook) = self.item.held.and_then(|id| m.items.item_mut(id)) {
                    hit = hook.aim_hook(
                        stage,
                        self.model.bone_position(9),
                        view.target,
                        direction,
                        &mut self.item.grapple.anchor,
                    );
                }
                if self.input.buttons.held & TRIANGLE == 0 {
                    self.item.grapple.camera_yaw = view.yaw;
                    if hit {
                        self.change_motion(data, self.item.saved_motion, 0)?;
                        self.wall.camera = self.actor.rotation.y;
                        self.aim_turn(between(delta.x, delta.z, 0.));
                        self.actor.step = 4;
                    } else {
                        self.actor.step = 6;
                    }
                    return Ok(());
                }
            }
            4 => {
                if self.motion_event & 1 != 0 || self.motion_end() {
                    self.cast(stage, m)?;
                }
                self.item_turn();
                return Ok(());
            }
            5 => {
                self.hook_status(m);
                return Ok(());
            }
            6 | 7 => {
                if self.actor.step == 7 {
                    if !self.motion_end() {
                        return Ok(());
                    }
                    self.camera_action = 0;
                }
                self.kill_held(m);
                self.model.hold(false);
                if self.actor.action_flags & 0x20000000 != 0 {
                    self.actor.change_action(0x5b);
                } else {
                    self.neutral_motion(data, 4, 4)?;
                }
                return Ok(());
            }
            _ => (),
        }
        if self.actor.step < 4 && self.input.buttons.buffered & (R1 | SQUARE) != 0 {
            self.model.hold(false);
            self.kill_held(m);
            self.actor.step = 6;
        }
        if self.actor.step == 3 && can_aim {
            self.reticle = Some(hit);
        }
        Ok(())
    }
}
