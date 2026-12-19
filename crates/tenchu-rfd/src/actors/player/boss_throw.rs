//! Character-specific boss throws and capture sequences.
pub(super) mod bs01;
pub(super) mod bs02;
mod bs11;
mod bs13;
pub(super) mod bs18;
mod bs21;
pub(super) mod em05;
pub(super) mod em08;
pub(super) mod em12;
pub(super) mod restraint;
pub(super) use bs13::DROP_SHAKE;
mod grip;
use super::*;
use crate::{
    actors::{damage, grab, health, stealth},
    host::Host,
    model,
};
pub(super) use bs11::SHAKE;
pub(super) use grip::grip_damage;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const PARTNER: u32 = 1760;
const SUBJECT: u32 = 1160;
const TARGET: u32 = 1164;
const COMBAT: u32 = 1228;
const POSITION: u32 = MODEL + 112;
const FRAME: u32 = MODEL + 96;
const SHOT: u32 = 772;
const ACTION: u32 = 808;
const MATERIAL: u32 = 124;
const DUST: u32 = 125;
pub(super) const LAND: u32 = 126;
const PULSE: u32 = 127;
const REATTACH: u32 = 88;
const SOUND: u32 = 28;
const VOICE: u32 = 27;

pub(super) fn capture_hit<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    service: u32,
) -> Result<u32> {
    let [value, damage_scene, queue] = scene.args;
    let (amount, flags) = if service == op::Bs11Grab {
        let hit = if ram.read::<i32>(actor + FRAME)? == 46 {
            10.
        } else {
            20.
        };
        (hit, 0x10000u32)
    } else {
        (value as i32 as f32, 0)
    };
    let victim = match service {
        op::DamageScenePlayer => host.bodies.roster().0[0],
        op::Bs11Grab => ram.read(actor + TARGET)?,
        _ => ram.read(actor + SUBJECT)?,
    };
    let mut amount = captive_amount(host, ram, actor, victim, amount, flags)?;
    if service == op::Em04CaptureHit && target::player(ram, actor)? {
        amount = (f32::from_bits(amount) * 0.5).to_bits();
    }
    damage::request(
        host,
        ram,
        op::DamageActor,
        [victim, actor, amount, damage_scene],
    )?;
    if matches!(service, op::Bs05CaptureHit | op::Em04CaptureHit) {
        let list: health::Queue = ram.read(queue)?;
        list.grapple(ram, victim, actor, actor)?;
    }
    Ok(0)
}

fn cut_vector(ram: &mut Memory<'_>, actor: u32, world: u32) -> Result<()> {
    cut_between(ram, actor, ram.read(actor + SUBJECT)?, world)
}

fn cut_between(ram: &mut Memory<'_>, actor: u32, victim: u32, world: u32) -> Result<()> {
    let a = ram.read::<[f32; 4]>(actor + 32)?;
    let b = ram.read::<[f32; 4]>(victim + 32)?;
    let cut: [f32; 4] = std::array::from_fn(|i| a[i] - b[i]);
    ram.write(
        world + std::mem::offset_of!(Scene, point) as u32,
        bytes_of(&cut),
    )
}

fn captive_amount<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    victim: u32,
    amount: f32,
    flags: u32,
) -> Result<u32> {
    ram.write(actor + 76, bytes_of(&amount))?;
    ram.write(actor + 148, bytes_of(&flags))?;
    let amount = damage::request(host, ram, op::ProtectedDamage, [victim, actor, 0, 0])?;
    ram.write(victim + 1780, &[0])?;
    Ok(amount)
}

fn damage_captive<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    victim: u32,
    amount: f32,
    flags: u32,
    damage_scene: u32,
) -> Result<()> {
    let amount = captive_amount(host, ram, actor, victim, amount, flags)?;
    damage::request(
        host,
        ram,
        op::DamageActor,
        [victim, actor, amount, damage_scene],
    )?;
    Ok(())
}

pub(super) fn impact<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    service: u32,
    scene: &Scene,
) -> Result<()> {
    if ram.read::<i16>(actor + PHASE)? == 3 {
        let (slot, amount) = match service {
            op::Bs04Held | op::Bs13Held => (PARTNER, 15f32),
            op::Bs11Thrown => (TARGET, 30f32),
            _ => (PARTNER, 20f32),
        };
        let source = ram.read(actor + slot)?;
        damage::request(
            host,
            ram,
            op::DamageActor,
            [actor, source, amount.to_bits(), scene.args[1]],
        )?;
        if service == op::Bs19Held {
            let queue: health::Queue = ram.read(scene.args[2])?;
            queue.grapple(ram, actor, source, actor)?;
        } else if service == op::Bs13Held {
            health::show_nonplayer(ram, actor, source, scene.args[2])?;
        }
    }
    Ok(())
}

impl Player<'_, '_> {
    pub(super) fn break_throw(&mut self, holder: u32, queue: u32, camera: i32) -> Result<u32> {
        self.escape_capture(holder, queue, camera, 0x8f0002)
    }

    fn escape_capture(&mut self, holder: u32, queue: u32, camera: i32, flags: u32) -> Result<u32> {
        self.write(CAMERA, camera)?;
        self.change(FLAGS, 0x2000100, 0)?;
        self.write(STATE, 0x1200u32)?;
        self.change(COMBAT, 64, 0)?;
        self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + PI))?;
        hit::credit::apply(self.ram, self.actor, holder, flags, self.ram.read(queue)?)?;
        Ok(82)
    }

    fn capture_dust(&mut self, joint: u32) -> Result<u32> {
        let point = model::joint_point(self.ram, self.actor + MODEL, joint)?;
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&point),
        )?;
        self.call_out(DUST, joint)
    }

    fn boss_capture(&mut self, bs05: bool, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        if phase == 1 {
            if resume == 0 {
                return if bs05 {
                    self.motion_events(15)
                } else {
                    self.events(self.scene.args[0])
                };
            }
            if !bs05 && self.read::<i32>(FRAME)? == 398 {
                if resume == PLAY {
                    return self.capture_dust(29);
                }
                if self.scene.args[0] == 29 {
                    return self.capture_dust(24);
                }
            }
            let victim = self.read::<u32>(SUBJECT)?;
            if self.ram.read::<u32>(victim + ACTION)? != 39 {
                self.phase(100)?;
                if bs05 {
                    return Ok(0);
                }
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            if !bs05 {
                self.phase(100)?;
            }
        }
        if !bs05 && matches!(phase, 1 | 100) {
            stealth::unpair(self.ram, self.actor)?;
            self.change(COMBAT, 0x30040, 0)?;
            self.change(FLAGS, 32, 0)?;
            self.finish(59)?;
        } else if bs05 {
            match phase {
                1 => {
                    stealth::unpair(self.ram, self.actor)?;
                    self.turn(1.2217305)?;
                    self.change(MOTION, 0, 0x300)?;
                    strikes::visibility(self.ram, self.actor + MODEL, false, false)?;
                    self.change(COMBAT, 0x30040, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.finish(59)?;
                }
                100 => {
                    actions::release(self.ram, self.actor, false)?;
                    self.play(194, 8)?;
                    self.phase(101)?;
                }
                101 if self.has(FLAGS, ENDED)? => {
                    strikes::visibility(self.ram, self.actor + MODEL, false, false)?;
                    self.change(COMBAT, 0x30040, 0)?;
                    self.change(FLAGS, 32, 0)?;
                    self.change(MOTION, 0, 0x101)?;
                    self.finish(52)?;
                }
                _ => {}
            }
        }
        Ok(0)
    }

    pub(super) fn boss_throw(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let bs05 = service == op::Bs05Capture;
        if phase == 0 {
            actions::behavior(self.ram, self.actor, 6)?;
            self.write(STATE, 0x4000000u32)?;
            self.change(COMBAT, 0, 0x30040)?;
            self.change(FLAGS, 0, 32)?;
            if !bs05 {
                self.write(CAMERA, 49i32)?;
                self.write(SHOT, 32i32)?;
            }
            strikes::end(self.ram, self.actor)?;
            if bs05 {
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(195, 8)?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
            } else {
                actions::release(self.ram, self.actor, false)?;
                self.play(if service == op::Bs03Capture { 86 } else { 189 }, 8)?;
            }
            self.phase(1)?;
            return Ok(0);
        }
        if service == op::Bs03Capture || bs05 {
            return self.boss_capture(bs05, resume);
        }
        let extra = service == op::Bs04Grab;
        if matches!(phase, 1 | 2) {
            if phase == 1 {
                if !extra && resume == 0 {
                    return self.call_out(SOUND, 67);
                }
                self.phase(2)?;
            }
            if extra && resume == 0 {
                return self.motion_events(9);
            }
            let partner = self.read(PARTNER)?;
            if grab::released(self.ram, op::GrabTargetReleased, self.actor, partner)? != 0 {
                self.phase(100)?;
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            stealth::unpair(self.ram, self.actor)?;
            self.phase(100)?;
        } else if phase != 100 {
            return Ok(0);
        }
        actions::release(self.ram, self.actor, false)?;
        self.turn(if extra { -0.98960173 } else { FRAC_PI_4 })?;
        self.change(COMBAT, 0x30040, 0)?;
        self.finish(59)?;
        Ok(0)
    }

    fn bind_throw(&mut self, holder: u32) -> Result<()> {
        stealth::link(self.ram, holder, self.actor)?;
        self.align_throw(holder)
    }

    fn align_throw(&mut self, holder: u32) -> Result<()> {
        self.match_carrier(holder)?;
        let heading = self.ram.read::<f32>(holder + 52)?;
        self.write(HEADING, wrap(heading + 0.))?;
        self.write(1188, wrap(heading + PI))
    }

    fn pair_boss(&mut self, holder: u32, clip: u32) -> Result<()> {
        self.bind_throw(holder)?;
        self.change(MOTION, 0, 0x101)?;
        if matches!(clip, 194 | 196) {
            self.change(FLAGS, 0x10, 0)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.shared(clip, 8)?;
        self.phase(2)
    }

    fn fallen_pose(&mut self, down: i32, delay: i16, prone: bool) -> Result<()> {
        self.set_fallen(down, delay, prone)?;
        actions::release(self.ram, self.actor, false)
    }

    fn set_fallen(&mut self, down: i32, delay: i16, prone: bool) -> Result<()> {
        self.down_pose(down, delay, prone)?;
        self.write(1796, 0i32)
    }

    fn down_pose(&mut self, down: i32, delay: i16, prone: bool) -> Result<()> {
        self.write(STATE, 0x801000u32)?;
        self.write(1820, [down, down + 1])?;
        self.write(1788, [i32::from(prone), 0])?;
        self.write(1212, delay)
    }

    fn land_side(&mut self, down: i32, turn: f32, delay: i16, prone: bool) -> Result<u32> {
        self.fallen_pose(down, delay, prone)?;
        self.turn(turn)?;
        self.play(down as u32, 0)?;
        self.after_fall()
    }

    fn after_fall(&mut self) -> Result<u32> {
        self.write(FRAMES, 0i16)?;
        self.phase(self.read::<i16>(PHASE)? + 1)?;
        self.knockdown(self.kind::<u8>(0)? < 3, 0)
    }

    pub(super) fn boss_captive(&mut self, service: u32, resume: u32) -> Result<u32> {
        let bs03 = service == op::Bs03CaptureVictim;
        let bs21 = service == op::Bs21CaptureVictim;
        let holder = self.read::<u32>(TARGET)?;
        self.write(MODEL + 380, 0u16)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 64u32)?;
                self.change(FLAGS, 0, if bs03 { 0x25a0 } else { 0x21a0 })?;
                self.change(COMBAT, 0, 64)?;
                if bs03 {
                    self.write(784, self.scene.idle)?;
                    self.write(776, self.scene.idle)?;
                }
                strikes::end(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => {
                let (shot, clip) = match service {
                    op::Bs03CaptureVictim => (34, 87),
                    op::Bs21CaptureVictim => (53, 194),
                    _ => (46, 196),
                };
                self.write(CAMERA, [49i32, shot])?;
                self.pair_boss(holder, clip)?;
            }
            2 | 3 if phase == 2 || !bs03 => {
                if phase == 2 && resume == 0 {
                    if !bs03
                        && self.ram.read::<i32>(holder + FRAME)? >= if bs21 { 350 } else { 430 }
                    {
                        self.phase(3)?;
                    } else if self.ram.read::<i16>(holder + PHASE)? == 1
                        && self.ram.read::<u32>(holder + ACTION)? != 38
                    {
                        self.phase(100)?;
                        return Ok(0);
                    }
                }
                let effect = if bs03 {
                    480
                } else if bs21 {
                    350
                } else {
                    447
                };
                if self.read::<i32>(FRAME)? == effect && resume == 0 {
                    return Ok(MATERIAL);
                }
                if self.has(FLAGS, ENDED)? {
                    self.write(CAMERA, 0i32)?;
                    return if bs03 {
                        self.land_side(43, FRAC_PI_2, 60, true)
                    } else if bs21 {
                        self.set_fallen(41, 0, false)?;
                        self.write(1344, 60i16)?;
                        actions::release(self.ram, self.actor, false)?;
                        self.play(41, 0)?;
                        self.after_fall()
                    } else {
                        self.land_side(43, -2.792527, 0, false)
                    };
                }
            }
            3 | 4 if phase == if bs03 { 3 } else { 4 } => {
                return self.knockdown(self.kind::<u8>(0)? < 3, resume);
            }
            100 => return self.break_throw(self.read(PARTNER)?, self.scene.args[2], 0),
            _ => {}
        }
        Ok(0)
    }

    fn throw_fall(&mut self, extra: bool, resume: u32, second: bool) -> Result<u32> {
        if resume == 0 {
            if actions::step(
                self.ram,
                self.actor,
                op::ActorDrop,
                if second { 2. } else { 10. },
                0.2,
                self.scene.pal != 0,
            )? == 0
            {
                return Ok(0);
            }
            if !second {
                self.write(CAMERA, 0i32)?;
            }
            actions::finish(self.ram, self.actor)?;
            return Ok(LAND);
        }
        if resume == LAND {
            return self.call_out(SOUND, 8);
        }
        if second {
            actions::release(self.ram, self.actor, false)?;
            self.shared(193, 0)?;
            self.phase(6)?;
        } else {
            if resume == SOUND {
                return self.call_out(VOICE, 9);
            }
            if resume == VOICE && !extra && target::player(self.ram, self.actor)? {
                return Ok(PULSE);
            }
            self.throw_landing(extra, 191, 0x801200)?;
        }
        Ok(0)
    }

    fn move_to_hip(&mut self) -> Result<()> {
        let [x, _, z, _] = model::joint_point(self.ram, self.actor + MODEL, 1)?;
        self.write(POSITION, x)?;
        self.write(POSITION + 8, z)
    }

    fn throw_landing(&mut self, extra: bool, clip: u32, state: u32) -> Result<()> {
        self.change(MOTION, 0, 1)?;
        actions::release(self.ram, self.actor, extra)?;
        self.move_to_hip()?;
        if extra {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
        }
        self.shared(clip, 0)?;
        self.write(POSITION + 4, self.read::<f32>(684)?)?;
        self.write(STATE, state)?;
        self.phase(4)
    }

    pub(super) fn boss_held(&mut self, extra: bool, resume: u32) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                if !extra {
                    self.write(CAMERA, 0i32)?;
                }
                self.write(STATE, 0x4800200u32)?;
                self.change(FLAGS, 0, 0x21a0)?;
                self.change(COMBAT, 0, 64)?;
                strikes::end(self.ram, self.actor)?;
                self.phase(1)?;
            }
            1 => {
                if extra {
                    self.write(CAMERA, 49i32)?;
                    self.write(SHOT, 32i32)?;
                }
                self.pair_boss(holder, 190)?;
            }
            2 => {
                if self.has(FLAGS, ENDED)? {
                    actions::start(self.ram, self.actor)?;
                    self.change(FLAGS, 0x2000, 0)?;
                    self.phase(3)?;
                } else if grab::released(self.ram, op::GrabHolderReleased, self.actor, holder)? != 0
                {
                    self.phase(13)?;
                }
            }
            3 => return self.throw_fall(extra, resume, false),
            4 if self.has(FLAGS, ENDED)? => {
                if !extra {
                    return self.land_side(41, -0.43633232, 60, true);
                }
                actions::release(self.ram, self.actor, true)?;
                actions::start(self.ram, self.actor)?;
                self.shared(192, 0)?;
                self.phase(5)?;
                return self.throw_fall(true, 0, true);
            }
            5 if extra => return self.throw_fall(true, resume, true),
            6 if extra && self.has(FLAGS, ENDED)? => {
                return self.land_side(41, -1.3439035, 0, true);
            }
            5 | 7 if phase == if extra { 7 } else { 5 } => {
                return self.knockdown(self.kind::<u8>(0)? < 3, resume);
            }
            13 => {
                if resume == 0 {
                    return Ok(REATTACH);
                }
                return self.break_throw(holder, self.scene.args[2], 10);
            }
            _ => {}
        }
        Ok(0)
    }
}
