use super::{Actor, Enemy, HitEvent, Mission, Resources, Result, Roster};

impl Actor {
    pub(super) fn prepare_shot(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        code: i16,
        bone: usize,
    ) -> Result<()> {
        self.item.held = Some(m.items.held(&self.actor, &data.items, code, bone)?);
        Ok(())
    }

    pub(super) fn fire_shot(&mut self, m: &mut Mission) -> Result<()> {
        self.item
            .held
            .take()
            .and_then(|id| m.items.item_mut(id))
            .ok_or("Missing Kurenai enemy projectile")?
            .release(&self.model);
        Ok(())
    }
}

impl Enemy {
    pub(super) fn ranged(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let a = &mut self.unit;
        let id = a.actor.definition;
        let dart = id == 37;
        let chain = if id == 20 {
            a.actor.action == 0x34
        } else {
            a.actor.action == 0x33
        };
        let code = if dart { 0x2770 } else { 0x2765 };
        if a.actor.step == 0 {
            a.actor.think(9);
            a.actor.action_flags = 0x10;
            a.actor.action_flags2 |= 8;
            let motion = if dart {
                0x55
            } else if chain {
                0x58
            } else if let Some(target) = roster.actor(a.actor.target, player) {
                let height = target.actor.position.y - a.actor.position.y;
                if height < -150. {
                    0x56
                } else if height <= 200. {
                    0x55
                } else {
                    0x57
                }
            } else {
                0x55
            };
            a.change_motion(data, motion, 0)?;
            a.model.hold(true);
            if chain || dart {
                a.actor.status_delay = 0;
            }
            if chain && !dart {
                a.blend_frames = 0;
            }
            a.prepare_shot(data, m, code, 7)?;
            a.actor.step = 1;
            return Ok(());
        }

        if !chain && !dart {
            if a.actor.step == 1 {
                self.look_target(roster, player, 0.1);
                let a = &mut self.unit;
                if a.motion_event & 1 != 0 {
                    m.hit_events.push(HitEvent::Sound(a.actor.id, 0x35));
                    a.fire_shot(m)?;
                    a.actor.step = 2;
                }
            }
            if self.unit.motion_end() {
                self.unit.neutral_motion(data, 0, 0)?;
            }
            return Ok(());
        }

        if a.actor.step == 1 {
            if !a.motion_end() {
                return Ok(());
            }
            let delay = self.shot_wait(roster, m);
            self.unit.blend_frames = delay as i16;
            self.unit.actor.step = 2;
        }
        if self.unit.actor.step == 2 {
            self.look_target(roster, player, 0.1);
            let a = &mut self.unit;
            a.blend_frames = a.blend_frames.wrapping_sub(1);
            if a.blend_frames > 0 {
                return Ok(());
            }
            a.actor.step = 3;
        }
        if self.unit.actor.step == 3 {
            self.unit
                .change_motion(data, if dart { 0x56 } else { 0x59 }, 0)?;
            self.unit.actor.step = 4;
            return Ok(());
        }
        if self.unit.actor.step == 4 {
            self.look_target(roster, player, 0.1);
            let a = &mut self.unit;
            if dart {
                if a.model.frame > f32::from(data.resolve(a.selected_motion)?.end) * 0.6 {
                    a.fire_shot(m)?;
                    a.actor.step = 5;
                }
            } else if a.motion_event & 1 != 0 {
                m.hit_events.push(HitEvent::Sound(a.actor.id, 0x35));
                a.fire_shot(m)?;
                a.motion_event &= !1;
                a.actor.step = 5;
            }
        }
        let a = &mut self.unit;
        if !a.motion_end() {
            return Ok(());
        }
        if a.actor.step == 6 {
            return a.neutral_motion(data, 0, 0);
        }
        if !dart {
            a.blend_frames = a.blend_frames.wrapping_sub(1);
            if a.blend_frames <= 0 {
                a.actor.step += 1;
            }
        }
        let chance = match a.actor.status_delay {
            0 => 50,
            1 if !dart => 33,
            _ => -1,
        };
        if chain && m.random.integer(100, timer()) < chance {
            a.prepare_shot(data, m, code, 7)?;
            a.actor.status_delay += 1;
            a.actor.step = 3;
        } else if dart {
            a.change_motion(data, 0x57, 0)?;
            a.actor.step = 6;
        } else {
            a.neutral_motion(data, 8, 8)?;
        }
        Ok(())
    }
}
