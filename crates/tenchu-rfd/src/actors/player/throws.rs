//! Ayame and BS22 share the held actor's drop sequence, with different
//! contact frames, damage, clips and camera settings.
use super::*;
use crate::{
    actors::{damage, grab, health, stealth},
    host::Host,
};
use std::f32::consts::PI;

pub(super) const SHAKE: u32 = 52;
const PARTNER: u32 = 1760;
const COMBAT: u32 = 1228;
const FRAME: u32 = MODEL + 96;
const POSITION: u32 = MODEL + 112;
const STAGE: u32 = 600;
const AIRBORNE: u32 = 0x400000;

pub(super) fn show_health(ram: &mut Memory<'_>, actor: u32, holder: u32, queue: u32) -> Result<()> {
    if ram.read::<u8>(actor + 915)? > 1 {
        let health: health::Queue = ram.read(queue)?;
        let effect = ram.read::<u8>(actor + 1366)? & 3 != 0;
        health.display(ram, actor, holder, true, u32::from(effect))?;
    }
    Ok(())
}

pub(super) fn impact<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    boss: bool,
    [_, scene, queue]: [u32; 3],
) -> Result<bool> {
    if ram.read::<i16>(actor + PHASE)? != 1
        || ram.read::<i32>(actor + FRAME)? < if boss { 72 } else { 54 }
    {
        return Ok(false);
    }
    let holder = ram.read::<u32>(actor + PARTNER)?;
    let amount: f32 = if boss { 15. } else { 10. };
    damage::request(
        host,
        ram,
        op::DamageActor,
        [actor, holder, amount.to_bits(), scene],
    )?;
    show_health(ram, actor, holder, queue)?;
    ram.write(actor + PHASE, bytes_of(&2i16))?;
    Ok(true)
}

impl Player<'_, '_> {
    fn finish_throw(&mut self, boss: bool) -> Result<()> {
        self.change(COMBAT, 64, 0)?;
        if boss {
            self.write(CAMERA, [0i32, 0])?;
            self.change(MOTION, 1, 0)?;
            self.turn(1.8730525)?;
        } else {
            self.change(FLAGS, AIRBORNE, 0)?;
            self.turn(PI)?;
        }
        actions::release(self.ram, self.actor, true)?;
        self.rest(0)
    }

    pub(super) fn throw_partner(&mut self, resume: u32, boss: bool) -> Result<u32> {
        let partner = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4000200u32)?;
                strikes::end(self.ram, self.actor)?;
                self.change(FLAGS, 0, 0xa0)?;
                self.stop_motion()?;
                if !boss {
                    self.write(906, 0i16)?;
                }
                self.phase(1)?;
            }
            1 => {
                self.write(POSITION, self.ram.read::<[f32; 4]>(partner + POSITION)?)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, 0)?;
                stealth::link(self.ram, self.actor, partner)?;
                self.change(MOTION, 0, 1)?;
                self.write(CAMERA, if boss { [0i32, 0] } else { [49, 7] })?;
                self.phase(2)?;
            }
            2..=4 => {
                if phase == 2 && resume == 0 {
                    if self.read::<i32>(FRAME)? >= if boss { 72 } else { 56 } {
                        if !boss {
                            self.change(FLAGS, 0, AIRBORNE)?;
                        }
                        stealth::unpair(self.ram, self.actor)?;
                        self.phase(3)?;
                    } else if grab::released(self.ram, op::GrabTargetReleased, self.actor, partner)?
                        != 0
                    {
                        if boss {
                            self.phase(4)?;
                        } else {
                            self.action(28)?;
                        }
                        return Ok(0);
                    }
                }
                if phase != 4 {
                    if boss && resume == 0 {
                        return self.events(self.scene.scripts[59]);
                    }
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    if !boss {
                        actions::start(self.ram, self.actor)?;
                    }
                    self.phase(4)?;
                }
                if boss {
                    self.finish_throw(true)?;
                } else {
                    if (self.read::<f32>(STAGE + 4)? - self.ram.read::<f32>(partner + STAGE + 4)?)
                        .abs()
                        > 220.
                    {
                        self.write(CAMERA, 0i32)?;
                    }
                    if actions::step(
                        self.ram,
                        self.actor,
                        op::ActorDrop,
                        7.,
                        0.7,
                        self.scene.pal != 0,
                    )? != 0
                    {
                        actions::finish(self.ram, self.actor)?;
                        self.change(MOTION, 1, 0)?;
                        actions::release(self.ram, self.actor, true)?;
                        self.write(POSITION, self.read::<f32>(STAGE)?)?;
                        self.write(POSITION + 8, self.read::<f32>(STAGE + 8)?)?;
                        actions::anchor(self.ram, self.actor, self.scene.projection)?;
                        self.play(190, 0)?;
                        self.phase(5)?;
                    }
                }
            }
            5 if !boss && self.has(FLAGS, ENDED)? => self.finish_throw(false)?,
            _ => {}
        }
        Ok(0)
    }
    fn thrown_start(&mut self, holder: u32, boss: bool) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(STATE, 0x4000000u32)?;
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        strikes::end(self.ram, self.actor)?;
        self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + 0.))?;
        self.change(FLAGS, 0, 0x4021a0)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.change(MOTION, 0, 0x100)?;
        self.shared(if boss { 190 } else { 191 }, 0)?;
        self.change(COMBAT, 0, 64)?;
        self.change(MOTION, 0, 1)?;
        self.phase(1)?;
        self.write(872, self.read::<f32>(POSITION + 4)?)?;
        if boss {
            self.write(CAMERA, [49i32, 54])?;
        } else {
            self.write(CAMERA, 0i32)?;
        }
        actions::start(self.ram, self.actor)
    }

    fn thrown_landing(&mut self, boss: bool, player: bool) -> Result<()> {
        self.change(FLAGS, AIRBORNE, 0)?;
        self.change(COMBAT, 0, 8)?;
        let clip = if boss { 41 } else { 43 };
        if !boss {
            self.turn(-2.8015938)?;
        }
        self.play(clip, 0)?;
        self.change(FLAGS, 0x2000, 0)?;
        self.write(STATE, 0x801400u32)?;
        // The 50 Hz version converts this already scaled duration a second time.
        let pal = self.scene.pal != 0;
        let frames = if pal { 50 } else { 60 };
        hit::knockdown_time(
            self.ram,
            self.actor,
            if player { frames } else { frames * 2 },
            pal,
        )?;
        self.write(1820, [clip, clip + 1])?;
        self.write(1788, [i32::from(!boss), 0])?;
        self.write(FRAMES, 0i16)?;
        self.phase(3)
    }

    pub(super) fn break_hold(&mut self, holder: u32, horizontal: bool) -> Result<()> {
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, horizontal)?;
        }
        self.change(FLAGS, 0x2000100, 0)?;
        self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + PI))?;
        self.change(MOTION, 0, 0x100)?;
        self.rest(16)
    }

    pub(super) fn thrown(&mut self, resume: u32, boss: bool) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        let player = self.read::<u8>(915)? < 2;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => self.thrown_start(holder, boss)?,
            1 | 2 => {
                if phase == 1
                    && resume == 0
                    && grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0
                {
                    self.phase(13)?;
                    return Ok(0);
                }
                if resume == standing::SOUND {
                    self.thrown_landing(boss, player)?;
                } else if !boss && resume != PLAY {
                    return self.events(self.scene.scripts[58]);
                } else if actions::step(
                    self.ram,
                    self.actor,
                    op::ActorDrop,
                    0.77,
                    0.2,
                    self.scene.pal != 0,
                )? != 0
                {
                    actions::finish(self.ram, self.actor)?;
                    actions::release(self.ram, self.actor, true)?;
                    return self.call_out(standing::SOUND, 8);
                }
            }
            3 => return self.knockdown(player, resume),
            13 => self.break_hold(holder, false)?,
            _ => {}
        }
        Ok(0)
    }
}
