use super::{Enemy, Roster, pursuit::Pursuit};
use crate::{
    Stage,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;

impl Enemy {
    fn owns_bs04_event(&self, roster: &Roster, m: &Mission) -> bool {
        // F1 copies can issue the same command before anyone enters 0x41.
        // Give a live authored boss priority, then use insertion order.
        let id = self.unit.actor.id;
        let mut candidates = m.game.slots[1..]
            .iter()
            .filter(|s| s.active)
            .map(|s| s.actor)
            .chain(roster.order.iter().map(|&slot| 0x100 + slot));
        candidates.find(|&candidate| {
            // The scheduler has taken the current task out of its slot.
            candidate == id
                || candidate
                    .checked_sub(0x100)
                    .and_then(|slot| roster.get(slot))
                    .is_some_and(|e| {
                        let c = &e.unit.actor;
                        c.guard.mode == 5
                            && c.life >= 1.
                            && !e.state.sleep
                            && e.state.retire_step.is_none()
                    })
        }) == Some(id)
    }

    pub(super) fn boss_event(&mut self, roster: &Roster, m: &Mission, technique: bool) -> bool {
        if self.unit.actor.guard.mode == 5
            && m.enemy_control & 0x10 != 0
            && !technique
            && !roster
                .running()
                .any(|e| e.unit.actor.definition == 7 && e.unit.actor.life > 1.)
            && self.owns_bs04_event(roster, m)
        {
            self.state.buttons = 0x2088;
            return true;
        }
        false
    }

    pub(super) fn boss_normal(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        if c.flags & 0x81000000 != 0 && c.flags & 0x30000 == 0 {
            c.flags |= 0x8000;
            m.alert(data, c, 17, 5)?;
            c.behavior_state = 17;
            c.behavior_step = 0;
            c.item_evasion_cooldown = 0;
            self.state.buttons = 0x200;
        } else {
            self.look_target(roster, player, 0.1);
        }
        Ok(())
    }

    fn boss_search(&self) -> bool {
        matches!(self.unit.actor.guard.mode, 1..=13 | 46)
    }

    pub(super) fn update_alert(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let c = &self.unit.actor;
        let boss = c.behavior_state != 14 && self.boss_search();
        let tail = c.guard.mode == 45;
        if c.flags & 0x81000000 != 0 {
            if tail {
                self.spotted(roster, data, player, m, true)?;
                return Ok(true);
            }
            if self.claim_chase(roster, m) {
                self.unit.voice(data, m, 10, timer);
                m.alert(data, &mut self.unit.actor, 17, 5)?;
                self.reset_behavior(17);
                self.unit.actor.flags |= 0x80000000;
                self.unit.actor.flags &= !0x100;
                if boss {
                    self.state.buttons = 1;
                } else {
                    self.state.placement_flags |= 0x400;
                }
                return Ok(true);
            }
            self.look_target(roster, player, 0.1);
            return Ok(false);
        }
        if boss {
            return Ok(false);
        }
        let can_redirect = !(50..150).contains(&(self.state.behavior_time as u16));
        // Seeing a corpse updates memory even during an uninterruptible approach.
        if self.scheduled(m, 31)
            && let Some(position) = self.find_body(roster, data, stage, m)
            && can_redirect
        {
            self.state.goal = position;
            self.notify(data, m, 11, 2)?;
            self.unit.actor.flags |= 0x100;
            return Ok(true);
        }
        let state = self.unit.actor.behavior_state;
        if (tail || can_redirect)
            && let Some(noise) = self.noise(m)
            && (state != 8 || self.state.investigation_frames == 0)
        {
            self.notify(data, m, 8, 0)?;
            self.unit.actor.flags |= 0x100;
            self.state.goal = noise.position;
            if tail {
                self.state.investigation_frames = 10;
            }
            return Ok(true);
        }
        if m.master.precaution < 8 {
            let voice = if m.enemy_control & 2 != 0 {
                5
            } else {
                match state {
                    8 | 9 => 4,
                    10..=12 => 7,
                    _ => 11,
                }
            };
            self.unit.voice(data, m, voice, timer);
            self.resume_patrol();
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn resume_patrol(&mut self) {
        self.reset_behavior(1);
        self.state.patrol.flags &= 0x7fffffff;
        self.unit.actor.flags &= !0x80100;
        self.state.placement_flags |= 0x400;
    }

    fn draw_weapon(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        voice: usize,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let c = &self.unit.actor;
        if c.flags & 0x8000 != 0 {
            return false;
        }
        let blocked = if matches!(c.behavior_state, 8 | 9 | 11)
            && (!self.boss_search() || c.behavior_state == 9)
        {
            0x30000
        } else {
            0x20000
        };
        if c.flags & blocked == 0 {
            if self.boss_search() {
                self.unit.actor.flags |= 0x8000;
            }
            self.unit.voice(data, m, voice, timer);
            self.state.buttons = 0x200;
        } else if !(self.boss_search() || self.civilian() && c.behavior_state == 12) {
            self.state.buttons = 0x200;
        }
        true
    }

    fn face_evidence(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let c = &self.unit.actor;
        let touch = c.behavior_state == 9;
        let position = if touch {
            Some(
                roster
                    .actor(c.target, player)
                    .ok_or("Missing Kurenai touch target")?
                    .actor
                    .position,
            )
        } else {
            (c.flags & 0x100 != 0).then_some(self.state.goal)
        };
        if c.behavior_step == 0 {
            let voice = match c.behavior_state {
                8 => 3,
                9 => 0,
                _ => 6,
            };
            if !touch {
                self.state.investigation_frames = 10;
            }
            if let Some(p) = position {
                self.look_position(p, 0.1);
            }
            if self.draw_weapon(data, m, voice, timer) {
                return Ok(false);
            }
            if touch {
                self.unit.actor.flags &= !0x100;
            } else {
                self.state.patrol.blocked = 0;
            }
            self.state.patrol.counter = 0;
            if self.civilian() {
                self.state.behavior_time = 100;
            } else if !self.boss_search() {
                self.state.patrol.wall_attempts = 0;
            }
            self.unit.actor.behavior_step = 1;
        }
        if self.unit.actor.behavior_step == 1 && position.is_none_or(|p| self.look_position(p, 0.1))
        {
            if !self.civilian() {
                self.state.behavior_time = if touch { 0 } else { 50 };
            } else if self.unit.actor.behavior_state == 11 && position.is_some() {
                self.state.behavior_time = 1;
            }
            self.unit.actor.behavior_step = 2;
        }
        Ok(true)
    }

    fn injured_search(
        &mut self,
        roster: &Roster,
        data: &Resources,
        player: &Actor,
        m: &mut Mission,
    ) -> Result<bool> {
        let c = &self.unit.actor;
        if c.flags & 0x10000 != 0 {
            return Ok(false);
        }
        if let Some(t) = roster.actor(c.target, player) {
            let d = c.position - t.actor.position;
            if wrap(wrap(crate::math::atan2(d.x, d.z)) - c.rotation.y).abs() < FRAC_PI_2 {
                self.look_position(t.actor.position, 0.1);
            }
        }
        let c = &mut self.unit.actor;
        if c.behavior_step == 0 {
            self.state.patrol.blocked = 0;
            c.behavior_step = 1;
        }
        if c.behavior_step == 1 {
            m.alert(data, c, 12, 1)?;
            self.state.behavior_time = 0;
            c.behavior_step = 2;
        }
        Ok(c.behavior_step == 2)
    }

    pub(super) fn precaution(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        stage: &Stage,
        (player, technique): (&Actor, bool),
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let civilian = self.civilian();
        let boss = self.boss_search();
        let state = match self.unit.actor.behavior_state {
            9 => 9,
            _ if boss => 13,
            state => state,
        };
        if !matches!(state, 8 | 9 | 11)
            && self.draw_weapon(data, m, if state == 10 { 6 } else { 0 }, timer)
        {
            return Ok(());
        }
        if boss && self.boss_event(roster, m, technique) {
            return Ok(());
        }
        let ready = match state {
            8 | 9 | 11 => {
                if !self.face_evidence(roster, data, player, m, timer)? {
                    return Ok(());
                }
                self.unit.actor.behavior_step == 2
            }
            12 if !civilian => self.injured_search(roster, data, player, m)?,
            _ => {
                let c = &mut self.unit.actor;
                if !civilian && state == 10 && c.flags & 0x10000 != 0 {
                    return Ok(());
                }
                if c.behavior_step == 0 {
                    if state == 10 {
                        c.flags &= !0x100;
                        self.state.patrol.counter = 0;
                    }
                    self.state.behavior_time = if civilian { 100 } else { 0 };
                    c.behavior_step = 1;
                }
                c.behavior_step == 1
            }
        };
        if ready && civilian {
            let c = &mut self.unit.actor;
            if state == 11
                && c.flags & 0x100 != 0
                && (self.state.goal - c.stage_position).length_squared() > 800.
            {
                self.state.behavior_time = 100;
                c.flags &= !0x100;
            }
            self.civilian_escape(roster, data, stage, player, m, timer)?;
        } else if ready {
            let limits = Pursuit {
                range: if matches!(state, 8 | 11) {
                    20000.
                } else {
                    2500.
                },
                restricted: !boss,
            };
            self.pursue(roster, data, stage, m, limits, timer);
        }
        let check = if civilian {
            matches!(state, 12 | 13)
        } else {
            !boss && matches!(state, 11..=13)
        };
        if (ready || check) && self.update_alert(roster, data, stage, player, m, timer)? {
            return Ok(());
        }
        if state == 8 && self.state.investigation_frames > 0 {
            self.state.investigation_frames -= 1;
        }
        Ok(())
    }
}
