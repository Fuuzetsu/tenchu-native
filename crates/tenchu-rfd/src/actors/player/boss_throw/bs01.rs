//! BS01 uses three distinct paired attacks. The capture deals repeated
//! protected hits from frame events, then a fixed hit on frame 201.
use super::*;
use std::f32::consts::FRAC_PI_6;

const SHAKE: u32 = 138;
const SUBJECT_VOICE: u32 = 145;

pub(in crate::actors::player) fn capture_hit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    world: u32,
    resume: u32,
) -> Result<u32> {
    let victim = ram.read(actor + SUBJECT)?;
    if resume == 0 {
        damage_captive(host, ram, actor, victim, 1., 0, scene.args[1])?;
        let voice = if host.rng.next() & 1 != 0 { 8u32 } else { 9 };
        ram.write(
            world + std::mem::offset_of!(Scene, args) as u32,
            bytes_of(&voice),
        )?;
        return Ok(SUBJECT_VOICE);
    }
    let hud: health::Queue = ram.read(scene.args[2])?;
    hud.grapple(ram, victim, actor, actor)?;
    Ok(0)
}

pub(in crate::actors::player) fn impact<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    service: u32,
    scene: &Scene,
    resume: u32,
) -> Result<()> {
    let (victim, source, amount) = match (service, resume) {
        (op::Bs01Capture, SHAKE) => (ram.read(actor + SUBJECT)?, actor, 15f32),
        (op::Bs01Thrown, SHAKE) => (actor, ram.read(actor + PARTNER)?, 20.),
        (op::Bs01Held, 0) if ram.read::<i16>(actor + PHASE)? == 2 => {
            let points = match ram.read::<i32>(actor + FRAME)? {
                48 => 5.,
                82 => 10.,
                _ => return Ok(()),
            };
            (actor, ram.read(actor + PARTNER)?, points)
        }
        _ => return Ok(()),
    };
    damage::request(
        host,
        ram,
        op::DamageActor,
        [victim, source, amount.to_bits(), scene.args[1]],
    )?;
    if service != op::Bs01Thrown {
        let hud: health::Queue = ram.read(scene.args[2])?;
        hud.grapple(ram, victim, source, actor)?;
    }
    Ok(())
}

impl Player<'_, '_> {
    fn start_bs01(&mut self, service: u32) -> Result<()> {
        let grab = service == op::Bs01Grab;
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(STATE, 0x4000000u32)?;
        self.change(COMBAT, 0, 0x30040)?;
        self.change(
            FLAGS,
            if service == op::Bs01Throw { 0 } else { 0x400 },
            if grab { 0x2020 } else { 32 },
        )?;
        if !grab {
            self.write(CAMERA, [49i32, 32])?;
        }
        strikes::end(self.ram, self.actor)?;
        actions::release(self.ram, self.actor, true)?;
        if !grab {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
        }
        let clip = match service {
            op::Bs01Grab => 189,
            op::Bs01Capture => 86,
            _ => 89,
        };
        self.play(clip, 8)?;
        self.phase(1)
    }

    pub(in crate::actors::player) fn bs01_throw(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        let grab = service == op::Bs01Grab;
        let throw = service == op::Bs01Throw;
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.start_bs01(service)?;
            return Ok(0);
        }
        if phase == 1 || grab && phase == 2 {
            if grab && phase == 1 {
                self.phase(2)?;
            }
            if resume == 0 {
                return self.motion_events(if grab {
                    12
                } else if throw {
                    14
                } else {
                    13
                });
            }
            if service == op::Bs01Capture && self.read::<i32>(FRAME)? == 201 && resume == PLAY {
                self.write(76, 15f32)?;
                self.write(148, 0u32)?;
                return self.call_out(SHAKE, 2);
            }
            if !grab
                && self.ram.read::<u32>(self.read::<u32>(SUBJECT)? + ACTION)?
                    != if throw { 53 } else { 39 }
            {
                self.phase(100)?;
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            if grab {
                stealth::unpair(self.ram, self.actor)?;
            }
            self.phase(100)?;
        } else if phase != 100 {
            return Ok(0);
        }
        if !grab {
            stealth::unpair(self.ram, self.actor)?;
        }
        if throw {
            self.ram
                .write(self.read::<u32>(SUBJECT)? + CAMERA, &[0; 4])?;
        }
        self.change(COMBAT, 0x30040, 0)?;
        self.change(FLAGS, if grab { 0x2020 } else { 32 }, 0)?;
        if grab || throw {
            self.turn(if grab { FRAC_PI_6 } else { -PI })?;
            self.change(MOTION, 0, 0x300)?;
        }
        actions::release(self.ram, self.actor, !throw)?;
        self.finish(if throw { 77 } else { 59 })?;
        Ok(0)
    }

    fn start_bs01_victim(&mut self, service: u32) -> Result<()> {
        let held = service == op::Bs01Held;
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(STATE, if held { 0x4800200u32 } else { 64 })?;
        self.change(
            FLAGS,
            if service == op::Bs01CaptureVictim {
                0x400
            } else {
                0
            },
            0x21a0,
        )?;
        self.change(COMBAT, 0, 64)?;
        if service == op::Bs01Thrown {
            self.write(784, self.scene.idle)?;
            self.write(776, self.scene.idle)?;
        }
        strikes::end(self.ram, self.actor)?;
        if held {
            actions::start(self.ram, self.actor)?;
        }
        self.phase(1)
    }

    fn bs01_link(&mut self, service: u32, holder: u32) -> Result<()> {
        let thrown = service == op::Bs01Thrown;
        let clip = match service {
            op::Bs01Held => 190,
            op::Bs01CaptureVictim => {
                self.write(CAMERA, [49i32, 35])?;
                87
            }
            _ => {
                self.write(CAMERA, [49i32, 36])?;
                90
            }
        };
        if thrown {
            self.change(MOTION, 0, 0x101)?;
            self.bind_throw(holder)?;
        } else {
            self.align_throw(holder)?;
            if service == op::Bs01CaptureVictim {
                self.change(MOTION, 0, 0x101)?;
            }
            stealth::link(self.ram, holder, self.actor)?;
            if service == op::Bs01Held {
                self.change(MOTION, 0, 0x101)?;
            }
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.shared(clip, 7)?;
        self.phase(2)
    }

    fn bs01_knockdown(&mut self, service: u32) -> Result<u32> {
        let capture = service == op::Bs01CaptureVictim;
        if capture {
            self.write(CAMERA, 0i32)?;
        }
        self.set_fallen(41, 0, true)?;
        actions::release(self.ram, self.actor, service == op::Bs01Held)?;
        if capture {
            self.turn(FRAC_PI_2)?;
        }
        self.play(41, 0)?;
        if !capture {
            self.turn(if service == op::Bs01Held {
                -1.3439035
            } else {
                -PI
            })?;
        }
        self.write(FRAMES, 0i16)?;
        self.phase(if service == op::Bs01Thrown { 3 } else { 4 })?;
        self.knockdown(self.kind::<u8>(0)? < 3, 0)
    }

    pub(in crate::actors::player) fn bs01_held(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        let held = service == op::Bs01Held;
        let holder = self.read::<u32>(if held { PARTNER } else { TARGET })?;
        if !held {
            self.write(MODEL + 380, 0u16)?;
        }
        let phase = self.read::<i16>(PHASE)?;
        let frame = self.read::<i32>(FRAME)?;
        match phase {
            0 => self.start_bs01_victim(service)?,
            1 => self.bs01_link(service, holder)?,
            2 | 3 if held => {
                if phase == 2 {
                    if frame == 85 && resume == 0 {
                        return Ok(MATERIAL);
                    }
                    if actions::step(
                        self.ram,
                        self.actor,
                        op::ActorDrop,
                        8.,
                        0.2,
                        self.scene.pal != 0,
                    )? == 0
                    {
                        return Ok(0);
                    }
                    actions::finish(self.ram, self.actor)?;
                    self.phase(3)?;
                }
                return self.bs01_knockdown(service);
            }
            2 if service == op::Bs01Thrown => {
                // A stable holder cannot have phase > 1 and phase == 1 in the same check.
                if resume == 0 {
                    if frame == 86 {
                        return self.call_out(SHAKE, 2);
                    }
                    if frame == 83 {
                        return Ok(MATERIAL);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    return self.bs01_knockdown(service);
                }
            }
            2 | 3 if service == op::Bs01CaptureVictim => {
                if phase == 2 {
                    if self.ram.read::<i16>(holder + PHASE)? == 1
                        && self.ram.read::<u32>(holder + ACTION)? != 38
                    {
                        self.phase(100)?;
                        return Ok(0);
                    }
                    if frame >= 220 {
                        self.phase(3)?;
                    }
                }
                if frame == 263 && resume == 0 {
                    return Ok(MATERIAL);
                }
                if self.has(FLAGS, ENDED)? {
                    return self.bs01_knockdown(service);
                }
            }
            3 | 4 if phase == if service == op::Bs01Thrown { 3 } else { 4 } => {
                return self.knockdown(self.kind::<u8>(0)? < 3, resume);
            }
            100 if !held => return self.break_throw(self.read(PARTNER)?, self.scene.args[2], 0),
            _ => {}
        }
        Ok(0)
    }
}
