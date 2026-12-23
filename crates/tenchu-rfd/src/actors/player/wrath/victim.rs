//! Rikimaru's victim takes damage on landing. Ayame's takes damage
//! on release, before dropping.
use super::*;
use crate::{
    actors::{damage as hits, effects},
    host::Host,
};

const VOICE: u32 = 91;
pub(in crate::actors::player) const CUT: u32 = 92;
pub(in crate::actors::player) const DAMAGE: u32 = 93;
const SOUND: u32 = 28;

fn health_bar(ram: &mut Memory<'_>, actor: u32, queue: u32, enemy: bool) -> Result<()> {
    let health: health::Queue = ram.read(queue)?;
    health.change(ram, actor)?;
    if enemy {
        let attacker = ram.read::<u32>(actor + 1168)?;
        health::show_nonplayer(ram, actor, attacker, queue)?;
    }
    Ok(())
}

pub(in crate::actors::player) fn damage<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    ayame: bool,
) -> Result<()> {
    let [_, context, queue] = scene.args;
    let attacker = ram.read::<u32>(actor + TARGET)?;
    let op = if ayame {
        op::ApplyDamage
    } else {
        op::DamageActor
    };
    hits::request(host, ram, op, [actor, attacker, 2000f32.to_bits(), context])?;
    health_bar(ram, actor, queue, true)
}

fn landed(ram: &mut Memory<'_>, actor: u32, scene: &Scene) -> Result<bool> {
    if actions::step(ram, actor, op::ActorDrop, 0.77, 0.2, scene.pal != 0)? == 0 {
        return Ok(false);
    }
    actions::finish(ram, actor)?;
    Ok(true)
}

pub(in crate::actors::player) fn land<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
) -> Result<bool> {
    if !landed(ram, actor, scene)? {
        return Ok(false);
    }
    ram.write(actor + DETAIL, &[1, 1])?;
    damage(host, ram, actor, scene, false)?;
    ram.write(actor + PHASE, bytes_of(&5i16))?;
    Ok(true)
}

impl Player<'_, '_> {
    pub(super) fn wrath_health(&mut self, enemy: bool) -> Result<()> {
        health_bar(self.ram, self.actor, self.scene.args[2], enemy)
    }

    fn bind_victim(&mut self, ayame: bool) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        if !ayame {
            self.write(CAMERA, 0u32)?;
        }
        self.write(STATE, 0x80000u32)?;
        self.change(COMBAT, 0, 0x30040)?;
        let target = self.read::<u32>(TARGET)?;
        if ayame {
            self.change(FLAGS, 0, 0x2000)?;
        } else {
            self.write(1264, 10_000_000f32)?;
            self.write(FRAME, 0u32)?;
            let heading = self.ram.read::<f32>(target + 52)?;
            self.write(HEADING, wrap(heading + PI))?;
        }
        let queue: health::Queue = self.ram.read(self.scene.args[2])?;
        effects::clear(self.ram, self.actor, queue.status)?;
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, true)?;
        }
        if ayame {
            self.change(MOTION, 0, 1)?;
        } else {
            self.write(
                636,
                self.ram.read::<f32>(target + 36)? - self.read::<f32>(POSITION + 4)?,
            )?;
            self.change(MOTION, 1, 0)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.shared(99, if ayame { 4 } else { 0 })?;
        actions::start(self.ram, self.actor)?;
        self.write(RELEASE, 0i16)?;
        self.phase(1)
    }

    fn wrath_recovery(&mut self, ayame: bool) -> Result<()> {
        if !ayame {
            self.change(COMBAT, 64, 0)?;
        }
        if self.read::<f32>(72)? < 1. {
            if ayame {
                self.action(24)?;
            }
            self.write(STATE, 0x80u32)?;
            if !ayame {
                self.action(24)?;
            }
            return Ok(());
        }
        self.write(STATE, 0x801000u32)?;
        actions::release(self.ram, self.actor, ayame)?;
        self.write(WORK + 76, [43i32, 44])?;
        self.write(WORK + 44, [1i32, 0])?;
        target::rotate(self.ram, self.actor, 0.43633232)?;
        self.play(43, 0)?;
        self.write(TIMER, self.wrath_second())?;
        self.write(FRAMES, 0i16)?;
        self.phase(if ayame { 3 } else { 6 })
    }

    fn ayame_victim(&mut self, resume: u32, fx: &mut Effects<'_>) -> Result<u32> {
        match resume {
            VOICE => {
                let group = self.ram.read::<u32>(self.scene.args[0] + 8)?;
                let sound = self
                    .ram
                    .read::<i16>(group + 2 * (self.rng.next() as u32 & 3))?;
                self.ram.write(
                    self.world + std::mem::offset_of!(Scene, args) as u32,
                    bytes_of(&(sound as i32)),
                )?;
                return Ok(SOUND);
            }
            SOUND => return Ok(0),
            CUT => {
                actions::start(self.ram, self.actor)?;
                self.change(COMBAT, 64, 0)?;
                self.phase(2)?;
                return Ok(0);
            }
            _ => {}
        }
        match self.read::<i16>(PHASE)? {
            0 => {
                self.bind_victim(true)?;
                return Ok(VOICE);
            }
            1 => {
                let attacker = self.read::<u32>(TARGET)?;
                if self.ram.read::<u32>(attacker + ACTION)? != 57
                    || self.ram.read::<u32>(attacker + ANIMATION)? == 98
                {
                    self.cast_wrath(fx, 40)?;
                    self.shared(100, 0)?;
                    return Ok(DAMAGE);
                }
            }
            2 if resume == 0 => return self.events(self.scene.scripts[36]),
            2 if landed(self.ram, self.actor, &self.scene)? => self.wrath_recovery(true)?,
            3 => return self.knockdown(crate::arena::is_player(self.read::<u8>(915)?), resume),
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn wrath_victim(
        &mut self,
        ayame: bool,
        resume: u32,
        fx: &mut Effects<'_>,
    ) -> Result<u32> {
        if ayame {
            return self.ayame_victim(resume, fx);
        }
        match self.read::<i16>(PHASE)? {
            0 => self.bind_victim(false)?,
            1 if resume == 0 => return self.events(self.scene.scripts[67]),
            1 if self.has(FLAGS, ENDED)? => {
                self.change(MOTION, 1, 0)?;
                self.shared(100, 0)?;
                self.write(TIMER, self.wrath_second() * 2)?;
                self.phase(2)?;
            }
            2 if self.wrath_timer_expired()? => {
                self.change(MOTION, 0, 1)?;
                self.shared(101, 0)?;
                self.phase(3)?;
            }
            phase @ (3 | 4) => {
                if phase == 3 && self.read::<i32>(FRAME)? >= 165 {
                    self.cast_wrath(fx, 40)?;
                    self.phase(4)?;
                }
                return self.events(self.scene.scripts[68]);
            }
            5 => self.wrath_recovery(false)?,
            6 => return self.knockdown(crate::arena::is_player(self.read::<u8>(915)?), resume),
            _ => {}
        }
        Ok(0)
    }
}
