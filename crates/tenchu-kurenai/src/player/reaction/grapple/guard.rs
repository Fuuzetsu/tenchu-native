use super::{FallEnd, Mission, Player, Resources, Result, Stage, wrap};

impl Player {
    pub(in crate::player) fn align_throw(
        &mut self,
        m: &Mission,
        id: usize,
        reverse: bool,
    ) -> Result<()> {
        let pose = m
            .combat
            .poses
            .get(&id)
            .ok_or("Missing Kurenai throw target pose")?;
        if reverse {
            self.set_yaw(wrap(pose.object_yaw + std::f32::consts::PI));
        } else {
            self.actor.rotation.y = wrap(pose.object_yaw);
            self.model.set_direction(self.actor.rotation);
        }
        self.actor.position = pose.translation;
        self.model.set_position(self.actor.position);
        Ok(())
    }

    pub(super) fn prepare_receiver(
        &mut self,
        m: &Mission,
        id: usize,
        flags: u64,
        hold: bool,
    ) -> Result<glam::Vec3> {
        let source = m
            .combat
            .partner(id)
            .ok_or("Missing Kurenai throw source state")?;
        self.actor.think(12);
        self.camera_action = 0;
        self.actor.action_flags = flags;
        self.actor.action_flags2 = (self.actor.action_flags2 | 0x18) & !0x800000;
        self.actor.flags |= 0x40;
        if hold {
            self.model.hold(true);
        }
        Ok(source.stage_position)
    }

    pub(super) fn throw_facing(
        &mut self,
        m: &Mission,
        id: usize,
        flags: u64,
        hold: bool,
    ) -> Result<()> {
        let source = self.prepare_receiver(m, id, flags, hold)?;
        let d = self.actor.stage_position - source;
        self.action_facing = wrap(crate::math::atan2(d.x, d.z));
        self.set_yaw(self.action_facing);
        Ok(())
    }

    pub(in crate::player) fn guard_grab(
        &mut self,
        data: &Resources,
        m: &mut Mission,
    ) -> Result<()> {
        let c = &self.actor;
        let id = c.damage.target.ok_or("Missing Kurenai throw target")?;
        let target = m
            .combat
            .partner(id)
            .ok_or("Missing Kurenai throw target state")?;
        if c.action == 0x44 && c.alternate_grab {
            return self.boss_strike(data, m, id, 9);
        }
        let action = if c.alternate_grab { 0x46 } else { c.action };
        if matches!(
            (action, c.definition),
            (0x42, 12 | 32..=34 | 49) | (0x44, 12)
        ) {
            return self.bite(data, m, id);
        }
        if action == 0x44 {
            if c.definition == 0 {
                return self.aerial_grab(data, m, id);
            }
            if matches!(c.definition, 2 | 3 | 6 | 10) {
                return self.boss_strike(data, m, id, c.definition);
            }
        }
        let (motion, blend, expected) = match (action, c.definition) {
            (0x42, 2 | 5 | 6 | 10) => (186, 0, 0x43),
            (0x42, 3 | 4 | 7 | 15..=31 | 35..=37 | 55..=57) => (186, 4, 0x43),
            (0x44, 5) => (156, 0, 0x45),
            (0x44, 25) => (188, 0, 0x45),
            (0x4d, 15 | 22..=31 | 55..=57) | (0x46, 22 | 23) => (154, 0, 0x4e),
            (0x44, 30 | 56) => (186, 4, 0x45),
            (0x46, 2) => (186, 0, 0x47),
            (0x46, 5 | 10) => (190, 0, 0x47),
            _ => {
                return Err(format!(
                    "Unimplemented Kurenai grab {:?} action {:#x}",
                    c.definition, c.action
                ));
            }
        };
        if self.actor.step == 0 {
            self.actor.think(11);
            if target.action != expected {
                self.actor.step = 2;
                return Ok(());
            }
            if target.step == 0 {
                return Ok(());
            }
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            self.camera_action = 0;
            self.actor.action_flags2 = (self.actor.action_flags2 | 8) & !0x800000;
            self.model.hold(true);
            self.align_throw(m, id, false)?;
            self.actor.begin_pair(m, id);
            self.change_motion(data, motion, blend)?;
            self.actor.step = 2;
        } else if self.actor.step == 2 {
            let action = target.action;
            if action == 0x48 {
                self.actor.change_action(0x49);
            } else if !self.grab_released(data, m, id, expected)?
                && (expected != 0x4e && action != expected || self.motion_end())
            {
                let blend = if expected != 0x4e && action != expected {
                    8
                } else {
                    0
                };
                self.actor.flags &= !0x30040;
                self.neutral_motion(data, blend, blend)?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Throw {
    first: i32,
    blend: i16,
    camera: u8,
    second: Option<i32>,
    down: Option<i32>,
    delay: i16,
    keep: bool,
}

impl Throw {
    fn select(action: i32, definition: u16) -> Result<Self> {
        let basic = Self {
            first: 187,
            blend: 4,
            camera: 33,
            second: None,
            down: None,
            delay: 0,
            keep: false,
        };
        let spin = Self {
            second: Some(188),
            down: Some(184),
            delay: 20,
            camera: 68,
            ..basic
        };
        let boss = Self {
            blend: 0,
            down: Some(185),
            delay: 30,
            camera: 48,
            ..spin
        };
        let kick = Self {
            blend: 0,
            down: Some(61),
            second: Some(162),
            keep: true,
            camera: 57,
            ..spin
        };
        Ok(match (action, definition) {
            (0x43, 15..=17 | 19..=29 | 36 | 37 | 55) => basic,
            (0x43, 18 | 35) => Self {
                blend: 2,
                camera: 59,
                delay: 30,
                down: Some(63),
                ..spin
            },
            (0x43, 30 | 56) | (0x45, 30 | 56) => spin,
            (0x43, 31 | 57) => Self { camera: 69, ..spin },
            (0x43, 3) => Self {
                down: Some(185),
                camera: 45,
                ..basic
            },
            (0x43, 4) => Self {
                delay: 100,
                camera: 47,
                keep: true,
                ..spin
            },
            (0x43, 5) => boss,
            (0x43, 10) => kick,
            (0x45, 3) => Self {
                first: 157,
                second: Some(158),
                blend: 0,
                delay: 2,
                camera: 46,
                ..spin
            },
            (0x45, 5) => Self {
                first: 157,
                second: Some(158),
                camera: 49,
                ..boss
            },
            (0x45, 10) => Self {
                first: 189,
                second: Some(161),
                camera: 58,
                ..kick
            },
            (0x45, 25) => Self {
                first: 189,
                blend: 0,
                camera: 63,
                down: Some(184),
                delay: 30,
                ..basic
            },
            (0x47, 10) => Self {
                first: 191,
                second: Some(160),
                camera: 56,
                keep: false,
                ..kick
            },
            _ => {
                return Err(format!(
                    "Unimplemented Kurenai receiver action {action:#x} from {definition}"
                ));
            }
        })
    }
}

impl Player {
    pub(in crate::player) fn guard_receiver(
        &mut self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let id = self
            .actor
            .damage
            .source
            .ok_or("Missing Kurenai throw source")?;
        if self.actor.action == 0x45 && self.actor.alternate_grab {
            return self.boss_receiver(data, stage, m, timer, (0x45, 9), id);
        }
        let action = if self.actor.alternate_grab {
            0x47
        } else {
            self.actor.action
        };
        let definition = self
            .actor
            .damage
            .target_motions
            .ok_or("Missing Kurenai throw motion table")?;
        match (action, definition) {
            (0x45, 0) => return self.aerial_victim(data, stage, m, id, timer),
            (0x45, 1) => return self.arcana_victim(data, stage, m, timer),
            (0x43, 32 | 33 | 49) => return self.dog_victim(data, m, id, timer),
            (0x43, 12 | 34) | (0x45, 12) => return self.bear_victim(data, m, id, timer),
            _ => (),
        }
        if (action, definition) == (0x47, 6) {
            return self.held_by_boss(data, m, id, timer);
        }
        if matches!(definition, 2 | 6 | 7) || (action, definition) == (0x47, 5) {
            return self.boss_receiver(data, stage, m, timer, (action, definition), id);
        }
        let (action, definition) = match (action, definition) {
            // EM05-1 uses the strike receiver (including its 0x44 release check).
            (0x4e, 23) => (0x45, 25),
            (0x4e, _) | (0x47, 22 | 23) => {
                return self.ambushed(data, stage, m, timer, id, definition);
            }
            _ => (action, definition),
        };
        let t = Throw::select(action, definition)?;
        let delayed = matches!(definition, 18 | 35);
        if self.actor.step == 0 {
            self.throw_facing(m, id, if delayed { 0x802004 } else { 0x2004 }, !delayed)?;
            self.target_motion(data, t.first, t.blend)?;
            self.start_fixed_fall(if delayed { 10. } else { 0.77 }, 0.2);
            self.actor.step = 1;
            return Ok(());
        }
        if self.actor.step == 1 {
            self.attacker_camera(m, id, t.camera);
            self.actor.step = 2;
            if !delayed {
                return Ok(());
            }
        }
        if self.actor.step == 2 {
            if t.down.is_none() && self.actor.life < 1. {
                self.actor.change_action(0x20);
                return Ok(());
            }
            if self.escape_grab(data, m, timer)? || self.grab_released(data, m, id, action - 1)? {
                return Ok(());
            }
            if delayed {
                self.actor.action_flags = 0x802004;
                // EM01 starts moving only once the first clip reaches its end.
                if self.fall_after_motion() {
                    self.end_fixed_fall();
                    self.actor.action_flags |= 0x810000;
                    self.target_motion(data, 188, 0)?;
                    self.start_fixed_fall(10., 0.2);
                    self.actor.step = 3;
                }
                return Ok(());
            }
            if !matches!(self.fixed_fall(), FallEnd::Ground) {
                return Ok(());
            }
            if let Some(second) = t.second {
                self.end_fixed_fall();
                self.target_motion(data, second, 0)?;
                self.start_fixed_fall(0.77, 0.2);
                self.actor.step = 3;
                return Ok(());
            }
            if t.down.is_none() {
                self.end_fixed_fall();
                return self.neutral_motion(data, 4, 4);
            }
        } else if self.actor.step == 3 && t.second.is_some() {
            if !matches!(self.fixed_fall(), FallEnd::Ground) {
                return Ok(());
            }
        } else {
            return self.stand_up(data, stage, m, m.game.cutscene_status, timer);
        }
        let motion = t.down.ok_or("Missing Kurenai knockdown")?;
        if delayed {
            self.end_fixed_fall();
        } else {
            self.actor.action_flags |= 0x810000;
            if !t.keep {
                self.change_motion(data, motion, 0)?;
            }
            self.end_fixed_fall();
            self.start_fixed_fall(0.77, 0.2);
        }
        self.thrown_down(
            if matches!(motion, 184 | 185 | 61) {
                62
            } else {
                64
            },
            t.delay,
        );
        Ok(())
    }
}
