//! EM04's capture and EM05's looping grab. Both actors in the latter
//! count their own repetitions. Only a living victim can break out.
use super::*;
use crate::actors::player::sequence::{CLIP, HOLD, START_BLEND};

pub(in crate::actors::player) const CUT: u32 = 154;

pub(in crate::actors::player) fn hit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    world: u32,
) -> Result<bool> {
    let phase = ram.read::<i16>(actor + PHASE)?;
    if phase == 0 || phase >= 3 {
        return Ok(false);
    }
    let holder = ram.read(actor + PARTNER)?;
    if grab::released(ram, op::GrabTargetReleased, actor, holder)? != 0 {
        ram.write(actor + PHASE, bytes_of(&3i16))?;
        return Ok(false);
    }
    if !matches!((phase, ram.read::<i32>(actor + FRAME)?), (1, 50) | (2, 28)) {
        return Ok(false);
    }
    let victim = ram.read(actor + SUBJECT)?;
    damage_captive(host, ram, actor, victim, 10., 0, scene.args[1])?;
    let a = ram.read::<[f32; 4]>(actor + 32)?;
    let b = ram.read::<[f32; 4]>(ram.read::<u32>(actor + SUBJECT)? + 32)?;
    let cut: [f32; 4] = std::array::from_fn(|i| a[i] - b[i]);
    ram.write(
        world + std::mem::offset_of!(Scene, point) as u32,
        bytes_of(&cut),
    )?;
    Ok(true)
}

impl Player<'_, '_> {
    pub(in crate::actors::player) fn em04_capture(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let victim = self.read::<u32>(SUBJECT)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.write(STATE, 0x4000000u32)?;
            self.change(COMBAT, 0, 0x30040)?;
            self.change(FLAGS, 0, 32)?;
            strikes::end(self.ram, self.actor)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(87, 8)?;
            self.phase(1)?;
            return Ok(0);
        }
        if phase == 1 {
            if resume == 0 {
                return self.motion_events(15);
            }
            if self.read::<i32>(FRAME)? < 180 && self.ram.read::<u32>(victim + ACTION)? != 39 {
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
        self.ram.write(victim + CAMERA, &[0; 4])?;
        stealth::unpair(self.ram, self.actor)?;
        self.turn(PI)?;
        self.change(COMBAT, 0x30040, 0)?;
        self.change(FLAGS, 32, 0)?;
        actions::release(self.ram, self.actor, false)?;
        self.finish(69)?;
        Ok(0)
    }

    pub(in crate::actors::player) fn em04_captive(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(TARGET)?;
        self.write(MODEL + 380, 0u16)?;
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 64u32)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                strikes::end(self.ram, self.actor)?;
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => {
                self.write(CAMERA, [49i32, 45])?;
                self.change(MOTION, 0, 0x101)?;
                self.bind_throw(holder)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(88, 8)?;
                self.phase(2)?;
            }
            2 => {
                if resume == 0 {
                    if self.ram.read::<i16>(holder + PHASE)? == 1
                        && self.ram.read::<u32>(holder + ACTION)? != 38
                        && self.read::<f32>(72)? > 1.
                    {
                        self.phase(100)?;
                        return Ok(0);
                    }
                    if self.read::<i32>(FRAME)? == 153 {
                        return Ok(MATERIAL);
                    }
                }
                if actions::step(
                    self.ram,
                    self.actor,
                    op::ActorDrop,
                    10.,
                    0.2,
                    self.scene.pal != 0,
                )? != 0
                {
                    actions::finish(self.ram, self.actor)?;
                    return self.land_side(43, PI, 0, false);
                }
            }
            3 => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            100 => {
                self.turn(PI)?;
                self.change(MOTION, 0, 0x100)?;
                actions::release(self.ram, self.actor, false)?;
                self.rest(4)?;
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn em05_slide(&mut self, resume: u32) -> Result<u32> {
        if resume == 0 {
            match self.read::<i16>(PHASE)? {
                0 => {
                    self.change(FLAGS, 0, 16)?;
                    self.play(0, 0)?;
                    strikes::anchors(self.ram, self.actor)?;
                    self.write(892, 6f32)?;
                    self.write(CLIP, 115i32)?;
                    self.write(START_BLEND, 0i32)?;
                    self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 28)?)?;
                    self.write(LANDING, 53u8)?;
                }
                1 if (47..=70).contains(&self.read::<i32>(FRAME)?) => {
                    let speed = (self.read::<f32>(892)? - 0.1).max(0.);
                    self.write(892, speed)?;
                    self.slide_forward(speed)?;
                }
                _ => {}
            }
        }
        let next = self.attack_combo(op::AttackCombo, resume)?;
        if next == 0 && self.read::<u32>(ANIMATION)? == 0 {
            self.change(FLAGS, 0x50, 0)?;
            actions::release(self.ram, self.actor, false)?;
        }
        Ok(next)
    }

    fn em05_repeat(&mut self, phase: i16) -> Result<bool> {
        let count = self.read::<i16>(HOLD)?;
        self.write(HOLD, count.wrapping_add(1))?;
        if count < 2 {
            self.change(MOTION, 4, 0)?;
            self.phase(phase - 1)?;
            return Ok(true);
        }
        self.phase(phase + 1)?;
        Ok(false)
    }

    pub(in crate::actors::player) fn em05_grab(&mut self) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.write(STATE, 0x4000000u32)?;
            actions::behavior(self.ram, self.actor, 6)?;
            self.write(CAMERA, 0i32)?;
            self.change(FLAGS, 0x400, 32)?;
            self.change(COMBAT, 0, 0x30040)?;
            self.play(189, 6)?;
            self.write(HOLD, 0i16)?;
            self.phase(1)?;
            return Ok(0);
        }
        if phase == 1 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(190, 6)?;
            self.phase(2)?;
        }
        if matches!(phase, 1 | 2) && (!self.has(FLAGS, ENDED)? || self.em05_repeat(2)?) {
            return Ok(0);
        }
        if (1..=3).contains(&phase) {
            self.play(191, 6)?;
            self.phase(4)?;
        }
        if (1..=4).contains(&phase) && self.has(FLAGS, ENDED)? {
            stealth::unpair(self.ram, self.actor)?;
            self.change(FLAGS, 32, 0)?;
            self.change(COMBAT, 0x30040, 0)?;
            self.finish(59)?;
        }
        Ok(0)
    }

    fn em05_air(&mut self) -> Result<bool> {
        Ok(actions::step(
            self.ram,
            self.actor,
            op::AirAnimation,
            7.,
            0.2,
            self.scene.pal != 0,
        )? != 0)
    }

    pub(in crate::actors::player) fn em05_held(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(TARGET)?;
        let mut phase = self.read::<i16>(PHASE)?;
        if phase != 0
            && phase < 3
            && self.read::<f32>(72)? >= 1.
            && grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0
        {
            self.phase(20)?;
            phase = 20;
        }
        match phase {
            0 => {
                self.write(STATE, 0x4000000u32)?;
                actions::behavior(self.ram, self.actor, 6)?;
                self.change(FLAGS, 0, 0x4020a0)?;
                self.change(COMBAT, 0, 0x30040)?;
                self.write(HOLD, 0i16)?;
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => {
                self.write(CAMERA, 0i32)?;
                self.bind_throw(holder)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(192, 6)?;
                self.phase(2)?;
            }
            2..=5 => {
                if phase == 2 {
                    if !self.em05_air()? {
                        return Ok(0);
                    }
                    self.shared(193, 6)?;
                    self.phase(3)?;
                }
                if phase <= 3 && (!self.em05_air()? || self.em05_repeat(3)?) {
                    return Ok(0);
                }
                if phase <= 4 {
                    self.shared(194, 6)?;
                    self.phase(5)?;
                }
                if self.read::<i32>(FRAME)? == 50 && resume == 0 {
                    return Ok(MATERIAL);
                }
                if self.em05_air()? {
                    actions::finish(self.ram, self.actor)?;
                    self.change(FLAGS, 0x400020, 0)?;
                    self.change(COMBAT, 0x30040, 0)?;
                    self.write(STATE, 0x801000u32)?;
                    self.write(1820, [41i32, 42])?;
                    self.write(1788, [1i32, 0])?;
                    self.write(1212, 30i16)?;
                    self.write(FRAMES, 0i16)?;
                    self.change(MOTION, 0, 0x100)?;
                    self.turn(2.792527)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.play(41, 0)?;
                    self.phase(6)?;
                }
            }
            6 => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            20 => {
                self.change(FLAGS, 32, 0)?;
                self.change(COMBAT, 0x30040, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.finish(59)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
