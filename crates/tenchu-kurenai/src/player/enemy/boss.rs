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
        mut other: Option<super::OtherHero<'_>>,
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
                m.camera_flags |= 0x10;
                if let Some(hero) = &mut other {
                    // Reserve both views. Only the requester initiates
                    // the shared fade when the motion ends.
                    *hero.camera_flags |= 0x10;
                }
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
        for hero in [Some(player), other.map(|hero| hero.player)]
            .into_iter()
            .flatten()
        {
            hero.actor.action_flags2 |= 0x100000000000;
        }
        Ok(())
    }
}

impl Actor {
    pub(super) fn hold_player(
        &mut self,
        roster: &super::Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<()> {
        let id = self
            .actor
            .damage
            .target
            .ok_or("Missing Kurenai hold target")?;
        let partner = roster
            .actor(Some(id), player)
            .ok_or("Missing Kurenai hold partner")?;
        let end = partner.actor.action != 0x43;
        if self.actor.step == 0 {
            self.actor.think(11);
            if partner.actor.step == 0 {
                return Ok(());
            }
            self.actor.step = 1;
        }
        if matches!(self.actor.step, 2 | 3) && m.primary_pressed != 0 {
            self.actor.hold_frames = self.actor.hold_frames.wrapping_sub(4);
        }
        let step = self.actor.step;
        match step {
            1 => {
                m.hit_events.push(HitEvent::Communication {
                    sender: self.actor.id,
                    target: None,
                    kind: 11,
                    frames: 120,
                });
                self.camera_action = 0;
                self.model.hold(true);
                self.align_throw(m, id, false)?;
                self.actor.begin_pair(m, id);
                self.actor.flags |= 0x40;
                self.change_motion(data, 166, 0)?;
                self.actor.hold_partner = (0..roster.slot_count())
                    .rev()
                    .filter_map(|slot| roster.get(slot))
                    .find(|e| e.unit.actor.definition == 7)
                    .map(|e| e.unit.actor.id);
                self.actor.hold_frames = 300;
                self.actor.step = 2;
            }
            2 => {
                if partner.actor.action == 0x48 {
                    self.actor.change_action(0x49);
                } else if end {
                    self.neutral_motion(data, 4, 4)?;
                } else if self.motion_end() {
                    self.actor.end_pair(m, false);
                    self.actor.position = partner.model.translation;
                    self.model.set_position(self.actor.position);
                    self.change_motion(data, 170, 0)?;
                    self.model.hold(false);
                    self.actor.step = 3;
                }
            }
            3 => {
                self.actor.hold_frames = self.actor.hold_frames.wrapping_sub(1);
                // Both bosses are present in every authored layout. F1 can
                // remove the supporting actor or reuse its slot mid-hold.
                if self.actor.hold_frames >= 0
                    && !end
                    && let Some(ally) = roster.actor(self.actor.hold_partner, player)
                    && ally.actor.definition == 7
                {
                    if self.actor.target.is_some() {
                        let d = self.actor.position - ally.actor.position;
                        let angle = crate::math::wrap(
                            crate::math::wrap(crate::math::atan2(d.x, d.z)) - self.actor.rotation.y,
                        );
                        let max = data.character(&self.actor).turn;
                        self.turn(angle.clamp(-max, max));
                    }
                    m.hit_events.push(HitEvent::Communication {
                        sender: self.actor.id,
                        target: None,
                        kind: 14,
                        frames: 10,
                    });
                } else {
                    self.change_motion(data, 172, 0)?;
                    self.model.hold(true);
                    self.actor.step = 4;
                }
            }
            4 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }
}
