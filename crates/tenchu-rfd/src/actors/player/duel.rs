//! Versus throw and recovery for PL20.
use super::*;
use crate::{
    actors::{damage, grab, stealth},
    host::Host,
};
use std::f32::consts::PI;

const PARTNER: u32 = 1760;
const COMBAT: u32 = 1228;
pub(super) const LANDING: u32 = 87;
const REATTACH: u32 = 88;

pub(super) fn impact<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    [_, scene, queue]: [u32; 3],
) -> Result<()> {
    target::rotate(ram, actor, PI)?;
    flags(ram, actor + MOTION, 1, 0)?;
    flags(ram, actor + FLAGS, 0x2060000, 0)?;
    flags(ram, actor + COMBAT, 64, 0)?;
    let holder = ram.read::<u32>(actor + PARTNER)?;
    damage::request(
        host,
        ram,
        op::DamageActor,
        [actor, holder, 10f32.to_bits(), scene],
    )?;
    crate::actors::health::show_nonplayer(ram, actor, ram.read(actor + 1168)?, queue)
}

impl Player<'_, '_> {
    pub(super) fn duel_grab(&mut self) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4000000u32)?;
                self.change(COMBAT, 0, 0x30040)?;
                self.change(FLAGS, 0, 32)?;
                strikes::end(self.ram, self.actor)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(189, 4)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 | 2 => {
                let target = self.read(PARTNER)?;
                if grab::released(self.ram, op::GrabTargetReleased, self.actor, target)? != 0 {
                    self.phase(100)?;
                }
                if phase == 1 {
                    if self.has(FLAGS, ENDED)? {
                        self.play(190, 0)?;
                        actions::release(self.ram, self.actor, false)?;
                        self.phase(self.read::<i16>(PHASE)?.wrapping_add(1))?;
                    }
                    return Ok(0);
                }
                self.play(191, 0)?;
                stealth::unpair(self.ram, self.actor)?;
                self.phase(self.read::<i16>(PHASE)?.wrapping_add(1))?;
            }
            3 | 100 => {}
            _ => return Ok(0),
        }
        if phase == 100 || self.has(FLAGS, ENDED)? {
            self.phase(100)?;
            actions::release(self.ram, self.actor, false)?;
            self.change(COMBAT, 0x30040, 0)?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(59)?;
        }
        Ok(0)
    }

    pub(super) fn duel_held(&mut self, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        let [flight, _, queue] = self.scene.args;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4000000u32)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                self.change(MOTION, 0, 0x101)?;
                stealth::link(self.ram, holder, self.actor)?;
                self.match_carrier(holder)?;
                let heading = self.ram.read::<f32>(holder + 52)?;
                self.write(HEADING, wrap(heading + 0.))?;
                self.write(1188, wrap(heading + PI))?;
                strikes::end(self.ram, self.actor)?;
                self.shared(192, 4)?;
                self.phase(1)?;
            }
            1 => {
                self.match_carrier(holder)?;
                if phase != self.ram.read::<i16>(holder + PHASE)? {
                    self.change(STATE, 0, 0x200)?;
                    self.change(FLAGS, 0x400000, 0)?;
                    self.change(MOTION, 1, 0)?;
                    self.shared(193, 0)?;
                    self.match_carrier(holder)?;
                    self.turn(PI)?;
                    self.phase(2)?;
                } else if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0
                {
                    self.phase(13)?;
                }
            }
            2 => {
                self.match_carrier(holder)?;
                if self.ram.read::<i16>(holder + PHASE)? == 3 {
                    self.change(MOTION, 0, 1)?;
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.shared(194, 0)?;
                    self.phase(3)?;
                }
            }
            3 => {
                self.write(STATE, 0x1200u32)?;
                self.change(FLAGS, 0x2900, 0x40000)?;
                self.change(MOTION, 0, 1)?;
                self.phase(4)?;
            }
            4..=7 => {
                if phase <= 5 {
                    if resume == 0 {
                        if phase == 4 && self.has(FLAGS, ENDED)? {
                            self.begin_flight(flight, 5)?;
                        }
                        return Ok(if self.has(FLAGS, 0x20000)? {
                            LANDING
                        } else {
                            0
                        });
                    }
                    self.align_landing_pose(195, false)?;
                    self.phase(6)?;
                }
                if phase != 7 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.write(STATE, 0x801000u32)?;
                    self.write(1820, [41i32, 42])?;
                    self.write(1788, [1i32, 0, 0])?;
                    self.write(1212, 0i16)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.play(41, 0)?;
                    self.write(FRAMES, 0i16)?;
                    self.phase(7)?;
                }
                let player = self.kind::<u8>(0)? < 3;
                return self.knockdown(player, if phase == 7 { resume } else { 0 });
            }
            13 => {
                if resume == 0 {
                    return Ok(REATTACH);
                }
                self.write(CAMERA, 10i32)?;
                self.change(FLAGS, 0x2000100, 0)?;
                self.write(STATE, 0x1200u32)?;
                self.change(COMBAT, 64, 0)?;
                self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + PI))?;
                hit::credit::apply(
                    self.ram,
                    self.actor,
                    holder,
                    0x8f0002,
                    self.ram.read(queue)?,
                )?;
                return Ok(82);
            }
            _ => {}
        }
        Ok(0)
    }
}
