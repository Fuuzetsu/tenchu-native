use super::{
    ActorResponse, Effect, FallEnd, HitEvent, Mission, Player, Resources, Result, Stage, wrap,
};

impl Player {
    pub(in crate::player) fn hero_receiver(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let id = self
            .actor
            .damage
            .source
            .ok_or("Missing Kurenai grab source")?;
        let ayame = matches!(self.actor.damage.target_motions, Some(1 | 11 | 13 | 14));
        if self.actor.step == 0 {
            let source = m
                .combat
                .partner(id)
                .ok_or("Missing Kurenai attacker state")?;
            self.actor.think(12);
            if ayame {
                self.actor.action_flags = 0x2000;
            } else {
                self.camera_action = 0;
                self.actor.action_flags = 0x2004;
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x800018) & !0x100;
                self.actor.flags |= 0x40;
                self.model.hold(true);
            }
            let d = self.actor.stage_position - source.stage_position;
            self.action_facing = wrap(d.x.atan2(d.z));
            self.set_yaw(self.action_facing);
            if ayame {
                self.actor.action_flags2 = (self.actor.action_flags2 | 0x18) & !0x800000;
            }
            self.target_motion(data, 187, 0)?;
            if ayame {
                self.actor.flags |= 0x40;
                self.model.hold(true);
                self.camera_dummy_height = Some(self.actor.stage_position.y);
                self.camera_action = 0;
            } else {
                self.actor.paired_motion = 0;
                self.air.steer_delay = 0;
                self.actor.drop_step = 0;
            }
            self.start_fixed_fall(0.77, 0.2);
            self.actor.step = 1;
            return Ok(());
        }
        if self.actor.step == 1 && self.escape_grab(data, m, timer)? {
            return Ok(());
        }
        if ayame {
            if self.actor.step == 4 {
                return self.stand_up(data, stage, m, m.game.cutscene_status, timer);
            }
            self.ayame_receiver(data, m, id, timer)
        } else {
            if self.actor.step == 2 {
                return self.stand_up(data, stage, m, m.game.cutscene_status, timer);
            }
            self.rin_receiver(data, m, id, timer)
        }
    }

    fn rin_receiver(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.grab_released(data, m, id, 0x42)? {
            return Ok(());
        }
        let request = self.actor.paired_motion;
        if matches!(request, 1 | 2) {
            self.set_yaw(self.model.rotation.y);
            self.target_motion(data, if request == 1 { 189 } else { 191 }, 0)?;
            self.model.set_position(self.actor.position);
            self.air.steer_delay = request.into();
            self.actor.paired_motion = 0;
        }
        if self.motion_event & 0x40 != 0 {
            let mut damage = 15.;
            if let Some(other) = m.combat.partner_mut(id) {
                let cut = other.action_flags2 & 0x200000000 != 0;
                other.action_flags2 &= !0x200000000;
                if cut {
                    m.cut_player(data);
                    m.hit_events.push(HitEvent::StealthCut(0, 0));
                    let position = self.model.bone_position(10);
                    m.particles.kill_blood(self.actor.id, &self.model);
                    self.effects.push(Effect::Hit {
                        id: 55,
                        position: Some(position),
                        direction: Some(self.model.rotation),
                    });
                    self.sounds.push(45);
                    m.hit_events.push(HitEvent::GroundEffect {
                        kind: 55,
                        position: position.with_y(self.actor.stage_position.y - 1.),
                    });
                    self.sounds.push(46);
                    damage = 100.;
                }
                m.actor_response(id, ActorResponse::ClearThrow);
            }
            self.actor.hold_damage(m, damage, timer);
            m.hit_events.push(HitEvent::LifeGauge {
                actor: self.actor.id,
                reset: false,
            });
            self.motion_event &= !0x40;
        }
        if matches!(self.fixed_fall(), FallEnd::Ground) {
            self.actor.action_flags |= 0x810000;
            self.change_motion(data, 182, 0)?;
            self.end_fixed_fall();
            if self.actor.life < 1. && self.air.steer_delay == 2 {
                self.actor.change_action(0x21);
                self.actor.action_flags = 0x8000;
            } else {
                self.start_fixed_fall(0.77, 0.2);
                self.knockdown.stand = 64;
                self.knockdown.delay = 0;
                self.actor.step = 2;
            }
        }
        Ok(())
    }

    fn ayame_receiver(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            1 | 2 => {
                if self.actor.step == 1 && self.model.index >= 54 {
                    let source = m.combat.partner(id).copied();
                    m.lose_life(&mut self.actor, 10., source.as_ref(), 0, timer);
                    if self.actor.control_type != 0 {
                        m.hit_events.push(HitEvent::LifeGauge {
                            actor: self.actor.id,
                            reset: false,
                        });
                    }
                    self.actor.step = 2;
                }
                if self.grab_released(data, m, id, 0x42)? {
                    return Ok(());
                }
                if matches!(self.fixed_fall(), FallEnd::Ground) {
                    self.end_fixed_fall();
                    self.model.hold(true);
                    self.target_motion(data, 189, 0)?;
                    self.start_fixed_fall(0.77, 0.2);
                    self.actor.step = 3;
                }
            }
            3 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.actor.flags |= 8;
                self.change_motion(data, 63, 0)?;
                self.actor.action_flags2 &= !0x800000;
                self.actor.action_flags = 0x810400;
                self.knockdown.delay = 60;
                self.knockdown.set_down(true);
                self.actor.time = 0;
                self.actor.step = 4;
            }
            13 => self.neutral_motion(data, 16, 16)?,
            _ => (),
        }
        Ok(())
    }
}
