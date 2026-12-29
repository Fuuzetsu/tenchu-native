use super::{HitEvent, Mission, Player, Resources};
use crate::player::jump::FallEnd;
use tenchu_assets::Result;

impl Player {
    pub(super) fn prepare_victim(&mut self) {
        let c = &mut self.actor;
        c.action_flags = 0x4000;
        c.flags |= 0x30000;
        c.behavior_state = 0;
        c.target_distance = 10000000.;
        self.model.index = 0;
        self.model.hold(true);
    }

    pub(super) fn refresh_damage(&mut self, m: &mut Mission) {
        if self.motion_event & 1 != 0 {
            m.hit_events.push(HitEvent::LifeGauge {
                actor: self.actor.id,
                reset: false,
            });
            self.motion_event &= !1;
        }
    }

    pub(super) fn finish_victim(&mut self) {
        self.actor.behavior_state = 0;
        self.model.lod = 1;
        self.actor.change_action(0x21);
    }

    pub(in crate::player) fn stealth_victim(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        source: &Player,
    ) -> Result<()> {
        let ayame = self.actor.damage.target_motions == Some(1);
        // The paired clips come from the attacker's table. The final fall
        // (where present) is selected from this character's own table.
        let (motion, paired, fall) = match (ayame, self.actor.action) {
            (false, 0x4c) => (157, Some(244), Some(182)),
            (true, 0x4c) => (157, Some(244), None),
            (false, 0x4e) => (155, None, Some(183)),
            (true, 0x4e) => (155, Some(243), Some(182)),
            (false, 0x50) => (159, None, Some(182)),
            (true, 0x50) => (159, Some(245), None),
            (false, 0x52) => (161, None, Some(183)),
            (true, 0x52) => (161, None, Some(182)),
            (false, 0x54) => (163, None, Some(183)),
            (true, 0x54) => (163, Some(247), None),
            (_, 0x56) => (165, None, None),
            _ => unreachable!(),
        };
        let jump = motion == 163;
        if self.actor.step == 0 {
            self.prepare_victim();
            self.actor.flags |= 0x40;
            if jump || motion == 165 {
                self.set_yaw(source.model.angles.y);
            }
            self.target_motion(data, motion, 0)?;
            self.start_fixed_fall(5., 0.2);
            self.actor.step = 1;
            return Ok(());
        }
        loop {
            if !jump || self.actor.step == 1 || paired.is_some() {
                self.refresh_damage(m);
            }
            if !matches!(self.fixed_fall(), FallEnd::Ground) {
                return Ok(());
            }
            if let (1, Some(next)) = (self.actor.step, paired) {
                self.end_fixed_fall();
                if !jump {
                    self.actor.action_flags |= 4;
                    self.model.hold(true);
                }
                self.target_motion(data, next, 0)?;
                self.actor.action_flags |= 4;
                self.start_fixed_fall(5., 0.2);
                self.actor.step = if jump || fall.is_some() { 2 } else { 3 };
                if jump {
                    continue;
                }
                return Ok(());
            }
            if self.actor.step == 1 + i16::from(paired.is_some())
                && let Some(last) = fall
            {
                if paired.is_some() {
                    self.end_fixed_fall();
                    self.change_motion(data, last, 0)?;
                } else {
                    self.actor.action_flags |= 4;
                    if !jump {
                        self.model.hold(true);
                    }
                    self.change_motion(data, last, 0)?;
                    self.end_fixed_fall();
                }
                self.start_fixed_fall(5., 0.2);
                self.actor.step += 1;
                if paired.is_none() {
                    continue;
                }
                return Ok(());
            }
            if jump && paired.is_some() {
                self.actor.action_flags |= 4;
            } else {
                self.end_fixed_fall();
            }
            self.finish_victim();
            return Ok(());
        }
    }
}
