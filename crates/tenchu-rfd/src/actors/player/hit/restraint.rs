//! Traps and Tesshu's cord keep both actors on their usual update path.
//! An interrupted cord plays the current victim cues before starting the fall.
use super::*;
use crate::{effects::cord, pool::Pool, tasks::Tasks};

const CRY: u32 = 91;
pub(in crate::actors::player) fn cord_hit<S>(
    host: &mut crate::host::Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    [_, scene, queue]: [u32; 3],
) -> Result<()> {
    if ram.read::<i16>(actor + PHASE)? != 1 || ram.read::<i32>(actor + MODEL + 96)? < 280 {
        return Ok(());
    }
    let source = ram.read::<u32>(actor + SOURCE)?;
    let attacker = ram.read::<u32>(actor + 1168)?;
    crate::actors::damage::request(
        host,
        ram,
        op::DamageActor,
        [actor, source, 20f32.to_bits(), scene],
    )?;
    let display: crate::actors::health::Queue = ram.read(queue)?;
    let status = u32::from(ram.read::<u8>(actor + 1366)? & 3 != 0);
    display.display(ram, actor, attacker, true, status)?;
    flags(ram, actor + FLAGS, 0, 0x40000)?;
    ram.write(actor + PHASE, bytes_of(&2i16))
}

fn escape_step(player: bool, pressed: u32) -> i16 {
    if !player {
        2
    } else if pressed != 0 {
        5
    } else {
        1
    }
}

impl Player<'_, '_> {
    pub(in crate::actors::player) fn trapped(&mut self, resume: u32) -> Result<u32> {
        let pal = self.scene.pal != 0;
        match self.read::<i16>(PHASE)? {
            0 => {
                if resume == 0 {
                    actions::behavior(self.ram, self.actor, 6)?;
                    self.write(CAMERA, 0i32)?;
                    self.write(STATE, 0x1000u32)?;
                    if self.has(FLAGS, ANCHORED)? {
                        actions::release(self.ram, self.actor, true)?;
                    }
                    strikes::end(self.ram, self.actor)?;
                    if self.has(COMBAT, 0x8000)? && self.read::<u16>(MODEL + 216)? != 15 {
                        strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                    }
                    return self.react(1, 54, 8, 24, 4);
                }
                self.change(FLAGS, IN_EVENT, 32)?;
                self.change(MOTION, 1, 0)?;
                self.write(REACTION_DELAY, 0i16)?;
                self.write(LANDING_PHASE, 0i32)?;
                self.write(DELAY, if pal { 300i16 } else { 360 })?;
                self.phase(1)?;
            }
            1 => {
                if resume != CRY {
                    let step = escape_step(target::player(self.ram, self.actor)?, self.read(832)?);
                    self.write(DELAY, self.read::<i16>(DELAY)?.wrapping_sub(step))?;
                    let elapsed = self.read::<i32>(LANDING_PHASE)?.wrapping_add(1);
                    self.write(LANDING_PHASE, elapsed)?;
                    if elapsed % if pal { 85 } else { 100 } == 0 {
                        return Ok(CRY);
                    }
                }
                if self.read::<i16>(DELAY)? <= 0 {
                    self.rest(4)?;
                    self.channel(1, 2, 1)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn mind_control(&mut self, resume: u32) -> Result<u32> {
        if resume == 0 && self.read::<i16>(PHASE)? == 0 {
            self.write(CAMERA, 0i32)?;
            self.write(sequence::CLIP, 129i32)?;
            self.write(sequence::START_BLEND, 0i32)?;
            self.write(LANDING, 53u8)?;
            self.write(
                EVENTS,
                self.scene.scripts[74 + usize::from(self.scene.args[0] != 0)],
            )?;
            self.write(FRAMES, 0i16)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
        }
        self.attack_combo(op::AttackCombo, resume)
    }

    fn take_cord(&mut self, tasks: &mut Tasks, pool: &mut Pool, victim: bool) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.change(COMBAT, 0, 0x30000)?;
        if victim {
            self.write(STATE, 0x4000200u32)?;
            self.write(CAMERA, 0i32)?;
            if self.has(COMBAT, 0x8000)? {
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            }
            strikes::end(self.ram, self.actor)?;
            if self.has(FLAGS, ANCHORED)? {
                actions::release(self.ram, self.actor, false)?;
            }
            self.change(FLAGS, 0, 0x20020a0)?;
            self.shared(198, 0)?;
            self.change(COMBAT, 0, 0x40)?;
            self.change(MOTION, 0, 1)?;
            self.write(872, self.read::<f32>(POSITION + 4)?)?;
        } else {
            self.write(STATE, 0x4000000u32)?;
            self.write(CAMERA, [49i32, 13])?;
            if self.has(FLAGS, ANCHORED)? {
                actions::release(self.ram, self.actor, false)?;
            }
            strikes::end(self.ram, self.actor)?;
            self.change(COMBAT, 0, 0x40)?;
            self.change(FLAGS, 0x100, 0x20)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(197, 0)?;
        }
        cord::start(
            self.ram,
            tasks,
            pool,
            self.actor,
            self.scene.args[0],
            victim,
        )?;
        self.phase(1)
    }

    pub(in crate::actors::player) fn cord_attack(
        &mut self,
        tasks: &mut Tasks,
        pool: &mut Pool,
        resume: u32,
    ) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => self.take_cord(tasks, pool, false)?,
            1 | 2 => {
                if resume != PLAY {
                    if self.read::<i16>(PHASE)? == 1 && self.read::<i32>(MODEL + 96)? >= 278 {
                        cord::release(self.ram, self.actor)?;
                        self.phase(2)?;
                    }
                    return self.events(self.scene.scripts[76]);
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(COMBAT, 0x30040, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.rest(4)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    fn cord_landed(&mut self) -> Result<bool> {
        if actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            2.,
            0.2,
            self.scene.pal != 0,
        )? == 0
        {
            return Ok(false);
        }
        actions::finish(self.ram, self.actor)?;
        Ok(true)
    }

    fn cord_impact(&mut self) -> Result<()> {
        self.change(FLAGS, IN_EVENT | 0x90, 0)?;
        self.write(STATE, 0x801400u32)?;
        self.change(MOTION, 1, 0)?;
        self.write(FALL, [31i32, 43, 44])?;
        self.write(KNOCKED_DOWN, 1i32)?;
        self.write(DRIFT, 0f32)?;
        self.write(LANDING_PHASE, 0i32)?;
        actions::release(self.ram, self.actor, true)?;
        self.play(43, 0)?;
        let delay = if target::player(self.ram, self.actor)? {
            0i16
        } else if self.scene.pal != 0 {
            16
        } else {
            20
        };
        self.write(DELAY, delay)?;
        self.phase(5)
    }

    fn cord_pull(&mut self) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 1 && self.ram.read::<i32>(self.read::<u32>(1168)? + 808)? != 33 {
            cord::release(self.ram, self.actor)?;
            actions::release(self.ram, self.actor, false)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.shared(199, 0)?;
            actions::start(self.ram, self.actor)?;
            phase = 10;
            self.phase(phase)?;
        }
        if phase != 3 && self.read::<i32>(MODEL + 96)? >= 380 {
            cord::release(self.ram, self.actor)?;
            self.phase(phase + 1)?;
        }
        self.events(self.scene.scripts[77])
    }

    pub(in crate::actors::player) fn caught_by_cord(
        &mut self,
        tasks: &mut Tasks,
        pool: &mut Pool,
        resume: u32,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => self.take_cord(tasks, pool, true)?,
            1..=3 | 10
                if resume == PLAY
                    && (phase != 10 || self.scene.pending == self.scene.scripts[77]) =>
            {
                if self.has(FLAGS, ENDED)? {
                    actions::start(self.ram, self.actor)?;
                    self.phase(4)?;
                }
            }
            1..=3 => return self.cord_pull(),
            4 => {
                if self.cord_landed()? {
                    self.cord_impact()?;
                }
            }
            5 | 6 => {
                if phase == 5 {
                    if self.read::<f32>(72)? < 1. {
                        self.change(FLAGS, 0, 0x2400)?;
                        self.write(STATE, 0x80u32)?;
                        self.change(MOTION, 0, 1)?;
                        self.change(COMBAT, 0, 8)?;
                        self.write(1224, 16u16)?;
                        self.action(24)?;
                        self.write(1160, [self.actor; 2])?;
                        return Ok(0);
                    }
                    self.write(PHASE, [6i16, 0])?;
                }
                return self.knockdown(target::player(self.ram, self.actor)?, resume);
            }
            10 => {
                if resume != PLAY {
                    return self.events(self.scene.scripts[78]);
                }
                if self.cord_landed()? {
                    self.change(COMBAT, 0x30040, 0)?;
                    actions::release(self.ram, self.actor, true)?;
                    self.rest(8)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
