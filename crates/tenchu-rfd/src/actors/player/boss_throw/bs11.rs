//! BS11 pairs the defender first during a grab and the attacker
//! first during a throw. The two grab hits follow the shot target.
use super::*;

pub(in crate::actors::player) const SHAKE: u32 = 138;
const GRIP_HIT: u32 = 139;
const FINAL_HIT: u32 = 140;

impl Player<'_, '_> {
    fn bs11_throw(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                if resume == 0 {
                    actions::behavior(self.ram, self.actor, 6)?;
                    self.write(MODEL + 380, 0u16)?;
                    self.write(STATE, 64u32)?;
                    self.change(COMBAT, 0, 64)?;
                    self.change(FLAGS, 0, 32)?;
                    strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                    self.write(POSITION, self.read::<[f32; 4]>(32)?)?;
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.play(85, 0)?;
                    strikes::end(self.ram, self.actor)?;
                    return self.call_out(SOUND, 32);
                }
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                if resume == 0 {
                    return self.motion_events(14);
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.phase(2)?;
            }
            2 => {}
            _ => return Ok(0),
        }
        stealth::unpair(self.ram, self.actor)?;
        self.change(COMBAT, 64, 0)?;
        self.change(FLAGS, 32, 0)?;
        actions::release(self.ram, self.actor, false)?;
        self.finish(12)?;
        Ok(0)
    }

    fn bs11_grab(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.write(STATE, 0x4000000u32)?;
            self.change(COMBAT, 0, 0x30040)?;
            self.change(FLAGS, 0, 32)?;
            self.write(CAMERA, 0i32)?;
            strikes::end(self.ram, self.actor)?;
            actions::release(self.ram, self.actor, false)?;
            self.play(189, 8)?;
            self.phase(1)?;
            return Ok(0);
        }
        if phase == 1 && resume != PLAY {
            let frame = self.read::<i32>(FRAME)?;
            if matches!(frame, 46 | 152) {
                let last = frame == 152;
                let (sound, echo) = if last { (0xd09, 28) } else { (0xd08, 32) };
                match resume {
                    0 => return self.call_out(SHAKE, if last { 2 } else { 0 }),
                    SHAKE => return self.call_out(SOUND, sound),
                    SOUND if self.scene.args[0] == sound => return self.call_out(SOUND, echo),
                    SOUND => {
                        let partner = self.read(PARTNER)?;
                        if target::player(self.ram, partner)? {
                            let id = self.ram.read::<u8>(partner + 915)?;
                            return self
                                .call_out(if last { FINAL_HIT } else { GRIP_HIT }, id.into());
                        }
                    }
                    _ => {}
                }
                if last {
                    self.phase(2)?;
                }
            }
        }
        if matches!(phase, 1 | 2) {
            if resume != PLAY {
                return self.motion_events(13);
            }
            let partner = self.read(PARTNER)?;
            if grab::released(self.ram, op::GrabTargetReleased, self.actor, partner)? != 0 {
                self.phase(100)?;
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.phase(100)?;
        } else if phase != 100 {
            return Ok(0);
        }
        actions::release(self.ram, self.actor, false)?;
        self.change(COMBAT, 0x30040, 0)?;
        self.finish(59)?;
        Ok(0)
    }

    fn bs11_held(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4800000u32)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                self.phase(1)?;
            }
            1 => {
                self.write(CAMERA, 0i32)?;
                strikes::end(self.ram, self.actor)?;
                stealth::link(self.ram, self.actor, holder)?;
                self.align_throw(holder)?;
                self.change(MOTION, 0, 0x101)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(190, 8)?;
                self.phase(2)?;
            }
            2 => {
                if resume == 0 && matches!(self.read::<i32>(FRAME)?, 45 | 153) {
                    return Ok(MATERIAL);
                }
                if self.has(FLAGS, ENDED)? {
                    stealth::unpair(self.ram, self.actor)?;
                    self.change(FLAGS, 0x2000, 0)?;
                    self.phase(3)?;
                } else if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0
                {
                    self.phase(13)?;
                }
            }
            3 => self.phase(4)?,
            4..=6 => {
                self.phase(6)?;
                if self.has(FLAGS, ENDED)? {
                    return self.land_side(41, PI, 0, true);
                }
            }
            7 => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            13 => {
                if resume == 0 {
                    return Ok(REATTACH);
                }
                return self.break_throw(holder, self.scene.args[2], 10);
            }
            _ => {}
        }
        Ok(0)
    }

    fn bs11_thrown(&mut self, resume: u32) -> Result<u32> {
        let attacker = self.read(TARGET)?;
        self.write(MODEL + 380, 0u16)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.change(FLAGS, 0x40000, 32)?;
                self.write(STATE, 0x880200u32)?;
                self.change(COMBAT, 0, 64)?;
                self.change(MOTION, 0, 1)?;
                self.write(776, self.scene.idle)?;
                self.write(784, self.scene.idle)?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                strikes::end(self.ram, self.actor)?;
                self.change(FLAGS, 0x20000, 0)?;
                self.phase(1)?;
            }
            1 => {
                self.write(CAMERA, [49i32, 33])?;
                self.change(FLAGS, 0, 0x100)?;
                self.write(1188, wrap(self.read::<f32>(HEADING)? + PI))?;
                self.bind_throw(attacker)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(86, 0)?;
                self.phase(2)?;
            }
            phase @ (2 | 3) => {
                if phase == 2 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    actions::release(self.ram, self.actor, false)?;
                    self.shared(87, 0)?;
                    actions::start(self.ram, self.actor)?;
                    self.write(CAMERA, 0i32)?;
                    self.phase(3)?;
                }
                if resume == 0 {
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
                    return self.call_out(SHAKE, 2);
                }
                if resume == SHAKE {
                    return self.call_out(SOUND, 8);
                }
                if resume == SOUND {
                    return self.call_out(VOICE, 9);
                }
                self.throw_landing(false, 88, 0x801000)?;
            }
            4 if self.has(FLAGS, ENDED)? => {
                self.write(1344, 120i16)?;
                self.fallen_pose(41, 0, true)?;
                self.turn(-1.3439035)?;
                self.play(41, 0)?;
                self.write(FRAMES, 0i16)?;
                self.phase(5)?;
            }
            5 => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn bs11_pair(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        match service {
            op::Bs11Throw => self.bs11_throw(resume),
            op::Bs11Thrown => self.bs11_thrown(resume),
            op::Bs11Grab => self.bs11_grab(resume),
            _ => self.bs11_held(resume),
        }
    }
}
