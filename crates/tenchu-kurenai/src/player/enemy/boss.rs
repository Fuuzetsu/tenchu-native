use super::{Actor, HitEvent, Mission, Resources, Result};

impl Actor {
    pub(super) fn bs04_crouch(&mut self, data: &Resources) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.flags |= 0x30000;
            self.model.hold(true);
            self.change_motion(data, 0x6a, 4)?;
            self.actor.action_flags = 2;
            self.actor.action_flags2 &= !8;
            self.actor.status_delay = 60;
            self.actor.step = 1;
        }
        self.actor.status_delay = self.actor.status_delay.wrapping_sub(1);
        if self.actor.status_delay < 0 {
            self.neutral_motion(data, 4, 4)?;
        }
        Ok(())
    }

    pub(super) fn bs04_event(
        &mut self,
        data: &Resources,
        player: &mut Actor,
        m: &mut Mission,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(6);
                self.change_motion(data, 0x90, 0)?;
                self.model.lod = 0;
                self.actor.action_flags2 |= 0x800000;
                self.tech_camera(m, 0x35);
                let c = &mut self.actor;
                m.master.play_stop = Some((c.id, c.action));
                m.enemy_control |= 0x20;
                m.game.flags |= 1;
                c.guard.mode = 46;
                m.hit_events.push(HitEvent::Effect {
                    actor: c.id,
                    kind: 0x66,
                    position: c.stage_position,
                    angles: c.rotation,
                });
                m.enemy_control &= !0x10;
                self.model.hold(true);
                c.step = 1;
            }
            1 if self.motion_end() => return self.neutral_motion(data, 8, 8),
            _ => (),
        }
        player.actor.action_flags2 |= 0x100000000000;
        Ok(())
    }
}
