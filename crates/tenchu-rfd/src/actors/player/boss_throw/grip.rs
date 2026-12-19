//! BS00, BS16, BS17 and EM15 holds. The repeated damage belongs
//! to the victim in BS16 and to the attacker in BS17.
use super::*;

const TIMER: u32 = WORK + 52;

pub(in crate::actors::player) fn grip_damage<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    service: u32,
    resume: u32,
) -> Result<()> {
    if ram.read::<i16>(actor + PHASE)? != 2 {
        return Ok(());
    }
    let frame = ram.read::<i32>(actor + FRAME)?;
    let amount = match (service, resume) {
        (op::Bs00Held, 0) if matches!(frame, 68 | 223) => 10f32,
        (op::Bs16Held, 0) if (88..115).contains(&frame) && frame % 2 == 0 => 2.,
        (op::Bs17Grab, PLAY) if ram.read::<i16>(actor + TIMER)? % 30 == 0 => 10.,
        (op::Em15Held, 0) if frame >= 132 => 20.,
        _ => return Ok(()),
    };
    let partner = ram.read(actor + PARTNER)?;
    let (victim, source) = if service == op::Bs17Grab {
        (partner, actor)
    } else {
        (actor, partner)
    };
    damage::request(
        host,
        ram,
        op::DamageActor,
        [victim, source, amount.to_bits(), scene.args[1]],
    )?;
    Ok(())
}

impl Player<'_, '_> {
    fn start_grip(&mut self, service: u32) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(STATE, 0x4000000u32)?;
        self.change(COMBAT, 0, 0x30040)?;
        if service == op::Bs17Capture {
            self.change(FLAGS, 0, 32)?;
            self.write(CAMERA, 49i32)?;
            self.write(SHOT, 32i32)?;
        } else {
            self.change(FLAGS, 0, 0x2020)?;
            if service == op::Bs17Grab {
                self.write(TIMER, 0i16)?;
            }
        }
        strikes::end(self.ram, self.actor)?;
        actions::release(self.ram, self.actor, false)?;
        if !matches!(service, op::Bs16Grab | op::Em15Grab) {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
        }
        let clip = match service {
            op::Bs17Capture => 191,
            op::Bs17Grab => 193,
            _ => 189,
        };
        self.play(clip, 8)?;
        self.phase(1)
    }

    fn bs17_hold(&mut self, phase: i16, resume: u32) -> Result<u32> {
        if resume == 0 {
            return self.motion_events((phase + 11) as u32);
        }
        match phase {
            1 if self.has(FLAGS, ENDED)? => {
                self.play(194, 8)?;
                self.phase(2)?;
                self.motion_events(13)
            }
            2 => {
                let timer = self.read::<i16>(TIMER)?.wrapping_add(1);
                self.write(TIMER, timer)?;
                if timer < if self.scene.pal != 0 { 50 } else { 60 } {
                    return Ok(0);
                }
                self.play(195, 8)?;
                self.phase(3)?;
                self.motion_events(14)
            }
            3 if self.has(FLAGS, ENDED)? => {
                stealth::unpair(self.ram, self.actor)?;
                self.phase(100)?;
                self.finish_grip(op::Bs17Grab)
            }
            _ => Ok(0),
        }
    }

    fn finish_grip(&mut self, service: u32) -> Result<u32> {
        self.change(COMBAT, 0x30040, 0)?;
        if service == op::Bs17Capture {
            self.change(FLAGS, 32, 0)?;
        } else {
            self.change(FLAGS, 0x2020, 0)?;
        }
        let turn = match service {
            op::Bs16Grab => Some(wrap(-1.2217305)),
            op::Bs00Grab => Some(std::f32::consts::FRAC_PI_6),
            op::Em15Grab => Some(PI),
            _ => None,
        };
        if let Some(angle) = turn {
            self.turn(angle)?;
            self.change(MOTION, 0, 0x300)?;
        }
        actions::release(self.ram, self.actor, false)?;
        self.finish(59)?;
        Ok(0)
    }

    pub(in crate::actors::player) fn grip(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match (service, phase) {
            (_, 0) => {
                self.start_grip(service)?;
                return Ok(0);
            }
            (op::Bs17Grab, 1..=3) => return self.bs17_hold(phase, resume),
            (op::Bs17Capture, 1) => {
                if resume == 0 {
                    return self.motion_events(16);
                }
                let victim = self.read::<u32>(SUBJECT)?;
                if self.ram.read::<u32>(victim + ACTION)? != 39 {
                    self.phase(100)?;
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.phase(100)?;
                stealth::unpair(self.ram, self.actor)?;
            }
            (op::Bs17Capture, 100) => stealth::unpair(self.ram, self.actor)?,
            (_, 100) => {}
            (op::Bs00Grab | op::Bs16Grab | op::Em15Grab, 1 | 2) => {
                if phase == 1 {
                    self.phase(2)?;
                }
                if resume == 0 && service != op::Em15Grab {
                    return self.motion_events(if service == op::Bs16Grab { 11 } else { 8 });
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                stealth::unpair(self.ram, self.actor)?;
                self.phase(100)?;
            }
            _ => return Ok(0),
        }
        self.finish_grip(service)
    }

    fn grip_start_victim(&mut self, service: u32) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        let captured = matches!(service, op::Bs17Held | op::Bs17CaptureVictim);
        if service == op::Bs17CaptureVictim {
            self.write(CAMERA, 49i32)?;
            self.write(SHOT, 38i32)?;
        }
        self.write(STATE, if captured { 64u32 } else { 0x4800200 })?;
        self.change(FLAGS, 0, 0x21a0)?;
        self.change(COMBAT, 0, 64)?;
        if service == op::Bs00Held {
            self.change(MOTION, 0, 0x101)?;
        }
        strikes::end(self.ram, self.actor)?;
        self.phase(1)
    }

    fn pair_grip(&mut self, service: u32, holder: u32) -> Result<()> {
        let clip = match service {
            op::Bs17Held => {
                self.write(CAMERA, 49i32)?;
                self.write(SHOT, 40i32)?;
                196
            }
            op::Bs17CaptureVictim => 192,
            op::Em15Held => {
                self.write(CAMERA, 49i32)?;
                self.write(SHOT, 42i32)?;
                self.change(MOTION, 0, 0x101)?;
                190
            }
            _ => 190,
        };
        self.bind_throw(holder)?;
        if !matches!(service, op::Em15Held | op::Bs00Held) {
            self.change(MOTION, 0, 0x101)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.shared(clip, 8)?;
        self.phase(2)
    }

    fn bs17_victim(&mut self, holder: u32, capture: bool, phase: i16, resume: u32) -> Result<u32> {
        match (capture, phase) {
            (true, 2) => {
                if self.ram.read::<i16>(holder + PHASE)? == 1
                    && self.ram.read::<u32>(holder + ACTION)? != 38
                {
                    self.phase(100)?;
                    return Ok(0);
                }
            }
            (true, 100) => {
                return self.escape_capture(self.read(PARTNER)?, self.scene.args[2], 0, 0x8f0004);
            }
            (false, 2..=5) => {
                if phase == 2 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.shared(197, 0)?;
                    self.phase(3)?;
                }
                if phase <= 3 {
                    if self.ram.read::<i16>(holder + PHASE)? < 3 {
                        return Ok(0);
                    }
                    self.phase(4)?;
                }
                if phase <= 4 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.shared(198, 0)?;
                    self.phase(5)?;
                }
                if self.read::<i32>(FRAME)? == 39 && resume == 0 {
                    return Ok(MATERIAL);
                }
            }
            (true, 3) | (false, 6) => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            _ => return Ok(0),
        }
        if !self.has(FLAGS, ENDED)? {
            return Ok(0);
        }
        self.write(CAMERA, 0i32)?;
        self.land_side(41, PI, 0, true)
    }

    fn em15_held(&mut self, phase: i16, resume: u32) -> Result<u32> {
        if phase == 6 {
            return self.knockdown(self.kind::<u8>(0)? < 3, resume);
        }
        if !(2..=5).contains(&phase) {
            return Ok(0);
        }
        if phase <= 3 && resume == 0 {
            if phase == 2 && self.read::<i32>(FRAME)? >= 132 {
                self.phase(3)?;
            }
            return self.events(self.scene.args[0]);
        }
        if resume == PLAY {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.write(CAMERA, 0i32)?;
            actions::start(self.ram, self.actor)?;
            self.phase(phase + 1)?;
        }
        if phase < 5 && resume != MATERIAL {
            if actions::step(
                self.ram,
                self.actor,
                op::ActorDrop,
                10.,
                0.2,
                self.scene.pal != 0,
            )? == 0
            {
                return Ok(0);
            }
            actions::finish(self.ram, self.actor)?;
            return Ok(MATERIAL);
        }
        if resume == MATERIAL {
            self.phase(phase + 1)?;
        }
        if !self.has(FLAGS, ENDED)? {
            return Ok(0);
        }
        self.fallen_pose(43, 0, false)?;
        self.play(43, 0)?;
        self.after_fall()
    }

    pub(in crate::actors::player) fn gripped(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let capture = service == op::Bs17CaptureVictim;
        if capture {
            self.write(MODEL + 380, 0u16)?;
        }
        let holder = self.read(if matches!(service, op::Bs17Held | op::Bs17CaptureVictim) {
            TARGET
        } else {
            PARTNER
        })?;
        match (service, phase) {
            (_, 0) => self.grip_start_victim(service)?,
            (_, 1) => self.pair_grip(service, holder)?,
            (op::Bs17Held | op::Bs17CaptureVictim, _) => {
                return self.bs17_victim(holder, capture, phase, resume);
            }
            (op::Em15Held, _) => return self.em15_held(phase, resume),
            (_, 2 | 3) => {
                if phase == 2 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.phase(3)?;
                }
                if service == op::Bs16Held {
                    self.turn(-FRAC_PI_2)?;
                    self.write(148, 0u32)?;
                    let source = self.read::<u32>(TARGET)?;
                    self.ram.write(source + 148, &[0; 4])?;
                    self.action(81)?;
                } else {
                    self.fallen_pose(43, 20, false)?;
                    self.play(43, 0)?;
                    self.turn(PI)?;
                    return self.after_fall();
                }
            }
            (op::Bs00Held, 4) => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            _ => {}
        }
        Ok(0)
    }
}
