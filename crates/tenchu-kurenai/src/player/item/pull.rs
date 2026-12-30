use super::{Control, Mission, Player, Resources};
use crate::{
    Stage,
    collision::player_hit_point,
    input::TRIANGLE,
    math::{between, normalized, sin_cos, wrap},
};
use glam::Vec3;
use tenchu_assets::Result;

impl Player {
    fn rope_forward(&self) -> Vec3 {
        let (s, c) = sin_cos(self.actor.rotation.y);
        Vec3::new(-s, 0., -c)
    }

    // Player_RopeMoveHoldCheck backs away from the roof after a head
    // impact. This uses bone 4, independent of the anchor and hand probes.
    pub(in crate::player) fn catch_overhang(&mut self, stage: &Stage, game_flags: u32) -> bool {
        let bone = self.model.bone_position(4);
        let forward = self.rope_forward();
        let origin = (bone - forward * 40.).with_y(bone.y.min(self.actor.stage_position.y) - 60.);
        let delta = (forward * 120.).with_y(90.);
        self.actor
            .hold_probe(stage, &self.model, origin, delta, game_flags)
    }

    fn reach_ledge(&mut self, stage: &Stage, game_flags: u32) {
        let g = &self.item.grapple;
        let anchor = g.anchor.point;
        let forward = self.rope_forward();
        let (height, reach, down) = if g.short {
            (150., 40., 200.)
        } else {
            (100., 30., 150.)
        };
        if (self.model.bone_position(11) - anchor).length_squared() <= 14400.
            && self.actor.hold_probe(
                stage,
                &self.model,
                anchor + forward * 20. - Vec3::Y * height,
                (forward * reach).with_y(down),
                game_flags,
            )
        {
            return;
        }
        self.actor.step = 5;
    }

    fn release_rope(&mut self, data: &Resources, jump: bool) -> Result<()> {
        let c = &mut self.actor;
        c.movement += (c.stage_position - c.position).with_y(0.);
        if !jump {
            c.action_flags2 &= !0x10;
            c.action_flags = (c.action_flags | 4) & !0x80;
            c.rotation.x = 0.;
            self.model.set_direction(c.rotation);
        }
        c.movement.y +=
            self.item.grapple.height - (self.model.bone_position(1).y - c.stage_position.y);
        if jump {
            c.flags |= 8;
            self.change_motion(data, 0x4a, 0)?;
            self.actor.change_action(0x17);
            self.actor.rotation.x = 0.;
            self.actor.action_flags2 = (self.actor.action_flags2 | 0x800) & !0x2000000;
        } else {
            self.change_motion(data, 0x45, 2)?;
            self.actor.change_action(0x19);
            self.actor.action_flags2 |= 0x40;
        }
        Ok(())
    }

    fn pull_step(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        game_flags: u32,
    ) -> Result<()> {
        self.air.steer_delay = self.air.steer_delay.wrapping_add(1);
        if self.air.steer_delay >= 10
            && self.input.buttons.buffered & TRIANGLE != 0
            && player_hit_point(stage, self.actor.stage_position, 70.).is_none()
        {
            self.release_rope(data, true)?;
            m.hit_events.push(self.actor.sound_event(0x55));
            return Ok(());
        }
        let target = self.item.grapple.pull_target;
        let direction = normalized(target - self.model.bone_position(11));
        let step = direction * 20.;
        if let Some(id) = self.item.held
            && let Some(hook) = m.items.action_item(self.actor.id, Some(id))?
        {
            hook.body.velocity = step;
        }
        if self.actor.action_flags2 & 0x400 != 0 {
            let delta = self.item.grapple.anchor.point - self.actor.stage_position;
            self.set_yaw(between(delta.x, delta.z, 0.));
            self.actor.rotation.x = wrap(crate::math::acos(-direction.y));
            if wrap(self.actor.rotation.y - self.item.aim).abs() > std::f32::consts::FRAC_PI_6 {
                self.air.steer_delay = 5000;
            }
            let d = target - self.actor.stage_position;
            self.air.steer_delay += if d.x * d.x + d.z * d.z < self.actor.radius * self.actor.radius
            {
                1
            } else {
                4
            };
        }
        if self.actor.flags & 0x2000000 != 0 {
            self.actor.step = 6;
            return Ok(());
        }
        if step.y < -0.05 && self.air.steer_delay <= 480 {
            self.actor.movement += step;
            if self.model.bone_position(4).y > self.item.grapple.anchor.point.y {
                return Ok(());
            }
        }
        self.reach_ledge(stage, game_flags);
        Ok(())
    }

    fn pull_landing(&mut self, data: &Resources, stage: &Stage, game_flags: u32) -> Result<()> {
        if let Some(height) = player_hit_point(stage, self.actor.stage_position, 90.) {
            self.camera_action = 0;
            self.actor.action_flags &= !0x20000004;
            self.model.hold(true);
            self.change_motion(data, 0x49, 0)?;
            self.actor.rotation.x = 0.;
            self.model.set_direction(self.actor.rotation);
            self.actor.stage_position.y += height;
            self.model.set_position(self.actor.stage_position);
            self.actor.step = 10;
            return Ok(());
        }
        let origin = self.model.bone_position(9) - Vec3::Y * 100.;
        let delta = (self.rope_forward() * 100.).with_y(100.);
        if !self
            .actor
            .hold_probe(stage, &self.model, origin, delta, game_flags)
        {
            self.actor.step = 6;
            self.release_rope(data, false)?;
        }
        Ok(())
    }

    pub(in crate::player) fn pull_rope(
        &mut self,
        data: &Resources,
        stage: &Stage,
        control: Control,
        m: &mut Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.camera_action = 0x13;
                let anchor = self.item.grapple.anchor.point;
                let delta = anchor - self.actor.position;
                self.set_yaw(between(delta.x, delta.z, 0.));
                m.hit_events.push(self.actor.sound_event(0x56));
                self.actor.action_flags2 |= 0x2000040;
                self.change_motion(data, 0x83, 12)?;
                self.actor.action_flags |= 4;
                self.item.grapple.pull_target = anchor - self.rope_forward() * 50.;
                let direction = normalized(anchor - self.actor.position);
                self.item.aim = crate::math::acos(-direction.y);
                self.item.turn_speed = 0.34906584;
                self.set_attachment_return(
                    self.model.bone_position(1).y - self.actor.stage_position.y,
                );
                self.actor.step = 1;
            }
            1 => {
                self.actor.rotation.x += self.item.turn_speed;
                self.item.turn_speed *= 0.9;
                self.actor.action_flags2 |= 0x800;
                if self.actor.rotation.x >= self.item.aim {
                    self.actor.rotation.x = wrap(self.item.aim);
                    self.item.aim = self.actor.rotation.y;
                    self.actor.step = 2;
                }
            }
            2 if !self.model.blending() => {
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x100) & !0xc0;
                self.air.steer_delay = 0;
                self.actor.action_flags &= !0x20000000;
                self.actor.step = 3;
            }
            3 | 4 => {
                if self.actor.step == 3
                    && self
                        .camera_dummy_height
                        .is_some_and(|h| control.view.target.y < h)
                {
                    self.actor.action_flags2 &= !0x10;
                    self.actor.step = 4;
                }
                self.pull_step(data, stage, m, control.game_flags)?;
            }
            5 => self.pull_landing(data, stage, control.game_flags)?,
            6 => self.release_rope(data, false)?,
            10 if self.motion_end() => {
                self.actor.action_flags &= !0x80;
                self.actor.action_flags2 = (self.actor.action_flags2 & !0x2000000) | 0x800;
                self.actor.rotation.x = 0.;
                self.neutral_motion(data, 6, 6)?;
            }
            _ => (),
        }
        Ok(())
    }
}
