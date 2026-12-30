use super::{ActorResponse, Effect, HitEvent, Mission, Player, Resources, Result, wrap};
use crate::{
    Stage,
    character::GrabRecovery,
    input::{R1, SQUARE},
    mission::GameMode,
    player::jump::FallEnd,
};
mod aerial;
mod ambush;
mod attacker;
mod bite;
mod boss;
mod guard;
mod hold;
mod receiver;

impl Player {
    fn escape_grab(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let c = &mut self.actor;
        if c.control_type == 0 {
            if self.motion_event & 3 == 1 && self.input.buttons.pressed & R1 != 0 {
                m.kill_tech_camera(c.id, false);
                c.change_action(0x48);
                return Ok(true);
            }
        } else if c.flags & 0x800000 == 0 {
            if !(m.mode == GameMode::Survival && (1000..9000).contains(&c.category)) {
                let mut chance = 0.;
                if c.guard.boost > 0 {
                    match m.difficulty {
                        0 => chance = 10.,
                        1 => chance = 40.,
                        2 => {
                            c.change_action(0x48);
                            return Ok(true);
                        }
                        _ => (),
                    }
                }
                let [level, episode] = m
                    .reaction_rates(&data.rates)
                    .ok_or("Missing Kurenai escape rates")?;
                chance +=
                    level.offset_escape * (data.character(c).escape_rate + episode.offset_escape);
                if m.random.integer(100, timer()) < (chance as i32) {
                    c.change_action(0x48);
                    return Ok(true);
                }
            }
            self.motion_event &= !1;
            c.flags |= 0x800000;
        }
        Ok(false)
    }

    pub(in crate::player) fn grab_released(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        expected: i32,
    ) -> Result<bool> {
        if m.combat.partner(id).is_some_and(|p| p.action == expected)
            && m.combat
                .poses
                .get(&id)
                .is_some_and(|pose| (pose.translation.y - self.model.translation.y).abs() <= 60.)
        {
            return Ok(false);
        }
        let mode = self.actor.offset_release;
        if (1..=6).contains(&mode) {
            self.end_fixed_fall();
            if self.actor.life < 1. {
                self.actor.change_action(0x20);
                self.start_fixed_fall(0.77, 0.2);
                return Ok(true);
            }
        }
        match mode {
            1 => self.neutral_motion(data, 4, 4)?,
            2 | 3 | 7 | 8 => {
                self.actor.strike.damage = 0.;
                if mode >= 7 {
                    self.actor.action_flags |= 4;
                }
                let flags = match mode {
                    2 => 0x2000,
                    3 => 0x3000,
                    7 => 0x2040,
                    _ => 0x20c0,
                };
                m.change_damage(&mut self.actor, &mut self.model, id, flags)?;
            }
            4 => self.actor.change_action(0x1f),
            5 => self.actor.change_action(0x49),
            6 => {
                self.change_motion(data, 0x27, 4)?;
                self.actor.grab_recovery = Some(GrabRecovery::FinishMotion);
                self.actor.step = 0;
            }
            9..=12 => {
                self.knockdown.down = if mode & 1 != 0 { 61 } else { 63 };
                self.knockdown.stand = self.knockdown.down + 1;
                self.knockdown.delay = 30;
                self.change_motion(data, self.knockdown.down, 0)?;
                self.actor.grab_recovery = Some(GrabRecovery::StandUp);
                self.actor.step = 0;
            }
            13 => (),
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(in crate::player) fn grab_recover(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        match self.actor.grab_recovery {
            Some(GrabRecovery::FinishMotion) => {
                if self.actor.step == 0 {
                    self.actor.step = 1;
                } else if self.motion_end() {
                    self.neutral_motion(data, 0, 0)?;
                }
            }
            Some(GrabRecovery::StandUp) => {
                if self.actor.step == 0 {
                    self.actor.time = 0;
                    self.actor.step = 1;
                }
                self.stand_up(data, stage, m, m.game.cutscene_status, timer)?;
            }
            None => unreachable!(),
        }
        Ok(())
    }
}
