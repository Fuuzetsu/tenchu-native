//! A held thrust adds a separate projectile at full charge. The bow
//! queues extra shots between releases and restores gear on action change.
use super::{projectile::bow, *};
use crate::{
    actors::Actors,
    bodies::shot,
    model,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use std::f32::consts::PI;

const FRAME: u32 = MODEL + 96;
const RENDER: u32 = MODEL + 212;
const SLIDE: u32 = 892;
const BODY: u32 = 952;
const COMBAT: u32 = 1228;
const INHIBIT: u32 = 0x10000;
const AI_TIME: u32 = 1280;
const TIME: u32 = WORK + 52;
const SHOTS: u32 = 1212;
const ARROW: u32 = WORK + 76;
const VOICE: u32 = 27;
const CHARGE: u32 = 132;
const RELEASE: u32 = 133;
const REGISTER: u32 = 134;
const EXPIRE: u32 = 135;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Context {
    final_phase: i32,
    codes: u32,
    gauge: [u16; 2],
}

impl Player<'_, '_> {
    fn bs10_start(&mut self, flags: u32) -> Result<()> {
        self.write(STATE, 0x100u32)?;
        self.change(FLAGS, 0, flags)?;
        self.change(COMBAT, 0, INHIBIT)
    }
    fn bs10_anchor(&mut self) -> Result<()> {
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)
    }
    fn thrust_charge(&mut self) -> Result<bool> {
        let held = if target::player(self.ram, self.actor)? {
            self.read::<u32>(HELD)? & (A | B) == A | B
        } else {
            target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
            self.has(HELD, X)?
        };
        let time = self.read::<i16>(TIME)?.wrapping_add(1);
        self.write(TIME, time)?;
        if time >= 120 {
            return Ok(false);
        }
        if held {
            return Ok(true);
        }
        let left = self.read::<i32>(AI_TIME)?;
        self.write(AI_TIME, left.wrapping_sub(1))?;
        Ok(left > 0)
    }

    fn thrust_hit(&mut self, actors: &mut Actors, full: bool) -> Result<u32> {
        let context: Context = self.ram.read(self.scene.args[1])?;
        let impact = if full { 30i16 } else { 20 };
        self.write(76, f32::from(impact))?;
        self.write(90, impact)?;
        actors.begin(
            self.ram,
            self.actor,
            strikes::Strike {
                hit: strikes::Damage {
                    mask: 0x10000,
                    power: f32::from(impact),
                    flags: if full { 144 } else { 80 },
                },
                impact,
                final_phase: context.final_phase as i16,
                codes: context.codes,
                gauge: context.gauge,
            },
        )?;
        self.play(124, 5)?;
        self.phase(3)?;
        self.motion_events(12)
    }

    fn thrust_step(&mut self, resume: u32, actors: &mut Actors) -> Result<u32> {
        let frame = self.read::<i32>(FRAME)?;
        if resume == PLAY && self.read::<i16>(TIME)? >= 120 {
            match frame {
                10 => {
                    shot::thrust(
                        self.ram,
                        self.actor + BODY,
                        self.actor,
                        actors.serial(),
                        self.scene.pal != 0,
                    )?;
                    return Ok(REGISTER);
                }
                11..=22 => shot::advance_thrust(self.ram, self.actor + BODY)?,
                23 => return Ok(EXPIRE),
                _ => {}
            }
        }
        if resume != bow::UNREGISTER {
            if frame > 6 {
                let speed = self.read::<f32>(SLIDE)?;
                self.slide_forward(speed)?;
                self.write(SLIDE, (speed - 0.9).max(0.))?;
            }
            if frame == 23 {
                strikes::end(self.ram, self.actor)?;
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            return self.call_out(bow::UNREGISTER, self.actor + BODY);
        }
        strikes::end(self.ram, self.actor)?;
        actions::release(self.ram, self.actor, false)?;
        self.finish(69)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        self.change(FLAGS, 32, 0)?;
        self.change(COMBAT, INHIBIT, 0)?;
        Ok(0)
    }

    pub(super) fn gatotu(&mut self, resume: u32, actors: &mut Actors) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                if resume == 0 {
                    self.bs10_start(0x2020)?;
                    self.write(TIME, 0i16)?;
                    let hold = !target::player(self.ram, self.actor)?
                        && self.scene.enemies != 2
                        && self.rng.below(100) > 65;
                    self.write(AI_TIME, if hold { 120i32 } else { 0 })?;
                    self.bs10_anchor()?;
                    self.play(122, 5)?;
                    self.write(SLIDE, 18f32)?;
                    return self.call_out(VOICE, 21);
                }
                self.phase(1)?;
            }
            1 | 2 => {
                if phase == 1 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    if resume == 0 {
                        return Ok(CHARGE);
                    }
                    self.change(FLAGS, 0x2000, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.play(123, 5)?;
                    self.phase(2)?;
                }
                if matches!(resume, 0 | CHARGE) {
                    if self.thrust_charge()? {
                        return Ok(0);
                    }
                    let voice = if self.read::<i16>(TIME)? < 120 {
                        22
                    } else {
                        23
                    };
                    return self.call_out(VOICE, voice);
                }
                let full = self.read::<i16>(TIME)? >= 120;
                if !full && resume == VOICE {
                    return Ok(RELEASE);
                }
                return self.thrust_hit(actors, full);
            }
            3 if resume == 0 => return self.motion_events(12),
            3 => return self.thrust_step(resume, actors),
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn bs10_slide(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => {
                self.bs10_start(32)?;
                self.bs10_anchor()?;
                self.play(128, 8)?;
                self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 28)?)?;
                self.write(LANDING, 53u8)?;
                self.channel(1, 4, 1)?;
                self.write(SLIDE, 7f32)?;
                self.phase(1)?;
            }
            1 if resume == 0 => {
                let speed = (self.read::<f32>(SLIDE)? - 0.1).max(0.);
                self.write(SLIDE, speed)?;
                if (30..=45).contains(&self.read::<i32>(FRAME)?) {
                    self.slide_forward(speed)?;
                }
                // The direct slide track differs from the slot saved in events.
                return self.events(self.scene.args[0]);
            }
            1 if self.has(FLAGS, ENDED)? => {
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.channel(0, 1, 1)?;
                self.channel(1, 2, 1)?;
                self.rest(8)?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                self.change(COMBAT, INHIBIT, 0)?;
            }
            _ => {}
        }
        Ok(0)
    }
    fn bs10_arrow(&mut self) -> Result<()> {
        let arrow = self.read::<u32>(ARROW)?;
        let joint = self.rng.below(30) as u32;
        let spread = self.rng.unit() * PI / 180. * 4. - 0.034906585;
        let aim = wrap(self.read::<f32>(HEADING)? + spread);
        let mut target = model::joint_point(self.ram, self.actor + MODEL, joint)?;
        target[0] -= aim.sin() * 500.;
        target[2] -= aim.cos() * 500.;
        self.ram.write(arrow + 620, bytes_of(&target))?;
        flags(self.ram, arrow + 588, 0, 2)?;
        self.change(RENDER, 0, 0x20000000)?;
        self.phase(4)
    }

    pub(super) fn bs10_bow(
        &mut self,
        resume: u32,
        tasks: &mut Tasks,
        pool: &mut Pool,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                if resume == 0 {
                    self.write(STATE, 0x100u32)?;
                    self.write(CAMERA, 6i32)?;
                    self.change(FLAGS, 0, 32)?;
                    let task = tasks.schedule(
                        self.ram,
                        pool,
                        Spec {
                            callback: self.scene.args[1],
                            alternate: 0,
                            group: 2,
                            priority: 0x238d,
                            size: 40,
                            label: *b"WepC",
                        },
                    )?;
                    self.ram
                        .write(task + 32, bytes_of(&[self.actor, self.read::<u32>(808)?]))?;
                    return Ok(bow::EQUIP);
                }
                self.play(132, 4)?;
                self.phase(1)?;
                self.write(SHOTS, 2i16)?;
                self.write(FRAMES, 1i16)?;
                return self.allocate_arrow(23, 7);
            }
            1 if resume == 0 => return self.allocate_arrow(23, 7),
            1 => self.phase(2)?,
            2 if self.has(FLAGS, ENDED)? => {
                self.play(133, 0)?;
                self.phase(3)?;
            }
            3 if self.read::<i32>(FRAME)? >= 30 => {
                if resume == 0 {
                    return self.call_out(VOICE, 15);
                }
                self.bs10_arrow()?;
            }
            4 | 5 => {
                let shots = self.read::<i16>(SHOTS)?;
                let mut queued = self.read::<i16>(FRAMES)?;
                if phase == 4 && self.has(832, X)? && shots > 0 {
                    self.write(SHOTS, shots - 1)?;
                    queued = queued.wrapping_add(1);
                    self.write(FRAMES, queued)?;
                    self.phase(5)?;
                }
                if self.has(FLAGS, ENDED)? {
                    queued = queued.wrapping_sub(1);
                    self.write(FRAMES, queued)?;
                    if queued <= 0 {
                        self.rest(16)?;
                        self.change(COMBAT, INHIBIT, 0)?;
                        self.change(FLAGS, 16, 0)?;
                        return Ok(0);
                    }
                    self.phase(1)?;
                }
            }
            _ => {}
        }
        target::request(
            self.ram,
            self.bodies,
            op::StickTurn,
            [self.actor, 0.013962635f32.to_bits(), 0, 0],
        )?;
        Ok(0)
    }
}
