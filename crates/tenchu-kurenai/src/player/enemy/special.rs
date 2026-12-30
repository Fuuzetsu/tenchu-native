use super::{Actor, Enemy, Mission, Resources, Result, Roster};
use std::f32::consts::PI;

impl Enemy {
    pub(super) fn charge(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &Mission,
    ) -> Result<()> {
        let a = &mut self.unit;
        let step = a.actor.step;
        match step {
            0 => {
                a.actor.think(9);
                a.actor.action_flags = 0x100000000;
                a.actor.action_flags2 |= 8;
                a.model.hold(true);
                a.change_motion(data, 0x54, 2)?;
                a.begin_hit_branch();
                a.actor.step = 1;
            }
            1 => {
                self.look_target(roster, player, 0.1);
                let a = &mut self.unit;
                if a.motion_end() {
                    a.change_motion(data, 0x55, 0)?;
                    a.attack.cancel_step = 0;
                    a.actor.clash_frames = 80;
                    a.actor.step = 2;
                }
            }
            2 => {
                a.model.hold(false);
                if a.hit_branch(m) {
                    a.change_motion(data, 0x57, 0)?;
                    a.actor.step = 3;
                } else {
                    self.look_target(roster, player, PI / 180.);
                    let a = &mut self.unit;
                    a.actor.clash_frames -= 1;
                    if a.actor.clash_frames < 0 {
                        a.change_motion(data, 0x56, 0)?;
                        a.actor.step = 3;
                    }
                }
            }
            3 if a.motion_end() => a.neutral_motion(data, 0, 0)?,
            _ => (),
        }
        Ok(())
    }
}

impl Actor {
    // attackHitFlags occupies the same field as jumpType. A missed quick
    // draw can therefore cancel the forward speed of the next super jump.
    fn begin_hit_branch(&mut self) {
        self.attack.hit_step = 0;
        self.attack.hit_flags = 0;
        self.move_mode = 0;
    }

    fn hit_branch(&mut self, m: &Mission) -> bool {
        self.attack.hit_flags |= self.branch_contact(&m.combat);
        self.move_mode = self.attack.hit_flags as u8;
        self.attack.hit_flags & 2 != 0
    }

    pub(super) fn intimidate(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(6);
                self.actor.action_flags = 0;
                self.actor.action_flags2 |= 8;
                self.model.hold(true);
                self.change_motion(data, 0x58, 2)?;
                self.tech_camera(m, 0x2a);
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0x59, 0)?;
                self.actor.clash_frames = 30;
                self.actor.step = 2;
            }
            2 => {
                self.actor.clash_frames -= 1;
                if self.actor.clash_frames < 0 {
                    self.change_motion(data, 0x5a, 0)?;
                    self.actor.step = 3;
                }
            }
            3 if self.motion_end() => self.neutral_motion(data, 0, 0)?,
            _ => (),
        }
        Ok(())
    }

    pub(super) fn wait_for_counter(&mut self, data: &Resources) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(9);
                self.actor.action_flags = if self.actor.definition == 6 {
                    0x100000000
                } else {
                    0x800000000
                };
                self.actor.action_flags2 |= 8;
                self.model.hold(true);
                self.change_motion(data, 0x5a, 2)?;
                self.actor.step = 1;
            }
            1 if self.motion_end() => {
                self.change_motion(data, 0x5b, 0)?;
                self.actor.clash_frames = 0;
                self.actor.step = 2;
            }
            2 if self.motion_end() => {
                self.actor.action_flags = 0;
                self.change_motion(data, 0x5c, 0)?;
                self.actor.step = 3;
            }
            3 if self.motion_end() => self.neutral_motion(data, 0, 0)?,
            _ => (),
        }
        Ok(())
    }

    pub(super) fn quick_draw(&mut self, data: &Resources, m: &Mission) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(9);
                self.actor.flags |= 0x30000;
                self.actor.action_flags |= 0x10;
                self.actor.action_flags2 |= 8;
                self.change_motion(data, 0x5d, 0)?;
                self.attack.cancel_step = 0;
                self.begin_hit_branch();
                self.actor.step = 1;
            }
            1 => {
                if self.hit_branch(m) && self.model.index > 43 {
                    self.change_motion(data, 0x59, 0)?;
                    self.actor.step = 2;
                } else if self.motion_end() {
                    self.neutral_motion(data, 4, 4)?;
                }
            }
            2 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }

    pub(super) fn stamp(
        &mut self,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(9);
            self.actor.flags |= 0x30000;
            self.actor.action_flags |= 0x10;
            self.actor.action_flags2 |= 8;
            self.change_motion(data, 0x59, 2)?;
            self.actor.step = 1;
        } else if self.motion_end() {
            if player.actor.action == 0x28 && m.random.integer(100, timer()) < 20 {
                self.actor.change_action(0x33);
            } else {
                self.neutral_motion(data, 0, 0)?;
            }
        }
        Ok(())
    }

    pub(super) fn earthquake(&mut self, data: &Resources) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(9);
            self.actor.flags |= 0x30000;
            self.actor.action_flags = 0x14;
            self.actor.action_flags2 |= 8;
            self.change_motion(data, 0x5c, 2)?;
            self.actor.step = 1;
        } else {
            if self.actor.step == 1 && self.model.index > 70 {
                self.actor.action_flags &= !4;
                self.actor.step = 2;
            }
            if self.motion_end() {
                self.return_neutral(data, 9)?;
            }
        }
        Ok(())
    }

    pub(super) fn throw_windup(&mut self, data: &Resources) -> Result<()> {
        let action = self.actor.action;
        if self.actor.step == 0 {
            self.actor.flags |= 0x30000;
            self.actor.think(9);
            self.actor.action_flags2 |= 8;
            if action == 0x38 {
                self.actor.action_flags |= 0x10;
                self.change_motion(data, 0x69, 0)?;
            } else {
                self.actor.action_flags = 0x10;
                self.change_motion(data, if action == 0x36 { 0x57 } else { 0x5d }, 0)?;
                self.model.hold(true);
            }
            self.actor.step = 1;
        } else if self.motion_end() {
            if self.actor.step == 1 && action == 0x35 {
                self.change_motion(data, 0x56, 0)?;
                self.actor.step = 2;
            } else {
                self.neutral_motion(data, 4, 4)?;
            }
        }
        Ok(())
    }
}
