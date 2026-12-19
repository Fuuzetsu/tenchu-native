//! EM08 pairs on the first tick the holder is ready, even when the
//! captive runs second in the same update. The two land independently.
use super::*;
use crate::actors::player::sequence::HOLD;

pub(in crate::actors::player) const CUT: u32 = 161;

pub(in crate::actors::player) fn hit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    world: u32,
) -> Result<bool> {
    if ram.read::<i16>(actor + PHASE)? != 1
        || !matches!(ram.read::<i32>(actor + FRAME)?, 80 | 108 | 120)
    {
        return Ok(false);
    }
    damage_captive(
        host,
        ram,
        actor,
        ram.read(actor + SUBJECT)?,
        5.,
        0,
        scene.args[1],
    )?;
    cut_vector(ram, actor, world)?;
    Ok(true)
}

impl Player<'_, '_> {
    fn em08_fall(&mut self, captive: bool, resume: u32) -> Result<u32> {
        if resume == 0 {
            if !captive {
                return self.motion_events(10);
            }
            if self.read::<i32>(FRAME)? == 30 {
                return Ok(MATERIAL);
            }
        }
        if resume == CUT {
            let victim = self.read::<u32>(SUBJECT)?;
            let queue: health::Queue = self.ram.read(self.scene.args[2])?;
            queue.grapple(self.ram, victim, self.ram.read(victim + TARGET)?, victim)?;
        }
        if actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            9.,
            0.2,
            self.scene.pal != 0,
        )? == 0
        {
            return Ok(0);
        }
        actions::finish(self.ram, self.actor)?;
        if captive {
            self.change(FLAGS, 32, 0)?;
        } else {
            stealth::unpair(self.ram, self.actor)?;
        }
        self.change(COMBAT, 0x30040, 0)?;
        self.change(MOTION, 1, 0)?;
        self.down_pose(41, 30, true)?;
        self.write(FRAMES, 0i16)?;
        self.change(MOTION, 0, 0x100)?;
        self.turn(if captive { 2.4783676 } else { 2.7052605 })?;
        actions::release(self.ram, self.actor, true)?;
        self.play(41, 0)?;
        self.phase(if captive { 3 } else { 2 })?;
        Ok(0)
    }

    pub(in crate::actors::player) fn em08_drop(
        &mut self,
        captive: bool,
        resume: u32,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match (captive, phase) {
            (false, 0) => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.change(COMBAT, 0, 0x30040)?;
                self.change(FLAGS, 0, 32)?;
                self.change(MOTION, 0, 1)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, 0)?;
                actions::start(self.ram, self.actor)?;
                self.phase(1)?;
            }
            (true, 0 | 1) => {
                let holder = self.read::<u32>(TARGET)?;
                if phase == 0 {
                    self.write(STATE, 0x4000000u32)?;
                    actions::behavior(self.ram, self.actor, 6)?;
                    self.write(CAMERA, 0i32)?;
                    self.change(FLAGS, 0, 0x4020a0)?;
                    self.change(COMBAT, 0, 0x30040)?;
                    actions::start(self.ram, self.actor)?;
                    if self.ram.read::<i16>(holder + PHASE)? == 0 {
                        self.phase(1)?;
                        return Ok(0);
                    }
                }
                self.bind_throw(holder)?;
                self.change(MOTION, 0, 0x101)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(190, 0)?;
                self.write(HOLD, 0i16)?;
                self.phase(2)?;
            }
            (true, 2) | (false, 1) => return self.em08_fall(captive, resume),
            (true, 3) | (false, 2) => return self.knockdown(self.kind::<u8>(0)? < 3, resume),
            (true, 20) => {
                self.change(FLAGS, 32, 0)?;
                self.change(COMBAT, 0x30040, 0)?;
                actions::release(self.ram, self.actor, true)?;
                self.finish(59)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
