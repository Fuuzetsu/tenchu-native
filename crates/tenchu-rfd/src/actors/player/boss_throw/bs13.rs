//! BS13 and BS19 share the throw clips. BS19 follows the holder during
//! the grab and snaps to the landing height between drops.
use super::*;

const SPARK: u32 = 142;
pub(in crate::actors::player) const DROP_SHAKE: u32 = 84;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn bs13_grab(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.change(COMBAT, 0, 0x30000)?;
            self.write(STATE, 0x4000000u32)?;
            if self.has(FLAGS, 16)? {
                actions::release(self.ram, self.actor, true)?;
            }
            strikes::end(self.ram, self.actor)?;
            self.write(CAMERA, 0i32)?;
            self.change(COMBAT, 0, 64)?;
            self.change(FLAGS, 0, 32)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(189, 8)?;
            self.phase(1)?;
            return Ok(0);
        }
        if matches!(phase, 1 | 2) {
            if resume == 0 {
                if phase == 1 && self.read::<i32>(FRAME)? >= 57 {
                    self.change(FLAGS, 0, 0x400000)?;
                    self.phase(2)?;
                }
                return self.events(self.scene.args[0]);
            }
            if grab::released(
                self.ram,
                op::GrabTargetReleased,
                self.actor,
                self.read(PARTNER)?,
            )? != 0
            {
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
        self.turn(2.3212879)?;
        self.change(COMBAT, 0x30040, 0)?;
        self.finish(59)?;
        Ok(0)
    }

    fn bs13_drop(&mut self, follow: bool, resume: u32) -> Result<u32> {
        match resume {
            0 => {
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
                return Ok(if follow { DROP_SHAKE } else { MATERIAL });
            }
            MATERIAL => return Ok(DROP_SHAKE),
            DROP_SHAKE => return self.call_out(SOUND, 8),
            SOUND => return self.call_out(VOICE, 9),
            _ => {}
        }
        self.change(MOTION, 0, 1)?;
        self.move_to_hip()?;
        self.shared(199, 0)?;
        if follow {
            self.write(POSITION + 4, self.read::<f32>(684)?)?;
        }
        self.write(STATE, 0x801200u32)?;
        actions::start(self.ram, self.actor)?;
        self.phase(4)?;
        Ok(0)
    }

    pub(in crate::actors::player) fn bs13_held(
        &mut self,
        follow: bool,
        resume: u32,
    ) -> Result<u32> {
        let holder = self.read(PARTNER)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                if !follow {
                    self.write(CAMERA, 0i32)?;
                }
                self.write(STATE, 0x4800200u32)?;
                strikes::end(self.ram, self.actor)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                self.phase(1)?;
            }
            1 => {
                if follow {
                    self.write(CAMERA, 0i32)?;
                }
                self.change(MOTION, 0, 0x101)?;
                self.match_carrier(holder)?;
                self.write(HEADING, self.ram.read::<f32>(holder + 52)?)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(190, 8)?;
                stealth::link(self.ram, holder, self.actor)?;
                self.phase(2)?;
            }
            2 => {
                if follow {
                    self.match_carrier(holder)?;
                }
                if self.read::<i32>(FRAME)? >= 70 {
                    actions::start(self.ram, self.actor)?;
                    stealth::unpair(self.ram, self.actor)?;
                    self.change(FLAGS, 0x2000, 0)?;
                    self.phase(3)?;
                } else if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0
                {
                    self.phase(13)?;
                }
            }
            3 => return self.bs13_drop(follow, resume),
            4 => {
                if actions::step(
                    self.ram,
                    self.actor,
                    op::ActorDrop,
                    2.,
                    0.2,
                    self.scene.pal != 0,
                )? != 0
                {
                    actions::finish(self.ram, self.actor)?;
                    return self.land_side(43, -0.69813174, 0, true);
                }
            }
            5 => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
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

    pub(in crate::actors::player) fn arm_capture(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.write(STATE, 0x4000000u32)?;
            self.change(COMBAT, 0, 0x30040)?;
            self.change(FLAGS, 0, 32)?;
            strikes::end(self.ram, self.actor)?;
            actions::release(self.ram, self.actor, true)?;
            self.play(191, 8)?;
            self.phase(1)?;
            return Ok(0);
        }
        if phase == 1 {
            let frame = self.read::<i32>(FRAME)?;
            if resume == 0 && frame == 75 {
                return Ok(SPARK);
            }
            if resume != PLAY {
                return self.motion_events(15);
            }
            if frame < 321 && self.ram.read::<u32>(self.read::<u32>(SUBJECT)? + ACTION)? != 39 {
                self.phase(100)?;
                return Ok(0);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.phase(100)?;
        } else if phase != 100 {
            return Ok(0);
        }
        stealth::unpair(self.ram, self.actor)?;
        self.change(COMBAT, 0x30040, 0)?;
        self.change(FLAGS, 32, 0)?;
        self.finish(59)?;
        Ok(0)
    }

    pub(in crate::actors::player) fn arm_victim(&mut self) -> Result<u32> {
        self.write(MODEL + 380, 0u16)?;
        let holder = self.read::<u32>(TARGET)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 64u32)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                strikes::end(self.ram, self.actor)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                self.bind_throw(holder)?;
                self.write(CAMERA, [49i32, 44])?;
                self.change(FLAGS, 16, 0)?;
                self.change(MOTION, 0, 0x101)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(192, 8)?;
                self.phase(2)?;
                return Ok(0);
            }
            2 => {
                if self.ram.read::<i16>(holder + PHASE)? == 1
                    && self.ram.read::<i32>(holder + ACTION)? != 38
                {
                    self.phase(3)?;
                    return Ok(0);
                }
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.phase(3)?;
            }
            3 => {}
            _ => return Ok(0),
        }
        self.write(MODEL + 128, 0f32)?;
        self.write(1780, 1u8)?;
        self.write(948, 0i32)?;
        self.action(85)?;
        Ok(0)
    }
}
