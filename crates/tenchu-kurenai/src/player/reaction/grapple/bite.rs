use super::{FallEnd, Mission, Player, Resources, Result};

impl Player {
    pub(super) fn bite(&mut self, data: &Resources, m: &mut Mission, id: usize) -> Result<()> {
        let dog = matches!(self.actor.definition, 32 | 33 | 49);
        let target = *m.combat.partner(id).ok_or("Missing Kurenai bite target")?;
        let step = self.actor.step;
        if step == 0 {
            self.actor.think(11);
            if dog {
                self.actor.action_flags2 |= 8;
            }
        }
        if dog
            && (step == 0 && target.action != 0x43
                || step != 0
                    && step != 5
                    && target.step > 1
                    && (target.step == 4 || target.action != 0x43))
        {
            self.set_yaw(self.actor.rotation.y);
            self.change_motion(data, 190, 0)?;
            self.actor.flags &= !0x40;
            self.actor.step = 5;
            return Ok(());
        }
        let expected = self.actor.action + 1;
        match step {
            0 if target.step == 0 => (),
            0 | 1 => {
                self.camera_action = 0;
                self.actor.action_flags2 |= 8;
                if !dog {
                    self.actor.action_flags2 &= !0x800000;
                }
                self.model.hold(true);
                self.align_throw(m, id, false)?;
                self.actor.begin_pair(m, id);
                self.change_motion(data, 186, 0)?;
                self.actor.step = 2;
            }
            2..=4 if dog => {
                if self.motion_end() {
                    self.set_yaw(self.actor.rotation.y);
                    self.change_motion(data, 188, 0)?;
                }
            }
            2 if target.action == 0x48 => self.actor.change_action(0x49),
            2 | 3 if self.grab_released(data, m, id, expected)? => (),
            2 if self.motion_end() => {
                self.change_motion(data, 188, 0)?;
                self.model.hold(false);
                self.actor.step = 3;
            }
            3 if target.motion != 189 => {
                self.change_motion(data, 190, 0)?;
                self.model.hold(true);
                self.actor.step = 4;
            }
            4 | 5 if self.motion_end() => {
                if !dog {
                    self.actor.flags &= !0x30040;
                }
                self.neutral_motion(data, 0, 0)?;
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn dog_victim(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        if matches!(step, 2 | 3) && !m.combat.partner(id).is_some_and(|dog| dog.action == 0x42) {
            self.target_motion(data, 191, 0)?;
            self.actor.flags &= !0x40;
            self.actor.step = 4;
            return Ok(());
        }
        match step {
            0 => {
                let locked = self.actor.action_flags2 & 0x800000;
                self.throw_facing(m, id, 0x2000, true)?;
                self.actor.action_flags2 |= locked;
                self.target_motion(data, 187, 0)?;
                self.actor.hold_frames = 0;
                self.actor.hold_presses = 0;
                self.actor.link_pair(m, id, self.actor.id);
                self.actor.step = 1;
            }
            1 | 2 => {
                if step == 1 {
                    self.attacker_camera(m, id, 70);
                    self.actor.step = 2;
                }
                if !self.escape_grab(data, m, timer)? && self.motion_end() {
                    self.target_motion(data, 189, 0)?;
                    self.actor.step = 3;
                }
            }
            3 => {
                if self.input.buttons.pressed & 0xf0 != 0 {
                    self.actor.hold_presses = self.actor.hold_presses.wrapping_add(1);
                }
                if self.actor.life < 1. {
                    self.actor.change_action(0x20);
                } else if self.motion_end() {
                    self.actor.hold_frames = self.actor.hold_frames.wrapping_add(1);
                    if self.actor.hold_frames & 1 == 0 {
                        let round = (self.actor.hold_frames / 2) as usize;
                        let effort = match self.actor.hold_presses {
                            ..=4 => 0,
                            5..=9 => 1,
                            10..=19 => 2,
                            _ => 3,
                        };
                        let roll = m.random.integer(100, timer());
                        let chances = data
                            .dog_release
                            .get(round)
                            .ok_or("Missing Kurenai dog release row")?;
                        if roll < i32::from(chances[effort]) {
                            self.target_motion(data, 191, 0)?;
                            self.actor.step = 4;
                        } else {
                            self.target_motion(data, 189, 0)?;
                        }
                    }
                }
            }
            4 | 5 => {
                if step == 4 {
                    self.actor.end_pair(m, false);
                    self.actor.step = 5;
                }
                if self.motion_end() {
                    self.neutral_motion(data, 0, 0)?;
                }
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn bear_victim(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let expected = self.actor.action - 1;
        let step = self.actor.step;
        match step {
            0 => {
                self.throw_facing(m, id, 0x2000, true)?;
                self.target_motion(data, 187, 0)?;
                self.start_fixed_fall(0.77, 0.2);
                self.actor.step = 1;
                self.attacker_camera(m, id, 71);
            }
            1 if self.escape_grab(data, m, timer)? => (),
            1 | 2 if self.grab_released(data, m, id, expected)? => (),
            1 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                self.target_motion(data, 189, 0)?;
                self.model.hold(false);
                self.actor.hold_frames = 120;
                self.actor.hold_presses = 0;
                self.actor.step = 2;
            }
            2 | 3 => {
                if step == 2 {
                    if m.primary_pressed != 0 {
                        self.actor.hold_presses += 1;
                    }
                    if self.actor.hold_presses >= 4 {
                        self.actor.hold_frames -= 8;
                        self.actor.hold_presses = 0;
                    }
                    self.actor.hold_frames -= 1;
                    if self.actor.hold_frames >= -1 {
                        return Ok(());
                    }
                }
                self.target_motion(data, 191, 0)?;
                self.model.hold(true);
                self.actor.action_flags |= 4;
                self.actor.step = 4;
            }
            4 | 5 if step == 5 || self.motion_end() => {
                self.actor.action_flags &= !0x2000;
                self.throw_hit(m, id, 0x2040)?;
            }
            _ => (),
        }
        Ok(())
    }
}
