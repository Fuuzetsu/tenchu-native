use super::{HitEvent, Mission, Player, Resources, Result};

impl Player {
    pub(super) fn water_stagger(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
        poison: bool,
    ) -> Result<()> {
        let held = if poison { 5 } else { 1 };
        let start = if poison { 6 } else { 3 };
        let step = self.actor.step;
        if step == held || (!poison && step == 2) {
            if !self.motion_end() {
                return Ok(());
            }
            if self.actor.life < 1.0 {
                self.actor.action_flags = 0x20008000;
                self.actor
                    .leave_hit_list(&mut m.combat, self.actor.control_type == 0);
                self.change_motion(data, 207, 0)?;
                // The swim hit checks the opposite voice flag to poisoning.
                if (self.actor.action_flags2 & 0x400000 == 0) == poison {
                    self.voice(data, m, 20, timer);
                    self.actor.action_flags2 |= 0x400000;
                }
                self.model.hold(true);
                self.actor.step = start;
            } else {
                self.actor.action_flags &= !0x400;
                self.actor.change_action(0x5b);
            }
        } else if step == start && self.motion_end() {
            self.change_motion(data, 208, 0)?;
            self.actor.step = start + 1;
            self.actor.time = 0;
        } else if step == start + 1 {
            self.dead_loop(data, m, cutscene, timer)?;
        }
        Ok(())
    }

    pub(in crate::player) fn swim_damage(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step != 0 {
            return self.water_stagger(data, m, cutscene, timer, false);
        }
        let c = &mut self.actor;
        c.think(10);
        c.action_flags = 0x20000400;
        self.camera_action = 0;
        c.action_flags2 = (c.action_flags2 | 8) & !0x8000100;
        self.model.hold(true);
        c.flags &= !0x40;
        c.damage.successive = 0;
        c.damage.invulnerable = 4;
        m.injured(c);
        c.flags |= 8;
        let voice = if c.damage.flags & 0x1000 == 0 { 21 } else { 22 };
        c.command_speed = 0.0;
        c.command_damping = 0.87;
        self.damage_params(data, m, (206, voice, 1, 0), timer)?;
        self.impact(m, true);
        self.actor.step = 1;
        self.actor.time = 1;
        Ok(())
    }

    pub(in crate::player) fn drown(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        cutscene: u32,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let primary = self.actor.control_type == 0;
        let step = self.actor.step;
        match step {
            0 => {
                let c = &mut self.actor;
                c.think(6);
                c.action_flags = 0x20008000;
                c.behavior_state = 1;
                c.leave_hit_list(&mut m.combat, primary);
                c.flags |= 0x40;
                self.model.hold(true);
                c.action_flags2 |= 0x4000000;
                if c.life < 1.0 {
                    c.previous_life = c.life;
                    c.life = 0.0;
                    self.change_motion(data, 208, 0)?;
                    self.actor.step = 2;
                } else {
                    self.change_motion(data, 207, 0)?;
                    if self.actor.action_flags2 & 0x400000 == 0 {
                        self.voice(data, m, 20, timer);
                        self.actor.action_flags2 |= 0x400000;
                    }
                    self.actor.step = 1;
                }
                if primary {
                    self.tech_camera(m, 38);
                }
                self.actor.time = 0;
            }
            1 if self.motion_end() => {
                let c = &mut self.actor;
                c.previous_life = c.life;
                c.life = 0.0;
                if !primary {
                    if c.flags & 0x800 == 0 {
                        m.mark_dead(c);
                        m.hit_events.push(HitEvent::LifeGauge {
                            actor: c.id,
                            reset: false,
                        });
                    }
                    m.accident(c);
                } else {
                    m.player_life.previous = c.previous_life;
                    m.player_life.current = 0.0;
                }
                self.change_motion(data, 208, 0)?;
                self.actor.step = 2;
            }
            2 => self.dead_loop(data, m, cutscene, timer)?,
            _ => (),
        }
        Ok(())
    }
}
