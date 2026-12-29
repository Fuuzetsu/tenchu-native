use super::{HitEvent, Mission, Player, Resources, Result};
use crate::player::jump::FallEnd;

impl Player {
    fn begin_poison(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        rice: bool,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.actor;
        c.think(10);
        self.camera_action = 0;
        c.action_flags2 = (c.action_flags2 | 0x18) & !0x800000;
        self.model.hold(true);
        c.status_delay = 0;
        c.damage.owner = if rice { None } else { c.poison_owner };
        let owner = m.combat.object(c.damage.owner).copied();
        let dead = m.lose_life(c, if rice { 5.0 } else { 3.0 }, owner.as_ref(), 0x30, timer);
        if c.control_type == 0 {
            m.player_life.status = (m.player_life.status & !0x10) | 0x20;
        } else {
            m.hit_events.push(HitEvent::LifeGauge {
                actor: c.id,
                reset: false,
            });
        }
        let (motion, voice, blend) = if !rice && c.action_flags & 0x20000000 != 0 {
            c.action_flags = 0x22000400;
            c.action_flags2 &= !0x8000100;
            c.flags = (c.flags & !0x40) | 8;
            c.damage.successive = 0;
            c.damage.invulnerable = 4;
            c.command_speed = 0.0;
            c.command_damping = 0.87;
            c.step = 5;
            c.time = 1;
            (206, 21, 0)
        } else if !rice && c.action_flags & 0x80000000 != 0 {
            self.launch_init(m);
            self.ceiling_launch(17);
            self.actor.step = 2;
            (223, 21, 0)
        } else if c.action_flags & 4 != 0 {
            self.launch_init(m);
            self.launched(true, 13.0, 15.0, 0.92);
            self.actor.step = if rice { 4 } else { 2 };
            // The airborne change uses an anchor and never reads the blend.
            (43, 21, 0)
        } else {
            c.action_flags = 0x2000400;
            if dead {
                c.action_flags2 |= 0xc00000;
            }
            c.step = 1;
            self.start_fixed_fall(5.0, 0.2);
            (
                if rice {
                    24
                } else if dead {
                    25
                } else {
                    32
                },
                if dead { 20 } else { 21 },
                if rice { 10 } else { 0 },
            )
        };
        if !rice && self.actor.rotation.x != 0.0 {
            self.actor.rotation.x = 0.0;
            self.actor.action_flags2 |= 0x800;
        }
        self.voice(data, m, voice, timer);
        self.change_motion(data, motion, blend)
    }

    fn end_poison_motion(&mut self, data: &Resources, rice: bool) -> Result<()> {
        self.end_fixed_fall();
        self.actor.action_flags2 &= !8;
        self.model.hold(false);
        self.actor.action_flags &= if rice { !0x2000000 } else { !0x1fffc00 };
        self.neutral_motion(data, 4, 4)?;
        self.actor.guard.boost = 50;
        Ok(())
    }

    pub(in crate::player) fn poison_damage(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let rice = self.actor.action == 0x2b;
        let step = self.actor.step;
        match (rice, step) {
            (_, 0) => self.begin_poison(data, m, rice, timer)?,
            (true, 1) => {
                if !matches!(self.fixed_fall(), FallEnd::Playing) {
                    self.change_motion(data, 25, 0)?;
                    self.actor.step += 1;
                }
            }
            (false, 1) | (true, 2) => {
                if matches!(self.fixed_fall(), FallEnd::Ground) {
                    if self.actor.action_flags2 & 0x800000 != 0 && self.actor.life < 1.0 {
                        self.change_motion(data, 27, 0)?;
                        self.actor.action_flags = 0x8000;
                        self.actor.change_action(33);
                    } else if rice {
                        self.change_motion(data, 26, 0)?;
                        self.actor.step += 1;
                    } else {
                        self.end_poison_motion(data, false)?;
                    }
                }
            }
            (true, 3) if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_poison_motion(data, true)?
            }
            (false, 2) | (true, 4) => self.land_launch(data, m, cutscene, timer)?,
            (false, 5) if self.motion_end() => {
                if self.actor.life < 1.0 {
                    self.actor.action_flags = 0x20008000;
                    self.actor
                        .leave_hit_list(&mut m.combat, self.actor.control_type == 0);
                    self.change_motion(data, 207, 0)?;
                    if self.actor.action_flags2 & 0x400000 == 0 {
                        self.voice(data, m, 20, timer);
                        self.actor.action_flags2 |= 0x400000;
                    }
                    self.model.hold(true);
                    self.actor.step = 6;
                } else {
                    self.actor.action_flags &= !0x400;
                    self.actor.change_action(91);
                }
            }
            (false, 6) if self.motion_end() => {
                self.change_motion(data, 208, 0)?;
                self.actor.step = 7;
                self.actor.time = 0;
            }
            (false, 7) => self.dead_loop(data, m, cutscene, timer)?,
            _ => (),
        }
        Ok(())
    }
}
