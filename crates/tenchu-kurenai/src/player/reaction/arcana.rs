use super::{HitEvent, Mission, Player, Resources, Result};
use crate::{Stage, player::jump::FallEnd};

impl Player {
    pub(in crate::player) fn arcana_victim(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.actor.think(11);
                self.actor.action_flags = 0x20000000400;
                self.actor.flags |= 0x30040;
                self.model.hold(true);
                let motion = match self.actor.motion {
                    145 => 144,
                    144 => 145,
                    _ => 144 + (m.random.draw(timer()) & 1),
                };
                self.target_motion(data, motion, 4)?;
                self.start_fixed_fall(0.77, 0.2);
                self.actor.step = 1;
                self.voice(data, m, 21, timer);
                self.sounds
                    .push(data.sounds[0][(m.random.draw(timer()) & 3) as usize]);
            }
            1 => {
                let source = self
                    .actor
                    .damage
                    .source
                    .ok_or("Missing Kurenai Last Arcana source")?;
                if m.combat
                    .partner(source)
                    .is_some_and(|a| a.action == 0x3d && a.step < 6)
                {
                    return Ok(());
                }
                let choice = m.random.integer(2, timer());
                if self.actor.life < 1. {
                    self.change_motion(data, 19 + choice, 4)?;
                    if self.actor.action_flags2 & 0x400000 == 0 {
                        self.voice(data, m, 20, timer);
                        self.actor.action_flags2 |= 0x400000;
                    }
                    self.actor.step = 2;
                } else {
                    self.change_motion(data, 35 - choice, 4)?;
                    self.actor.step = 5;
                }
                m.hit_events.push(HitEvent::LifeGauge {
                    actor: self.actor.id,
                    reset: false,
                });
                self.voice(data, m, 22, timer);
                self.start_fixed_fall(0.77, 0.2);
                self.actor.flags &= !0x40;
            }
            2 if matches!(self.fixed_fall(), FallEnd::Ground) => {
                self.end_fixed_fall();
                if self.actor.life < 1. {
                    self.actor.change_action(0x21);
                    self.actor.action_flags = 0x8000;
                } else {
                    self.actor.action_flags = 0x800400;
                    self.knockdown.set_down(false);
                    self.change_motion(data, 61, 0)?;
                    self.knockdown.delay = 60;
                    self.actor.time = 0;
                    self.actor.step = 3;
                }
            }
            3 => self.stand_up(data, stage, m, m.game.cutscene_status, timer)?,
            5 if self.motion_end() => self.neutral_motion(data, 5, 5)?,
            _ => (),
        }
        Ok(())
    }
}
