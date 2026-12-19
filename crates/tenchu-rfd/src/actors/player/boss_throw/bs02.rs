//! BS02's throw plays the captor's attack track on the victim's clock.
//! The damage owner, the recipient of the restored health and the owner
//! of the health bar can be three different actors.
mod capture;
use super::*;
pub(in crate::actors::player) use capture::after;

const HOLDER_EVENTS: u32 = 143;
const LANDED: u32 = 0x20000;
const INHIBIT: u32 = 0x10000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Context {
    damage: u32,
    front: u32,
    impact: u32,
    enabled: [u32; 2],
    index: u32,
}

impl Context {
    fn pulse<S>(&self, host: &mut Host<S>, ram: &mut Memory<'_>, id: u8) -> Result<()> {
        if id < 2 && self.enabled[id as usize] != 0 {
            host.input.request(
                ram,
                op::Vibrate,
                [u32::from(id), 100, 5, crate::input::Pulse::Grab as u32],
            )?;
        }
        Ok(())
    }
}

fn drain<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    points: f32,
    restore: bool,
) -> Result<()> {
    let context: Context = ram.read(scene.args[1])?;
    let hud: health::Queue = ram.read(scene.args[2])?;
    let [target, holder] = ram.read::<[u32; 2]>(actor + SUBJECT)?;
    damage_captive(host, ram, actor, target, points, 0x10000, context.damage)?;
    let captive = ram.read::<u8>(target + 915)?;
    let attacker = ram.read::<u8>(holder + 915)?;
    if captive < 2 || attacker < 2 {
        context.pulse(host, ram, captive)?;
        let (display, player) = if attacker < 2 {
            (target, attacker)
        } else {
            (holder, captive)
        };
        ram.write(display + 84, bytes_of(&ram.read::<f32>(display + 72)?))?;
        hud.queue(ram, display, i32::from(player))?;
    }
    if restore {
        let owner = ram.read::<u32>(actor + TARGET)?;
        let [health, _, maximum] = ram.read::<[f32; 3]>(owner + 72)?;
        let next = health + points;
        ram.write(
            owner + 72,
            bytes_of(&if next >= maximum { maximum } else { next }),
        )?;
        hud.change(ram, owner)?;
    }
    Ok(())
}

pub(in crate::actors::player) fn before<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    service: u32,
    scene: &Scene,
    resume: u32,
) -> Result<bool> {
    let context: Context = ram.read(scene.args[1])?;
    if service == op::Bs02Held && resume == slam::SLAM {
        return slam::hurt(
            host,
            ram,
            actor,
            [scene.args[0], context.damage, scene.args[2]],
            true,
        );
    }
    if service == op::Bs02Capture
        && resume == capture::SHAKE
        && ram.read::<i16>(actor + PHASE)? == 1
    {
        let target = ram.read::<u32>(actor + SUBJECT)?;
        context.pulse(host, ram, ram.read(target + 915)?)?;
    }
    let mut phase = ram.read::<i16>(actor + PHASE)?;
    if service != op::Bs02Thrown || !(2..=6).contains(&phase) {
        return Ok(false);
    }
    if resume == HOLDER_EVENTS {
        let holder = ram.read(actor + PARTNER)?;
        if grab::released(ram, op::GrabHolderReleased, actor, holder)? != 0 {
            ram.write(actor + PHASE, bytes_of(&50i16))?;
        }
        if ram.read::<u32>(actor + FLAGS)? & ENDED == 0 {
            return Ok(true);
        }
        drain(host, ram, actor, scene, 10., false)?;
    } else if resume == 0 {
        let frame = ram.read::<i32>(actor + FRAME)?;
        for (step, start) in [(2, 149), (3, 271), (4, 300)] {
            if phase == step && frame >= start {
                drain(host, ram, actor, scene, 5., step != 2)?;
                phase += 1;
                ram.write(actor + PHASE, bytes_of(&phase))?;
            }
        }
        if phase == 5 && frame >= 345 {
            if frame % 3 == 0 {
                drain(host, ram, actor, scene, 1., true)?;
            }
            if frame >= 374 {
                ram.write(actor + PHASE, bytes_of(&6i16))?;
            }
        }
    }
    Ok(false)
}

impl Player<'_, '_> {
    pub(in crate::actors::player) fn bs02_grab(&mut self, throw: bool, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            if throw {
                self.write(CAMERA, [49i32, 31])?;
            }
            self.change(COMBAT, 0, 0x30040)?;
            self.change(FLAGS, if throw { 0 } else { 0x400 }, 32)?;
            if throw {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
            }
            self.play(if throw { 189 } else { 193 }, 6)?;
            self.phase(1)?;
        } else if matches!(phase, 1 | 2) {
            if phase == 1 && self.read::<i32>(FRAME)? > if throw { 405 } else { 250 } {
                if throw {
                    stealth::unpair(self.ram, self.actor)?;
                } else if resume == 0 {
                    return self.call_out(VOICE, 19);
                }
                self.phase(2)?;
            }
            if self.has(FLAGS, ENDED)? {
                if throw {
                    self.ram
                        .write(self.read::<u32>(SUBJECT)? + CAMERA, bytes_of(&10i32))?;
                }
                self.change(COMBAT, 0x30040, 0)?;
                self.finish(59)?;
            }
        }
        Ok(0)
    }

    fn bs02_pair(&mut self, throw: bool) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        let holder = self.read::<u32>(if throw { PARTNER } else { TARGET })?;
        if throw {
            self.write(CAMERA, [49i32, 31])?;
            stealth::link(self.ram, holder, self.actor)?;
        } else {
            self.write(CAMERA, 0i32)?;
        }
        self.write(STATE, 0x4000200u32)?;
        if throw {
            self.align_throw(holder)?;
        } else {
            self.match_carrier(holder)?;
            let yaw = self.ram.read::<f32>(holder + HEADING)?;
            self.write(HEADING, wrap(yaw + 0.))?;
            self.write(1188, wrap(yaw + PI))?;
        }
        self.change(FLAGS, 0, 0x20a0)?;
        if throw {
            self.change(COMBAT, 0, 0x30040)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.change(MOTION, 0, 0x100)?;
        self.shared(if throw { 190 } else { 194 }, 6)?;
        if !throw {
            self.change(FLAGS, 0, 0x100)?;
            self.change(COMBAT, 0, 64)?;
        }
        self.change(MOTION, 0, 1)?;
        if !throw {
            stealth::link(self.ram, holder, self.actor)?;
        }
        self.phase(2)
    }

    fn bs02_launch(&mut self, holder: Option<u32>) -> Result<()> {
        let context: Context = self.ram.read(self.scene.args[1])?;
        hit::request(
            self.ram,
            op::KnockbackStart,
            [self.actor, self.scene.idle, self.scene.enemies, 0],
        )?;
        self.write(884, -2.8f32)?;
        self.write(888, if holder.is_some() { 6f32 } else { 4f32 })?;
        self.write(880, 0.012f32)?;
        self.write(1212, 0i16)?;
        self.write(1344, if holder.is_some() { 120i16 } else { 150i16 })?;
        let yaw = self.read::<f32>(HEADING)?;
        let turn = match holder {
            Some(other) => yaw == self.ram.read::<f32>(other + HEADING)?,
            None => true,
        };
        if turn {
            self.write(HEADING, wrap(yaw + PI))?;
        }
        self.change(MOTION, 0, 0x100)?;
        self.play(if holder.is_some() { 184 } else { 187 }, 0)?;
        self.write(1800, context.front)?;
        self.write(1796, 0i32)?;
        self.phase(self.read::<i16>(PHASE)? + 1)
    }

    pub(in crate::actors::player) fn bs02_held(&mut self, resume: u32) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => self.phase(1)?,
            1 => self.bs02_pair(false)?,
            2..=9 => {
                let frame = self.read::<i32>(FRAME)?;
                if phase == 2 && frame >= 22 {
                    if resume == 0 {
                        return self.call_out(SOUND, 67);
                    }
                    self.phase(3)?;
                    phase = 3;
                }
                for (step, start, sound, hit) in
                    [(3, 48, 3157, 51), (5, 80, 3158, 85), (7, 110, 3159, 116)]
                {
                    if phase == step && frame >= start {
                        if resume != SOUND || self.scene.args[0] == 67 {
                            return self.call_out(SOUND, sound);
                        }
                        if self.scene.args[0] == sound {
                            return self.call_out(SOUND, 32);
                        }
                        phase += 1;
                        self.phase(phase)?;
                    }
                    if phase == step + 1 && frame >= hit {
                        if resume != slam::SLAM {
                            return Ok(slam::SLAM);
                        }
                        if phase == 8 {
                            stealth::unpair(self.ram, self.actor)?;
                        }
                        self.phase(phase + 1)?;
                        break;
                    }
                }
                if phase >= 7 && self.has(FLAGS, ENDED)? {
                    self.bs02_launch(None)?;
                }
            }
            10 => return Ok(32),
            _ => {}
        }
        Ok(0)
    }

    fn bs02_drop(&mut self, speed: f32) -> Result<()> {
        self.change(FLAGS, LANDED, 0)?;
        self.write(888, speed)?;
        self.phase(self.read::<i16>(PHASE)? + 1)
    }

    fn bs02_fall(&mut self) -> Result<()> {
        let speed = self.read::<f32>(888)?;
        self.write(636, self.read::<f32>(636)? + speed)?;
        self.write(888, speed + 0.2)
    }

    fn bs02_touchdown(&mut self) -> Result<()> {
        self.change(STATE, 0x200, 0)?;
        self.change(FLAGS, 0x60000, 0)?;
        self.change(MOTION, 0, 1)
    }

    fn bs02_impact(&mut self) -> Result<u32> {
        let context: Context = self.ram.read(self.scene.args[1])?;
        self.events(context.impact)
    }

    pub(in crate::actors::player) fn bs02_heavy(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase < 0 {
            return Ok(0);
        }
        if phase == 0 {
            self.set_attack_state(32)?;
            self.change(STATE, 0, 0x200)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(122, 6)?;
            self.phase(1)?;
        }
        if phase <= 1 {
            if resume == 0 {
                return self.motion_events(14);
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(123, 8)?;
            self.change(MOTION, 0, 1)?;
            self.change(FLAGS, 0, 0x40000)?;
            self.phase(2)?;
        }
        if phase <= 2 {
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.bs02_drop(0.77)?;
        }
        if phase <= 3 {
            if self.has(FLAGS, LANDED)? {
                self.play(124, 0)?;
                self.bs02_touchdown()?;
                strikes::end(self.ram, self.actor)?;
                self.phase(4)?;
            } else {
                self.bs02_fall()?;
            }
        } else if phase == 4 {
            if resume == 0 {
                return self.bs02_impact();
            }
            if self.has(FLAGS, ENDED)? {
                actions::release(self.ram, self.actor, true)?;
                self.change(MODEL + 212, 0x60000, 0)?;
                self.finish(12)?;
                self.change(MOTION, 1, 0)?;
                self.change(COMBAT, INHIBIT, 0)?;
            }
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn bs02_thrown(&mut self, resume: u32) -> Result<u32> {
        if resume == HOLDER_EVENTS {
            self.shared(191, 0)?;
            self.change(FLAGS, 0, 0x40000)?;
            self.bs02_drop(1.77)?;
            self.bs02_fall()?;
            return Ok(0);
        }
        match self.read::<i16>(PHASE)? {
            0 => self.phase(1)?,
            1 => self.bs02_pair(true)?,
            2..=6 => return Ok(HOLDER_EVENTS),
            7 if self.has(FLAGS, LANDED)? => {
                if resume == 0 {
                    return Ok(MATERIAL);
                }
                if resume == MATERIAL {
                    return self.call_out(SOUND, 8);
                }
                self.shared(192, 0)?;
                self.bs02_touchdown()?;
                self.phase(8)?;
            }
            7 => self.bs02_fall()?,
            8 => {
                if resume == 0 {
                    return self.bs02_impact();
                }
                if self.has(FLAGS, ENDED)? {
                    self.write(STATE, 0x801000u32)?;
                    self.write(1820, [41i32, 42])?;
                    self.write(1788, [0i32, 0])?;
                    actions::release(self.ram, self.actor, false)?;
                    self.play(41, 0)?;
                    self.write(1344, 60i16)?;
                    self.write(FRAMES, 0i16)?;
                    self.phase(9)?;
                    return self.knockdown(self.kind::<u8>(0)? < 2, 0);
                }
            }
            9 => return self.knockdown(self.kind::<u8>(0)? < 2, resume),
            50 => return self.break_throw(self.read(PARTNER)?, self.scene.args[2], 10),
            _ => {}
        }
        Ok(0)
    }
}
