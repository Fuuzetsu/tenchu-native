//! Enemy throws hit on a specific animation frame. Tesshu instead waits
//! for his partner's animation to end before chaining into the reaction.
use super::*;
use crate::{
    actors::{damage, grab, stealth},
    host::Host,
};
use std::f32::consts::PI;

const PARTNER: u32 = 1760;
const SUBJECT: u32 = 1160;
const TARGET: u32 = 1164;
const COMBAT: u32 = 1228;
const POSITION: u32 = MODEL + 112;
pub(super) const SHAKE_STAGE: u32 = 84;
pub(super) const SLAM: u32 = 85;

pub(super) fn prepare<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    world: u32,
    source: u32,
    points: f32,
) -> Result<()> {
    ram.write(source + 148, &[0; 4])?;
    ram.write(source + 76, bytes_of(&points))?;
    let amount = damage::request(host, ram, op::ProtectedDamage, [actor, source, 0, 0])?;
    ram.write(
        world + std::mem::offset_of!(Scene, args) as u32,
        bytes_of(&amount),
    )
}

pub(super) fn hurt<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    [amount, scene, queue]: [u32; 3],
    boss: bool,
) -> Result<bool> {
    let source = ram.read::<u32>(actor + if boss { TARGET } else { PARTNER })?;
    if damage::request(host, ram, op::DamageActor, [actor, source, amount, scene])? != 0 {
        flags(ram, actor + FLAGS, 0, 0x400000)?;
        actions::set(ram, actor, 23)?;
        return Ok(true);
    }
    if boss {
        let partner = ram.read::<u32>(actor + PARTNER)?;
        let hud: crate::actors::health::Queue = ram.read(queue)?;
        hud.grapple(ram, actor, partner, actor)?;
    } else {
        crate::actors::health::show_nonplayer(ram, actor, source, queue)?;
        ram.write(actor + PHASE, bytes_of(&5i16))?;
    }
    Ok(false)
}

pub(super) fn finish<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    [_, scene, _]: [u32; 3],
    world: u32,
) -> Result<bool> {
    if ram.read::<u32>(actor + FLAGS)? & ENDED == 0 {
        return Ok(false);
    }
    let source = ram.read::<u32>(actor + PARTNER)?;
    let (amount, hit) = if ram.read::<i16>(actor + 1370)? > 0 {
        (25f32 * 1.25, 0xe20003u32)
    } else {
        (25., 0xa20003)
    };
    damage::request(
        host,
        ram,
        op::DamageActor,
        [actor, source, amount.to_bits(), scene],
    )?;
    flags(ram, actor + COMBAT, 64, 0)?;
    if ram.read::<u32>(actor + FLAGS)? & 16 != 0 {
        actions::release(ram, actor, true)?;
    }
    target::rotate(ram, actor, PI)?;
    ram.write(
        world + std::mem::offset_of!(Scene, args) as u32,
        bytes_of(&hit),
    )?;
    Ok(true)
}

impl Player<'_, '_> {
    pub(super) fn slam_grab(&mut self, resume: u32, tesshu: bool) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, tesshu) {
            (0, _) => {
                actions::behavior(self.ram, self.actor, 6)?;
                if tesshu {
                    self.change(COMBAT, 0, 0x30000)?;
                    self.write(STATE, 0x4000000u32)?;
                    if self.has(FLAGS, 16)? {
                        actions::release(self.ram, self.actor, true)?;
                    }
                    strikes::end(self.ram, self.actor)?;
                    self.change(COMBAT, 0, 64)?;
                } else {
                    self.write(CAMERA, 0i32)?;
                }
                self.change(FLAGS, 0, 32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, if tesshu { 0 } else { 6 })?;
                self.phase(1)?;
            }
            (1, true) => {
                self.write(CAMERA, [49i32, 7])?;
                self.phase(2)?;
            }
            (1, false) | (2, true) => {
                if tesshu && resume == 0 {
                    return self.events(self.scene.scripts[60]);
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(COMBAT, 0x30040, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(59)?;
                } else if tesshu {
                    let partner = self.read(SUBJECT)?;
                    if grab::released(self.ram, op::GrabTargetReleased, self.actor, partner)? != 0 {
                        self.phase(2)?;
                    }
                }
            }
            (3, true) => {
                self.change(COMBAT, 0x30040, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.rest(6)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn start_slam(&mut self, tesshu: bool) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(CAMERA, 0i32)?;
        self.write(STATE, 0x4000200u32)?;
        if tesshu {
            strikes::end(self.ram, self.actor)?;
        }
        self.change(FLAGS, 0, 0x21a0)?;
        self.change(COMBAT, 0, 64)?;
        self.change(MOTION, 0, 1)?;
        if !tesshu {
            actions::start(self.ram, self.actor)?;
        }
        self.phase(1)
    }

    fn pair_slam(&mut self, holder: u32, tesshu: bool) -> Result<()> {
        stealth::link(self.ram, holder, self.actor)?;
        let heading = self.ram.read::<f32>(holder + 52)?;
        if tesshu {
            self.write(HEADING, heading)?;
        }
        self.write(POSITION, self.ram.read::<[f32; 4]>(holder + POSITION)?)?;
        if !tesshu {
            self.write(HEADING, wrap(heading + 0.))?;
            self.write(1188, wrap(heading + PI))?;
            self.change(MOTION, 0, 0x100)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.shared(190, if tesshu { 0 } else { 6 })?;
        self.phase(2)
    }

    pub(super) fn tesshu_held(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => self.start_slam(true)?,
            1 => self.pair_slam(holder, true)?,
            2 | 3 => {
                if resume == 0 {
                    if phase == 2 && self.ram.read::<i16>(holder + PHASE)? != phase {
                        self.phase(3)?;
                    }
                    return self.events(self.scene.scripts[61]);
                }
                if resume == SHAKE_STAGE {
                    self.change(STATE, 0, 0x200)?;
                    let [hit, _, queue] = self.scene.args;
                    hit::credit::apply(self.ram, self.actor, holder, hit, self.ram.read(queue)?)?;
                    return Ok(82);
                }
                if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0 {
                    self.phase(13)?;
                }
            }
            13 => self.break_hold(holder, true)?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn enemy_held(&mut self, resume: u32, bs21: bool) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => self.start_slam(false)?,
            1 => self.pair_slam(self.read(TARGET)?, false)?,
            2..=5 if !bs21 || phase < 5 => {
                let frame = self.read::<i32>(MODEL + 96)?;
                if resume == standing::SOUND {
                    phase += 1;
                    self.phase(phase)?;
                }
                if phase == 2 && frame >= if bs21 { 13 } else { 18 } {
                    return self.call_out(standing::SOUND, if bs21 { 33 } else { 67 });
                }
                if phase == 3 && frame >= if bs21 { 100 } else { 38 } {
                    stealth::unpair(self.ram, self.read(PARTNER)?)?;
                    if bs21 {
                        self.phase(4)?;
                    } else {
                        return self.call_out(standing::SOUND, 32);
                    }
                }
                if !bs21 && phase == 4 && frame >= 42 {
                    return Ok(SLAM);
                }
                if actions::step(
                    self.ram,
                    self.actor,
                    op::ActorDrop,
                    0.77,
                    0.2,
                    self.scene.pal != 0,
                )? != 0
                {
                    actions::finish(self.ram, self.actor)?;
                    self.turn(PI)?;
                    actions::release(self.ram, self.actor, true)?;
                    self.change(FLAGS, 0x100, 0)?;
                    self.change(MOTION, 1, 0x100)?;
                    self.finish(59)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
