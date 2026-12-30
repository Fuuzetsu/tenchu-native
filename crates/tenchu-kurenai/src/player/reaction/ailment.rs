use super::{Mission, Player, Resources, Result};
use crate::{Stage, player::jump::FallEnd};

impl Player {
    pub(in crate::player) fn freeze(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(10);
                self.damage_init(data, m)?;
                self.actor.damage.invulnerable = 0;
                self.damage_params(data, m, (225, 21, 23, 4), timer)?;
                self.actor.action_flags2 = (self.actor.action_flags2 | 8) & !0x800000;
                self.model.hold(false);
                self.knockdown.step = 0;
                self.actor.status_delay = 180;
                self.actor.step = 1;
            }
            1 => {
                let drain = if self.actor.control_type != 0 {
                    2
                } else if self.input.buttons.pressed != 0 {
                    5
                } else {
                    1
                };
                self.actor.status_delay -= drain;
                self.knockdown.step = self.knockdown.step.wrapping_add(1);
                if self.knockdown.step % 100 == 0 {
                    self.voice(data, m, 21, timer);
                }
                if self.actor.status_delay < 1 {
                    self.change_motion(data, 226, 0)?;
                    self.model.hold(true);
                    self.actor.step = 2;
                }
            }
            2 if self.motion_end() => self.neutral_motion(data, 4, 4)?,
            _ => (),
        }
        Ok(())
    }

    pub(in crate::player) fn heat(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.damage_init(data, m)?;
                let c = &self.actor;
                let owner = m
                    .combat
                    .damage_owner(c.damage.owner)
                    .ok_or("Missing Kurenai heat source")?;
                let (motion, bone) = if c.flags & 0x40000000 == 0 {
                    (36, 9)
                } else if c.stage_position.y - 50.0 < owner.position.y {
                    (34, 9)
                } else {
                    (35, 20)
                };
                self.damage_params(data, m, (motion, 22, bone, 0), timer)?;
                self.actor.status_delay = 10;
                self.actor.step = 1;
            }
            1 => {
                self.actor.status_delay -= 1;
                if self.actor.status_delay < 1 {
                    if self.actor.flags & 0x8000 != 0 {
                        self.actor.flags |= 0x80000000;
                    }
                    self.actor.step = 2;
                }
            }
            2 if self.motion_end() => {
                self.change_motion(data, 28, 6)?;
                self.actor.step = 3;
            }
            3 if self.motion_end() => {
                self.actor.action_flags &= !0x400;
                self.return_neutral(data, 21)?;
                m.injured(data, &mut self.actor)?;
                self.actor.guard.boost = 50;
            }
            _ => (),
        }
        Ok(())
    }

    fn ailment_start(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        self.actor.think(10);
        self.camera_action = 0;
        let action = self.actor.action;
        let burn = action == 0x22;
        let (motion, blend) = if self.actor.action_flags & 4 != 0 {
            self.launch_init(data, m)?;
            self.actor.action_flags = if burn { 0x1000000404 } else { 0x400404 };
            self.launched(true, 6.0, 15.0, 0.92);
            self.actor.step = match action {
                0x23 => 4,
                0x2a => 3,
                _ => 10,
            };
            (43, 0)
        } else {
            self.damage_init(data, m)?;
            self.actor.action_flags = if burn { 0x1000000400 } else { 0x400000 };
            if burn {
                self.start_fixed_fall(5.0, 0.2);
            }
            self.actor.step = 1;
            (if burn { 28 } else { 22 }, 10)
        };
        self.actor.previous_life = self.actor.life;
        self.damage_params(data, m, (motion, 21, 0, blend), timer)?;
        self.actor.action_flags2 = (self.actor.action_flags2 | 0x18) & !0x800000;
        self.actor.status_delay = 0;
        self.actor.status_repeat = i16::from(action == 0x23);
        Ok(())
    }

    fn recover_sight(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        self.actor.action_flags2 &= !8;
        self.model.hold(false);
        self.actor.action_flags &= !0x400000;
        m.injured(data, &mut self.actor)?;
        self.neutral_motion(data, 8, 8)?;
        self.actor.guard.boost = 50;
        Ok(())
    }

    fn sight_loop(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.actor;
        let flash = c.action == 0x23;
        let source = m.combat.object(c.last_hit).filter(|_| c.hit_confirmed != 0);
        if (!flash || c.step == 3)
            && self.model.frame > f32::from(data.resolve(self.selected_motion)?.end) * 0.8
            && let Some(o) = source
        {
            match o.strike.flags & 0xfc0 {
                0x140 => c.status_repeat = 1,
                0x440 if flash && crate::mission::visible(stage, c, o, &self.model, false) => {
                    c.status_repeat = 2;
                    c.step = 2;
                }
                _ => (),
            }
        }
        match self.fixed_fall() {
            FallEnd::Playing => return Ok(()),
            FallEnd::Air if flash => return Ok(()),
            _ => (),
        }
        self.end_fixed_fall();
        if self.actor.status_repeat == 0 {
            return self.recover_sight(data, m);
        }
        self.start_fixed_fall(5.0, 0.2);
        self.change_motion(data, 23, 0)?;
        self.voice(data, m, 21, timer);
        self.actor.status_repeat -= 1;
        if flash {
            self.actor.step = 3;
        }
        Ok(())
    }

    pub(in crate::player) fn ailment(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let action = self.actor.action;
        match (action, self.actor.step) {
            (_, 0) => return self.ailment_start(data, m, timer),
            (0x22 | 0x6c, 10) | (0x23, 4) | (0x2a, 3) => {
                return self.land_launch(data, stage, m, cutscene, timer);
            }
            (0x22, 1) => {
                if matches!(self.fixed_fall(), FallEnd::Ground) {
                    self.end_fixed_fall();
                    self.actor.action_flags &= !0x1000000000;
                    self.actor.action_flags2 &= !8;
                    self.neutral_motion(data, 8, 8)?;
                    self.actor.guard.boost = 50;
                }
                return Ok(());
            }
            (0x6c, 3) => return self.recover_sight(data, m),
            _ => (),
        }
        if action == 0x6c {
            self.actor.status_repeat = i16::from(
                self.actor.hit_confirmed != 0
                    && m.combat
                        .object(self.actor.last_hit)
                        .is_some_and(|s| s.strike.flags & 0xfc0 == 0x540),
            );
            if self.actor.status_repeat == 0 {
                self.actor.step = 3;
                return Ok(());
            }
        }
        if self.actor.step == 1 {
            if !self.motion_end() {
                return Ok(());
            }
            self.start_fixed_fall(5.0, 0.2);
            self.change_motion(data, 23, 0)?;
            self.actor.step = 2;
            if action == 0x23 {
                return Ok(());
            }
        }
        if action != 0x6c {
            return self.sight_loop(data, stage, m, timer);
        }
        if matches!(self.fixed_fall(), FallEnd::Ground) {
            self.end_fixed_fall();
            self.change_motion(data, 23, 0)?;
            self.voice(data, m, 21, timer);
            self.start_fixed_fall(5.0, 0.2);
        }
        Ok(())
    }
}
