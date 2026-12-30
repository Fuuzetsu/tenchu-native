use super::{Player, Resources};
use crate::{
    Stage,
    input::{CIRCLE, R1},
    math::wrap,
    mission::{ActorResponse, HitEvent, Mission, grab_blocked},
};
use tenchu_assets::Result;

impl Player {
    pub(super) fn try_carry(&mut self, stage: &Stage, m: &mut Mission) -> bool {
        let c = &mut self.actor;
        if self.input.buttons.buffered & CIRCLE == 0 || !c.can_carry {
            return false;
        }
        let corpse = m.combat.corpses.ids().find(|id| {
            if !m.combat.rooms.can_target(c.id, *id) {
                return false;
            }
            let (Some(body), Some(pose)) = (m.combat.corpse(*id), m.combat.poses.get(id)) else {
                return false;
            };
            // A prior player can have claimed it this field. The corpse
            // task removes it from the registry later and re-enters at step 6.
            if (body.action == 0x41 && body.step == 0)
                || !body.human()
                || matches!(body.category, 5100..9000 | 9300)
                || body.action_flags2 & 0x40000000 == 0
                || body.action_flags & 0x20000000 != 0
            {
                return false;
            }
            let d = body.position - c.position;
            let reach = c.radius + body.radius;
            d.y.abs() <= 20.
                && d.x * d.x + d.z * d.z <= reach * reach
                && !grab_blocked(
                    stage,
                    c.stage_position,
                    c.radius,
                    pose.bones[1].w_axis.truncate(),
                )
        });
        let Some(id) = corpse else { return false };
        c.change_action(0x40);
        c.damage.target = Some(id);
        c.damage.source = Some(c.id);
        m.actor_response(
            id,
            ActorResponse::Carry {
                source: c.id,
                definition: c.definition,
            },
        );
        true
    }

    pub(super) fn carry(&mut self, data: &Resources, m: &mut Mission, cutscene: u32) -> Result<()> {
        let id = self
            .actor
            .damage
            .target
            .ok_or("Missing Kurenai carried body")?;
        if self.actor.step == 0 {
            self.actor.think(6);
            self.actor.action_flags = 0x40000000;
            if m.combat.corpse(id).is_none_or(|t| t.step == 0) {
                return Ok(());
            }
            m.hit_events.push(self.actor.sound_event(0x53));
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            m.hit_events.push(HitEvent::ForgetCorpse(id));
            self.camera_action = 0;
            self.actor.action_flags2 |= 8;
            let pose = m
                .combat
                .poses
                .get(&id)
                .ok_or("Missing Kurenai corpse pose")?;
            self.actor.position = pose.translation;
            self.model.set_position(self.actor.position);
            self.set_yaw(wrap(pose.object_yaw));
            self.change_motion(data, 0xd3, 2)?;
            self.model.hold(true);
            self.actor.begin_pair(m, id);
            self.set_facing_aligned(false);
            self.actor.step = 2;
            return Ok(());
        }
        if self.actor.step == 2 {
            if !self.motion_end() {
                return Ok(());
            }
            self.actor.step = 3;
        }
        if self.actor.step == 3 {
            self.change_motion(data, 0xd9, 2)?;
            self.model.hold(false);
            self.actor.step = 4;
        }
        match self.actor.step {
            4 if self.input.level != 0 => {
                self.change_motion(data, 0xd7, 0)?;
                self.actor.step = 5;
            }
            5 => {
                if m.combat.corpse(id).is_none_or(|t| t.action != 0x41) {
                    self.actor.step = 7;
                } else if self.input.level == 0 {
                    self.actor.step = 3;
                } else {
                    self.turn(
                        wrap(self.move_direction - self.actor.rotation.y)
                            .clamp(-0.08726646, 0.08726646),
                    );
                    self.add_movement(self.actor.rotation.y, 2.4);
                }
            }
            6..=8 => {
                if self.actor.step != 8 && !self.motion_end() {
                    return Ok(());
                }
                self.actor.flags &= !0x40;
                self.change_motion(data, 0x6a, 2)?;
                self.actor.change_action(8);
                return Ok(());
            }
            _ => (),
        }
        if self.input.buttons.held & (CIRCLE | R1) != CIRCLE | R1 || cutscene & 0x200 != 0 {
            self.model.hold(true);
            self.change_motion(data, 0xd5, 0)?;
            self.actor.action_flags &= !0x40000000;
            self.actor.step = 6;
        }
        Ok(())
    }

    pub(super) fn carried(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        carrier: &Player,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let source = &carrier.actor;
        match self.actor.step {
            0 => {
                self.actor.think(6);
                self.camera_action = 0;
                m.combat.corpses.delete(self.actor.id);
                self.actor.position = source.stage_position;
                self.model.set_position(self.actor.position);
                self.actor.action_flags = 0x40000020;
                self.actor.action_flags2 |= 0x800018;
                self.actor.flags |= 0x40;
                self.model.hold(true);
                self.action_facing = wrap(source.rotation.y);
                self.set_yaw(self.action_facing);
                self.target_motion(data, 0xd4, 2)?;
                self.start_fixed_fall(0.77, 0.2);
                self.actor.step = 1;
            }
            1 if source.action != 0x40 => {
                self.actor.action_flags &= !0x40000000;
                self.target_motion(data, 0xd6, 0)?;
                self.actor.action_flags |= 4;
                self.actor.end_pair(m, false);
                self.model.hold(true);
                self.actor.step = 5;
            }
            1 => {
                self.set_yaw(source.rotation.y);
                self.actor.movement += source.position - self.actor.position;
                let motion = match source.motion {
                    0xd9 | 0xd7 => {
                        self.model.hold(false);
                        source.motion + 1
                    }
                    0xd5 => {
                        self.model.hold(true);
                        self.actor.action_flags = (self.actor.action_flags & !0x40000000) | 4;
                        self.actor.step = 5;
                        0xd6
                    }
                    _ => self.actor.motion,
                };
                if self.actor.motion != motion {
                    self.target_motion(data, motion, 0)?;
                }
            }
            5 | 6 => {
                if self.actor.step == 5 {
                    if self.model.frame < f32::from(data.resolve(self.selected_motion)?.end) * 0.5 {
                        return Ok(());
                    }
                    self.actor.end_pair(m, false);
                    self.start_fixed_fall(1., 0.2);
                    self.actor.time = 0;
                    self.actor.action_flags &= !0x40000000;
                    self.actor.step = 6;
                }
                self.dead_loop(data, m, m.game.cutscene_status, timer)?;
            }
            _ => (),
        }
        Ok(())
    }
}
