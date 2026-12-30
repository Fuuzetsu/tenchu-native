use super::{Actor, Enemy, HitEvent, Mission, Resources, Result, Roster};

impl Roster {
    pub(crate) fn bs04_alive(&self) -> bool {
        (0..self.slot_count())
            .filter_map(|slot| self.get(slot))
            .any(|e| e.unit.actor.definition == 6 && e.unit.actor.life > 1.)
    }
}

impl Actor {
    fn load_bowgun(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.action == 0x36 {
            self.item.held = Some(m.spread_item(&self.actor, &data.items, 0x276e)?);
        } else {
            let shot = m.items.held(&self.actor, &data.items, 0x276c, 5)?;
            if self.actor.action == 0x35 {
                m.items.item_mut(shot).unwrap().mode = 6;
            }
            self.item.held = Some(shot);
        }
        Ok(())
    }
}

impl Enemy {
    pub(super) fn bowgun(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let a = &mut self.unit;
        let action = a.actor.action;
        let (motion, rounds, voice) = match action {
            0x35 => (0x54, 3, 0x1c),
            0x36 => (0x57, 1, 0x1d),
            0x37 => (0x58, 5, 0x1e),
            _ => (0x5d, 1, 0),
        };
        let upper = action == 0x38;
        if a.actor.step == 0 {
            a.actor.think(9);
            a.actor.flags |= 0x30000;
            if !upper {
                m.hit_events.push(HitEvent::Communication {
                    sender: a.actor.id,
                    target: None,
                    kind: 1,
                    frames: 30,
                });
            }
            a.actor.action_flags = 0x10;
            a.actor.action_flags2 |= 8;
            a.change_motion(data, motion, 0)?;
            a.model.hold(true);
            a.actor.step = 1;
            if upper {
                a.prepare_shot(data, m, 0x276d, 5)?;
            }
            return Ok(());
        }
        if upper {
            if a.actor.step == 1 && a.model.index >= 24 {
                a.fire_shot(m)?;
                a.actor.step = 2;
            }
            if a.motion_end() {
                a.neutral_motion(data, 4, 4)?;
            }
            return Ok(());
        }
        let step = a.actor.step;
        match step {
            1 => {
                self.look_target(roster, player, 0.1);
                let a = &mut self.unit;
                if a.motion_end() {
                    a.change_motion(data, 0x55, 0)?;
                    a.actor.status_delay = rounds;
                    if action != 0x35
                        && let Some(sound) = m.voice_sound(&a.actor, data, voice, Some(1), timer)
                    {
                        m.hit_events.push(a.actor.sound_event(sound));
                    }
                    a.load_bowgun(data, m)?;
                    a.actor.step = 2;
                }
            }
            2 => {
                if a.item.held.is_some() && a.motion_event & 1 != 0 {
                    if action == 0x36 {
                        a.release_spread(m)?;
                    } else {
                        a.fire_shot(m)?;
                    }
                    a.motion_event &= !1;
                }
                if action == 0x37 {
                    self.look_target(roster, player, 0.1);
                }
                let a = &mut self.unit;
                if a.motion_end() {
                    a.actor.status_delay -= 1;
                    if a.actor.status_delay <= 0 {
                        let variant = if action == 0x35 { 1 } else { 2 };
                        if let Some(sound) =
                            m.voice_sound(&a.actor, data, voice, Some(variant), timer)
                        {
                            m.hit_events.push(a.actor.sound_event(sound));
                        }
                        a.change_motion(data, 0x56, 0)?;
                        a.actor.step = 3;
                    } else {
                        a.load_bowgun(data, m)?;
                        a.change_motion(data, 0x55, 0)?;
                    }
                }
            }
            3 if a.motion_end() => a.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }
}
