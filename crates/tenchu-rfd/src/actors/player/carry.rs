//! Rikimaru locks the initial turn toward a stored heading. Once aligned
//! he follows live stick input and can walk with the captive.
use super::*;
use crate::{
    actors::{Actors, damage, grab, stealth},
    host::Host,
    math,
};
use std::f32::consts::PI;

const PARTNER: u32 = 1760;
const TIMER: u32 = 1212;
const COMBAT: u32 = 1228;
const POSITION: u32 = MODEL + 112;
const STAGE: u32 = 600;
const GOAL: u32 = 1792;
const FIVE_DEGREES: f32 = 0.08726647;
pub(super) const IMPACT: u32 = 86;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Contact {
    flight: u32,
    final_phase: i32,
    codes: u32,
    gauge: [u16; 2],
}

pub(crate) fn flight(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let speed = ram.read::<f32>(actor + 888)? + 0.2;
    ram.write(actor + 888, bytes_of(&speed))?;
    let y = ram.read::<f32>(actor + POSITION + 4)? + speed;
    ram.write(actor + POSITION + 4, bytes_of(&y))?;
    let forward = ram.read::<f32>(actor + 884)?;
    strikes::movement(ram, actor, ram.read(actor + HEADING)?, forward)?;
    let next = forward - 0.05;
    ram.write(actor + 884, bytes_of(&if next < 0. { 0. } else { next }))
}

fn align(
    ram: &mut Memory<'_>,
    actor: u32,
    animation: u32,
    resources: u32,
    projection: u32,
) -> Result<()> {
    let mut origin = motion::shared_origin(ram, actor, animation, resources)?;
    let rotation = math::multiply(math::IDENTITY, math::rotation_y(ram.read(actor + HEADING)?));
    ram.write(projection, bytes_of(&rotation))?;
    origin[3] = 1.;
    let delta = math::transform(&rotation, origin);
    for i in [0, 2] {
        let offset = 4 * i as u32;
        let old = ram.read::<f32>(actor + POSITION + offset)?;
        let target = ram.read::<f32>(actor + STAGE + offset)?;
        let next = target - (delta[i] + old) + old;
        ram.write(actor + POSITION + offset, bytes_of(&next))?;
    }
    Ok(())
}

pub(super) fn impact<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    [_, scene, queue]: [u32; 3],
) -> Result<()> {
    strikes::end(ram, actor)?;
    ram.write(actor + 137, &[0])?;
    let source = ram.read::<u32>(actor + PARTNER)?;
    damage::request(
        host,
        ram,
        op::DamageActor,
        [actor, source, 10f32.to_bits(), scene],
    )?;
    crate::actors::health::show_nonplayer(ram, actor, source, queue)
}

impl Player<'_, '_> {
    fn carry_turn(&mut self, walking: bool) -> Result<()> {
        if walking && self.read::<i16>(STICK_SPEED)? == 0 {
            self.play(191, 0)?;
            return self.phase(2);
        }
        let heading = self.read::<f32>(if walking { STICK } else { GOAL })?;
        let angle = wrap(heading - self.read::<f32>(HEADING)?);
        if !walking && angle.abs() < FIVE_DEGREES {
            self.phase(4)?;
        }
        self.turn(angle.clamp(-FIVE_DEGREES, FIVE_DEGREES))?;
        if walking {
            strikes::movement(self.ram, self.actor, self.read(HEADING)?, 1.4)?;
        }
        Ok(())
    }

    pub(super) fn carry(&mut self, resume: u32) -> Result<u32> {
        let target = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                self.lift(189)?;
                self.write(906, 0i16)?;
                let limit = if self.scene.pal != 0 { 100 } else { 120 };
                let timer = limit + self.rng.below(42) * 10;
                self.write(TIMER, timer as i16)?;
                return Ok(0);
            }
            1 if resume == 0 => return self.events(self.scene.scripts[62]),
            1..=4
                if (phase < 3 || resume == 0)
                    && grab::released(self.ram, op::GrabTargetReleased, self.actor, target)?
                        != 0 =>
            {
                // The timer and button tests still run on this path.
                self.phase(7)?;
            }
            1 => {
                if self.has(FLAGS, ENDED)? {
                    self.play(191, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.phase(2)?;
                }
                return Ok(0);
            }
            2 if self.read::<i16>(STICK_SPEED)? != 0 => {
                self.play(198, 0)?;
                self.write(GOAL, self.read::<f32>(STICK)?)?;
                self.phase(3)?;
                return self.events(self.scene.scripts[63]);
            }
            3 | 4 if resume == 0 => return self.events(self.scene.scripts[63]),
            3 | 4 => self.carry_turn(phase == 4)?,
            5..=7 => return self.release_lift(phase, resume),
            _ => {}
        }
        let timer = self.read::<i16>(TIMER)?.wrapping_sub(1);
        self.write(TIMER, timer)?;
        if timer < 0 {
            actions::release(self.ram, self.actor, false)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(183, 0)?;
            stealth::unpair(self.ram, self.actor)?;
            self.phase(6)?;
        } else if !self.has(HELD, B)? {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(190, 0)?;
            self.write(CAMERA, [49i32, 7])?;
            self.write(1160, [target, self.actor])?;
            self.phase(5)?;
        }
        Ok(0)
    }

    fn carry_pose(&mut self, holder: u32) -> Result<()> {
        let phase = self.ram.read::<i16>(holder + PHASE)?;
        self.phase(phase)?;
        let clip = match phase {
            2 => 195,
            4 => {
                self.change(MOTION, 1, 0)?;
                199
            }
            5 => {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.change(MOTION, 0, 1)?;
                self.change(FLAGS, 0x800, 0)?;
                self.write(CAMERA, [49i32, 7])?;
                194
            }
            6 => {
                grab::release_pose(self.ram, self.actor)?;
                return self.phase(12);
            }
            _ => return Ok(()),
        };
        if self.read::<u32>(ANIMATION)? != clip {
            self.shared(clip, 0)?;
        }
        Ok(())
    }

    fn throw_contact(&mut self, actors: &mut Actors, contact: Contact) -> Result<()> {
        self.write(136, 2u8)?;
        actors.begin(
            self.ram,
            self.actor,
            strikes::Strike {
                hit: strikes::Damage {
                    mask: 0x60000,
                    power: 5.,
                    flags: 0x860082,
                },
                impact: 5,
                final_phase: contact.final_phase as i16,
                codes: contact.codes,
                gauge: contact.gauge,
            },
        )?;
        self.write(STATE, 0x1200u32)?;
        self.change(MOTION, 0, 1)?;
        self.change(FLAGS, 0x2900, 0x40000)?;
        self.phase(6)
    }

    pub(super) fn align_landing_pose(&mut self, clip: u32, turn: bool) -> Result<()> {
        let [x, y, z] = self.read::<[f32; 3]>(680)?;
        self.write(STAGE, x)?;
        self.write(POSITION + 4, y)?;
        self.write(STAGE + 8, z)?;
        if turn {
            self.turn(PI)?;
        }
        self.shared(clip, 0)?;
        align(
            self.ram,
            self.actor,
            clip,
            self.scene.bank[0],
            self.scene.projection,
        )?;
        self.stop_motion()?;
        self.change(MOTION, 0, 1)?;
        self.write(STATE, 0x1000u32)?;
        Ok(())
    }

    pub(super) fn begin_flight(&mut self, flight: u32, next: i16) -> Result<()> {
        self.write(888, 7.7f32)?;
        self.write(884, 0f32)?;
        self.write(784, flight)?;
        self.change(FLAGS, 0x2000000, 0)?;
        self.change(COMBAT, 64, 0)?;
        self.phase(next)
    }

    fn land_throw(&mut self) -> Result<()> {
        self.change(MOTION, 1, 0)?;
        self.change(FLAGS, 0x2060000, 0)?;
        self.change(COMBAT, 64, 0)?;
        self.align_landing_pose(197, true)?;
        self.phase(8)?;
        actions::start(self.ram, self.actor)
    }

    fn settle_throw(&mut self, player: bool) -> Result<()> {
        actions::finish(self.ram, self.actor)?;
        self.write(STATE, 0x1400u32)?;
        self.change(MOTION, 1, 0)?;
        actions::release(self.ram, self.actor, true)?;
        self.change(COMBAT, 0, 8)?;
        self.play(41, 0)?;
        self.write(
            TIMER,
            if player {
                0i16
            } else if self.scene.pal != 0 {
                100
            } else {
                120
            },
        )?;
        self.write(1820, [41i32, 42])?;
        self.write(1788, [0i32; 2])?;
        self.write(FRAMES, 0i16)
    }

    pub(super) fn match_carrier(&mut self, holder: u32) -> Result<()> {
        self.write(POSITION, self.ram.read::<[f32; 4]>(holder + POSITION)?)
    }

    pub(super) fn carried(&mut self, resume: u32, actors: &mut Actors) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        let player = crate::arena::is_player(self.read::<u8>(915)?);
        let [context, _, queue] = self.scene.args;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(CAMERA, 0i32)?;
                self.write(STATE, 0x4000000u32)?;
                strikes::end(self.ram, self.actor)?;
                stealth::link(self.ram, holder, self.actor)?;
                self.change(FLAGS, 0, 0x24021a0)?;
                self.match_carrier(holder)?;
                self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + 0.))?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.change(MOTION, 0, 0x100)?;
                self.shared(193, 3)?;
                self.change(COMBAT, 0, 64)?;
                self.change(MOTION, 0, 1)?;
                self.phase(1)?;
            }
            1..=4 => {
                let heading = self.ram.read::<f32>(holder + 52)?;
                if phase != 1 {
                    self.write(HEADING, wrap(heading + PI))?;
                }
                if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0 {
                    self.phase(12)?;
                    return Ok(0);
                }
                self.match_carrier(holder)?;
                if phase == 1 {
                    self.write(HEADING, wrap(heading + 0.))?;
                    if self.ram.read::<i16>(holder + PHASE)? != phase {
                        self.write(136, 0u8)?;
                        self.write(HEADING, wrap(heading + PI))?;
                        self.change(STATE, 0, 0x200)?;
                        self.change(FLAGS, 0x400000, 0)?;
                        self.shared(195, 0)?;
                        self.match_carrier(holder)?;
                        self.change(MOTION, 1, 0)?;
                        self.phase(2)?;
                    }
                } else {
                    self.carry_pose(holder)?;
                }
            }
            5 => self.throw_contact(actors, self.ram.read(context)?)?,
            6 | 7 => {
                if resume == IMPACT {
                    self.land_throw()?;
                } else {
                    if phase == 6 && self.has(FLAGS, ENDED)? {
                        self.begin_flight(self.ram.read::<Contact>(context)?.flight, 7)?;
                    }
                    if self.has(FLAGS, 0x20000)? {
                        return Ok(IMPACT);
                    }
                }
            }
            8..=10 => {
                if phase == 8 && resume == 0 {
                    return self.events(self.scene.scripts[64]);
                }
                if phase != 8
                    || actions::step(
                        self.ram,
                        self.actor,
                        op::ActorDrop,
                        0.77,
                        0.2,
                        self.scene.pal != 0,
                    )? != 0
                {
                    if phase == 8 {
                        self.settle_throw(player)?;
                    }
                    if phase != 10 {
                        self.phase(10)?;
                    }
                    let next = self.knockdown(player, if phase == 10 { resume } else { 0 })?;
                    if next != 0 {
                        return Ok(next);
                    }
                }
            }
            12 => {
                self.write(CAMERA, 10i32)?;
                self.change(FLAGS, 0x2000900, 0)?;
                self.write(136, 2u8)?;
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
        if player {
            if self.has(FLAGS, 0x100)? {
                self.write(1188, wrap(self.ram.read::<f32>(holder + HEADING)? + PI))?;
            }
            if self.has(FLAGS, 0x2000000)? {
                self.write(872, self.ram.read::<f32>(holder + STAGE + 4)?)?;
            }
        }
        Ok(0)
    }
}
