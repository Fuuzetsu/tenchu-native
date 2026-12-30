use super::{FallEnd, Mission, Player, Resources, Result, Stage};
use tenchu_assets::kurenai::sequence::Event;

impl Player {
    pub(super) fn boss_strike(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        id: usize,
        boss: u16,
    ) -> Result<()> {
        let target = m
            .combat
            .partner(id)
            .ok_or("Missing Kurenai boss strike target")?;
        let action = target.action;
        if self.actor.step == 0 {
            self.actor.think(11);
            if target.step == 0 {
                return Ok(());
            }
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            self.camera_action = 0;
            self.actor.action_flags2 |= 8;
            if boss == 9 {
                self.actor.action_flags2 |= 0x800000;
            } else if boss != 2 {
                self.actor.action_flags2 &= !0x800000;
            }
            self.model.hold(true);
            self.align_throw(m, id, boss == 3)?;
            match boss {
                9 => {
                    self.actor.begin_pair(m, id);
                    self.target_motion(data, 186, 2)?;
                    self.start_fixed_fall(0.77, 0.2);
                    if self.actor.definition == 1 || self.actor.status & 0x80 != 0 {
                        self.weapons
                            .event(Event::HideWeaponOnce, &self.actor, &mut self.model);
                    }
                }
                10 => {
                    self.actor.begin_pair(m, id);
                    self.change_motion(data, 188, 0)?;
                }
                _ => {
                    self.change_motion(data, 156, if boss == 3 { 2 } else { 0 })?;
                    self.actor.begin_pair(m, id);
                }
            }
            self.actor.step = 2;
            return Ok(());
        }
        if boss == 9 {
            if !matches!(self.fixed_fall(), FallEnd::Playing) {
                self.end_fixed_fall();
                self.neutral_motion(data, 0, 0)?;
            }
            return Ok(());
        }
        if boss == 10 && self.actor.step == 3 {
            self.actor.clash_frames -= 1;
            if self.actor.clash_frames < 0 {
                self.actor.flags &= !0x30040;
                self.neutral_motion(data, 0, 0)?;
            }
            return Ok(());
        }
        if boss == 2
            && self.actor.step == 2
            && self.model.frame > 0.3 * f32::from(data.resolve(self.selected_motion)?.end)
        {
            self.actor.end_pair(m, false);
            self.actor.step = 3;
        }
        if boss == 3 && self.grab_released(data, m, id, 0x45)? {
            return Ok(());
        }
        if action == 0x48 {
            self.actor.change_action(0x49);
        } else if (boss == 3 || !self.grab_released(data, m, id, 0x45)?)
            && (self.motion_end() || boss == 6 && action != 0x45)
        {
            if boss == 10 {
                m.kill_tech_camera(id, true);
                self.actor.clash_frames = 20;
                self.actor.step = 3;
            } else {
                self.actor.flags &= !0x30040;
                self.neutral_motion(data, 4, 4)?;
            }
        }
        Ok(())
    }

    fn special_victim(&mut self, data: &Resources, m: &mut Mission, id: usize) -> Result<()> {
        let step = self.actor.step;
        match step {
            0 => {
                self.throw_facing(m, id, 0x2000002004, true)?;
                self.actor.action_flags2 |= 0x800000;
                self.change_motion(data, 187, 2)?;
                self.start_fixed_fall(0.77, 0.2);
                self.actor.step = 1;
            }
            1 | 2 => {
                if self.actor.step == 1 {
                    self.attacker_camera(m, id, 55);
                }
                self.actor.step = 3;
            }
            3 if !matches!(self.fixed_fall(), FallEnd::Playing) => {
                self.end_fixed_fall();
                self.actor.action_flags = 0x20;
                self.actor.step = 4;
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn boss_receiver(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
        kind: (i32, u16),
        id: usize,
    ) -> Result<()> {
        let (motion, flags, camera, fall) = match kind {
            (0x43 | 0x47, 2) => (187, 0x2000, 67, false),
            (0x45, 2) => (157, 0x2004, 72, true),
            (0x47, 5) => (191, 0x2004, 66, true),
            (0x43, 6) => (187, 0x2000, 50, false),
            (0x45, 6) => (157, 0x2004, 52, true),
            (0x43, 7) => (187, 0x2000, 54, true),
            (0x45, 9) => return self.special_victim(data, m, id),
            _ => return Err(format!("Unknown Kurenai boss throw {kind:?}")),
        };
        if self.actor.step == 0 {
            self.throw_facing(m, id, flags, true)?;
            self.target_motion(data, motion, 0)?;
            if fall {
                self.start_fixed_fall(0.77, 0.2);
            }
            self.actor.step = 1;
            return Ok(());
        }
        if self.actor.step == 1 {
            self.attacker_camera(m, id, camera);
            self.actor.step = 2;
            if kind == (0x47, 5) {
                return Ok(());
            }
        }
        let expected = kind.0 - 1;
        if self.actor.step == 2 {
            let release_first = kind == (0x45, 2);
            if release_first && self.grab_released(data, m, id, expected)?
                || kind != (0x47, 5) && self.escape_grab(data, m, timer)?
                || !release_first && self.grab_released(data, m, id, expected)?
            {
                return Ok(());
            }
        }
        // The fall and stand-up steps can outlast the attacker's task.
        let attacker_action = || {
            m.combat
                .partner(id)
                .map(|partner| partner.action)
                .ok_or("Missing Kurenai boss throw partner")
        };
        match (kind, self.actor.step) {
            ((0x43 | 0x47, 2), 2) => {
                if attacker_action()? != expected || self.actor.offset_partner.is_none() {
                    if self.actor.life >= 1. {
                        self.neutral_motion(data, 16, 16)?;
                    }
                } else if self.model.index > 94 {
                    self.start_fixed_fall(0.77, 0.2);
                    self.actor.step = 3;
                }
            }
            ((0x43 | 0x47, 2), 3) => {
                if !self.grab_released(data, m, id, expected)?
                    && !matches!(self.fixed_fall(), FallEnd::Playing)
                {
                    self.continue_throw(data, 188)?;
                }
            }
            ((0x43 | 0x47, 2), 4) => {
                if !matches!(self.fixed_fall(), FallEnd::Playing) {
                    self.end_fixed_fall();
                    self.change_motion(data, 182, 2)?;
                    self.thrown_down(64, 100);
                }
            }
            ((0x45, 2), 2) => {
                if !matches!(self.fixed_fall(), FallEnd::Playing) {
                    self.end_fixed_fall();
                    self.actor.action_flags |= 0x810000;
                    self.change_motion(data, 63, 0)?;
                    self.thrown_down(64, 170);
                }
            }
            ((0x47, 5), 2) => {
                if self.motion_end() {
                    self.actor.action_flags &= !0x2000;
                    self.throw_hit(m, id, 0x2080)?;
                    self.actor.damage.angle = self.actor.rotation.y;
                    self.actor.flags |= 0x40000000;
                }
            }
            ((0x43, 6), 2) => {
                if self.motion_end() {
                    self.throw_hit(m, id, 0x2047)?;
                } else if attacker_action()? != 0x42 {
                    if self.actor.life < 1. {
                        self.actor.change_action(0x20);
                    } else {
                        self.neutral_motion(data, 4, 4)?;
                    }
                }
            }
            ((0x45, 6), 2) => {
                if self.model.frame < f32::from(data.resolve(self.selected_motion)?.end) * 0.86
                    && attacker_action()? != 0x44
                {
                    self.throw_hit(m, id, 0x2040)?;
                } else if self.fall_after_motion() {
                    self.continue_throw(data, 158)?;
                }
            }
            ((0x45, 6), 3) => {
                if self.fall_after_motion() {
                    self.end_fixed_fall();
                    self.change_motion(data, 184, 0)?;
                    self.thrown_down(62, 10);
                }
            }
            ((0x43, 7), 2) => {
                if !matches!(self.fixed_fall(), FallEnd::Playing) {
                    self.end_fixed_fall();
                    self.actor.action_flags |= 0x810000;
                    self.thrown_down(62, 10);
                }
            }
            _ => self.stand_up(data, stage, m, m.game.cutscene_status, timer)?,
        }
        Ok(())
    }

    fn continue_throw(&mut self, data: &Resources, next: i32) -> Result<()> {
        self.end_fixed_fall();
        self.actor.action_flags |= 0x810000;
        self.target_motion(data, next, 0)?;
        self.start_fixed_fall(0.77, 0.2);
        self.actor.step += 1;
        Ok(())
    }

    pub(super) fn throw_hit(&mut self, m: &mut Mission, id: usize, flags: u32) -> Result<()> {
        self.actor.action_flags |= 4;
        self.actor.strike.damage = 0.;
        m.change_damage(&mut self.actor, &mut self.model, id, flags)
    }

    pub(super) fn thrown_down(&mut self, stand: i32, delay: i16) {
        self.knockdown.stand = stand;
        self.knockdown.delay = delay;
        self.actor.step += 1;
    }
}
