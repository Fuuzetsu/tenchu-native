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

impl Enemy {
    pub(super) fn special_throw(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<()> {
        let a = &mut self.unit;
        let id = a.actor.definition;
        if a.actor.step == 0 {
            a.actor.think(9);
            a.actor.action_flags = 0x10;
            a.actor.action_flags2 |= 8;
            if id == 25 {
                a.change_motion(data, 0x59, 0)?;
                a.model.hold(true);
                a.prepare_mask(data, m)?;
                a.actor.step = 1;
                return Ok(());
            }
            a.actor.flags |= 0x30000;
            a.model.hold(true);
            if id == 26 {
                a.change_motion(data, 0x5b, 0)?;
                a.prepare_shot(data, m, 0x2769, 7)?;
                a.actor.step = 1;
                return Ok(());
            }
            if a.actor.target.is_some() && a.actor.target_distance < 200. {
                a.change_motion(data, 0x66, 0)?;
                a.move_speed = 12.;
                a.actor.step = 4;
                return Ok(());
            }
            a.actor.step = 1;
        }
        if id == 25 {
            if a.motion_end() {
                if a.actor.step < 3 {
                    a.change_motion(data, 0x59 + i32::from(a.actor.step), 0)?;
                    a.actor.step += 1;
                } else {
                    a.neutral_motion(data, 4, 4)?;
                }
            }
            return Ok(());
        }
        if a.actor.step == 4 {
            if a.model.index < 25 {
                a.add_movement(
                    crate::math::wrap(a.actor.rotation.y + std::f32::consts::PI),
                    a.move_speed,
                );
                a.move_speed *= 0.96;
            }
            self.look_target(roster, player, 0.1);
            if self.unit.motion_end() {
                self.unit.actor.step = 1;
            }
            return Ok(());
        }
        if id == 27 && a.actor.step == 1 {
            a.change_motion(data, 0x5b, 0)?;
            a.prepare_shot(data, m, 0x2768, 7)?;
            a.actor.step = 2;
        }
        if a.actor.step == if id == 26 { 1 } else { 2 } {
            self.look_target(roster, player, 0.1);
            let a = &mut self.unit;
            if a.motion_event & 1 != 0 {
                let held = a.item.held;
                a.fire_shot(m)?;
                a.item.held = held;
                if id == 26 {
                    m.hit_events.push(HitEvent::Sound(a.actor.id, 0x33));
                }
                self.state.special_attack_ready = self.state.special_attack_ready.wrapping_sub(1);
                a.actor.step += 1;
            }
        }
        if self.unit.motion_end() {
            self.unit.neutral_motion(data, 4, 4)?;
        }
        Ok(())
    }
}

impl Actor {
    fn prepare_mask(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        self.prepare_shot(data, m, 0x2769, 7)?;
        if let Some(it) = self.item.held.and_then(|id| m.items.item_mut(id)) {
            it.mode = 6;
        }
        Ok(())
    }

    pub(super) fn mask_grab(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.step == 0 {
            self.prepare_mask(data, m)?;
        }
        self.guard_grab(data, m)?;
        if let Some(target) = self.actor.offset_partner
            && self.model.index > 52
            && let Some(id) = self.item.held.take()
        {
            m.items
                .item_mut(id)
                .ok_or("Missing Kurenai grab mask")?
                .attach_grab_mask(target);
        }
        Ok(())
    }
}

impl Enemy {
    pub(super) fn rolling_throw(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
    ) -> Result<()> {
        let a = &mut self.unit;
        if a.actor.step == 0 {
            a.actor.flags |= 0x30000;
            a.actor.action_flags = 2;
            a.actor.action_flags2 |= 8;
            a.change_motion(data, 0x70, 0)?;
            a.item.code = if a.actor.action == 0x41 {
                0x276b
            } else if a.actor.definition == 13 {
                0x2742
            } else {
                0x274d
            };
            a.actor.command_speed = -15.5;
            a.actor.command_damping = 0.935;
            a.actor.step = 1;
        } else {
            a.add_movement(a.actor.rotation.y, a.actor.command_speed);
            a.actor.command_speed *= a.actor.command_damping;
            if a.motion_end() {
                let code = if a.actor.inventory.count(a.item.code) == 0 {
                    0x276b
                } else {
                    a.item.code
                };
                if a.actor.inventory.count(code) != 0 && self.use_inventory(data, code)? {
                    return Ok(());
                }
                self.unit.neutral_motion(data, 4, 4)?;
            }
        }
        let c = &self.unit.actor;
        if c.control_type != 0 && c.flags & 0x80000000 != 0 {
            self.look_target(roster, player, 0.1);
        }
        Ok(())
    }
}
