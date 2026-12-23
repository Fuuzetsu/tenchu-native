//! Feign Death pays the initial cost as a regular hit against the user.
//! The subsequent drain bypasses damage protection and stops at one.
use super::*;
use crate::{actors::damage, host::Host, model};

pub(in crate::actors::player) const SELF_HIT: u32 = 169;

pub(in crate::actors::player) fn self_hit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: u32,
    address: u32,
) -> Result<u32> {
    ram.write(actor + SOURCE, bytes_of(&actor))?;
    ram.write(actor + 148, &[0; 4])?;
    ram.write(actor + 76, bytes_of(&15f32))?;
    let amount = damage::request(host, ram, op::ProtectedDamage, [actor, actor, 0, 0])?;
    damage::request(host, ram, op::DamageActor, [actor, actor, amount, scene])?;
    let angle = ram.read::<f32>(actor + HEADING)?;
    let offset = [-angle.sin(), 0., -angle.cos(), 0.];
    ram.write(
        address + std::mem::offset_of!(Scene, point) as u32,
        bytes_of(&offset),
    )?;
    Ok(SELF_HIT)
}

fn drain(health: f32, pal: bool) -> f32 {
    let next = health - if pal { 0.04 } else { 0.033333335 };
    if next < 1. { 1. } else { next }
}

impl Player<'_, '_> {
    fn feign_bank(&self) -> Result<u16> {
        Ok(motion::clip(self.ram, self.actor, false, self.read(ANIMATION)?)?[1])
    }
    fn feign_fall(&mut self) -> Result<()> {
        if actions::step(
            self.ram,
            self.actor,
            op::ActorDrop,
            2.,
            0.7,
            self.scene.pal != 0,
        )? == 0
        {
            return Ok(());
        }
        actions::finish(self.ram, self.actor)?;
        self.write(CAMERA, 0u32)?;
        let bank = self.feign_bank()?;
        let angle = if bank == 9 { 2.7052605 } else { -2.268928 };
        self.turn(angle)?;
        self.write(EVENTS, self.scene.scripts[if bank == 6 { 73 } else { 72 }])?;
        actions::release(self.ram, self.actor, true)?;
        let joint = model::joint(self.ram, self.actor + MODEL, 1)?;
        self.write(POSITION, joint.x)?;
        self.write(POSITION + 8, joint.z)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(41, 0)?;
        self.phase(4)
    }
    fn feign_prone(&mut self) -> Result<()> {
        if self.has(RECENT, B)? || self.read::<f32>(72)? < 1. {
            self.write(DELAY, 0i16)?;
            self.write(DOWN, [41u32, 42])?;
            self.write(KNOCKED_DOWN, 0u32)?;
            self.write(DRIFT, 0f32)?;
            self.change(STATE, 0x80000000, 0)?;
            self.phase(6)?;
        } else if self.has(RECENT, X)? {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(165, 0)?;
            self.change(MOTION, 1, 0)?;
            actions::start(self.ram, self.actor)?;
            self.phase(5)?;
        }
        let previous = self.read::<f32>(72)?;
        if previous > 1. {
            let health = drain(previous, self.scene.pal != 0);
            self.write(84, previous)?;
            self.write(72, health)?;
            let at = 4 * u32::from(self.read::<u8>(915)?);
            self.ram
                .write(self.scene.args[1] + at, bytes_of(&previous))?;
            self.ram.write(self.scene.args[2] + at, bytes_of(&health))?;
        }
        Ok(())
    }
    fn feign_strike(&mut self) -> Result<()> {
        match actions::step(
            self.ram,
            self.actor,
            op::JumpDrop,
            10.,
            0.2,
            self.scene.pal != 0,
        )? {
            1 => {
                actions::finish(self.ram, self.actor)?;
                self.change(STATE, 0x80000000, 0)?;
                self.turn(if self.feign_bank()? == 9 {
                    -2.7052605
                } else {
                    2.2299898
                })?;
                actions::release(self.ram, self.actor, true)?;
                self.rest(0)?;
            }
            2 => self.action(28)?,
            _ => {}
        }
        Ok(())
    }
    pub(in crate::actors::player) fn feign_death(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0u32)?;
                self.write(CAMERA, [49i32, 8])?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(164, 0)?;
                self.change(MOTION, 0, 1)?;
                self.phase(1)?;
                let track = if self.feign_bank()? == 6 { 71 } else { 70 };
                self.write(EVENTS, self.scene.scripts[track])?;
                actions::start(self.ram, self.actor)?;
            }
            1..=3 if resume == PLAY => self.feign_fall()?,
            phase @ 1..=3 => {
                if resume == SELF_HIT {
                    self.phase(2)?;
                }
                if phase < 3 && self.read::<i32>(MODEL + 96)? >= 151 {
                    self.write(STATE, 0x80000000u32)?;
                    self.phase(3)?;
                }
                return self.events(self.read(EVENTS)?);
            }
            4 => self.feign_prone()?,
            5 if resume == 0 => return self.events(self.read(EVENTS)?),
            5 => self.feign_strike()?,
            6 => return self.knockdown(crate::arena::is_player(self.read::<u8>(915)?), resume),
            _ => {}
        }
        Ok(0)
    }
}

#[test]
fn the_drain_stops_at_one_even_on_a_partial_final_tick() {
    assert_eq!(drain(1.01, false), 1.);
    assert_eq!(drain(1.01, true), 1.);
    assert!(drain(10., true) < drain(10., false));
}
