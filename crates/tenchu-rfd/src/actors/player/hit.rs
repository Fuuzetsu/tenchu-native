//! Impact setup, airborne reactions, landing and recovery.
mod barrier;
pub(crate) mod credit;
mod defeat;
pub(super) mod feign;
mod flinch;
mod guard;
mod lethal;
mod prone;
mod reaction;
pub(super) mod restraint;
pub(crate) mod timed;
pub(super) use reaction::{Reaction, in_reaction};
mod knockback;
mod knockdown;
mod landing;
mod launch;
mod ukemi;
mod wall;
use super::*;
use crate::items::world;
use std::f32::consts::PI;

const DROP_ACCELERATION: u32 = 880;
const DECAY: u32 = 884;
const DROP_SPEED: u32 = 888;
const SLIDE: u32 = 892;
const REACTION_DELAY: u32 = WORK + 22;
const POST: u32 = 784;
const FRONT: u32 = 0x40000000;
const DAMAGE: u32 = WORK;
const SOURCE: u32 = DAMAGE + 16;
const ANGLE: u32 = DAMAGE + 24;
const KNOCKED_DOWN: u32 = DAMAGE + 44;
const DRIFT: u32 = DAMAGE + 48;
const LANDING_PHASE: u32 = DAMAGE + 52;
const LANDING_ACTION: u32 = DAMAGE + 56;
const COUNT: u32 = DAMAGE + 60;
const LAUNCH_OFFSET: u32 = DAMAGE + 64;
const LAUNCH: u32 = DAMAGE + 68;
const FALL: u32 = DAMAGE + 72;
const DOWN: u32 = DAMAGE + 76;
const POSITION: u32 = MODEL + 112;
const STAGE: u32 = 600;
const COMBAT: u32 = 1228;
const DELAY: u32 = 1212;
const FLAME_HITS: u32 = 1414;
const ANCHORED: u32 = 0x10;
const IN_EVENT: u32 = 0x2000;
const LANDED: u32 = 0x20000;
const DESCENDING: u32 = 0x40000;
const VIBRATE: u32 = 35;
const HIT_EFFECTS: u32 = 30;
const SHAKE: u32 = 31;
const LAND: u32 = 32;

fn recover(ram: &mut Memory<'_>, a: u32, mode: u32) -> Result<()> {
    if !crate::arena::is_player(ram.read::<u8>(a + 915)?)
        && ram.read::<f32>(a + 72)? >= 1.
        && ram.read::<u16>(a + 1224)? & 4 != 0
        && matches!(mode, 0 | 3)
    {
        ram.write(a + 1224, bytes_of(&2u16))?;
        ram.write(a + 1280, &[0; 4])?;
    }
    Ok(())
}

fn flame(ram: &mut Memory<'_>, a: u32, source: u32) -> Result<()> {
    if source == 0 {
        ram.write(a + FLAME_HITS, &[0; 2])?;
    } else if ram.read::<i16>(source + 132)? == 12000 {
        let n = ram.read::<i16>(a + FLAME_HITS)?;
        ram.write(a + FLAME_HITS, bytes_of(&n.wrapping_add(1)))?;
    }
    Ok(())
}

pub(super) fn knockdown_time(ram: &mut Memory<'_>, a: u32, frames: i32, pal: bool) -> Result<()> {
    let frames = if pal {
        frames.wrapping_mul(50) / 60
    } else {
        frames
    };
    ram.write(a + 1344, bytes_of(&(frames as i16)))
}

fn idle(ram: &mut Memory<'_>, a: u32, callback: u32) -> Result<()> {
    ram.write(a + 776, bytes_of(&callback))?;
    ram.write(a + 784, bytes_of(&callback))
}

fn end_attack(ram: &mut Memory<'_>, a: u32) -> Result<()> {
    if ram.read::<u32>(a + COMBAT)? & 0x8000 != 0 {
        if ram.read::<u16>(a + MODEL + 216)? != 15 {
            strikes::visibility(ram, a + MODEL, true, false)?;
        }
        strikes::end(ram, a)?;
    }
    Ok(())
}

fn begin(ram: &mut Memory<'_>, a: u32, callback: u32, mode: u32) -> Result<()> {
    actions::behavior(ram, a, 6)?;
    ram.write(a + CAMERA, &[0; 4])?;
    flags(ram, a + MODEL + 212, 0, 0x40000000)?;
    if ram.read::<u32>(a + FLAGS)? & ANCHORED != 0 {
        actions::release(ram, a, false)?;
    }
    flags(ram, a + FLAGS, 0x21f1f40, 0x20b0)?;
    end_attack(ram, a)?;
    flags(ram, a + MOTION, 0, 1)?;
    idle(ram, a, callback)?;
    recover(ram, a, mode)?;
    strikes::guard(ram, a, false)
}

fn actor_source(ram: &Memory<'_>, source: u32) -> Result<bool> {
    Ok(source != 0 && matches!(ram.read::<i16>(source+132)?,1..=9|1000..=9999))
}

fn hit_shot(ram: &mut Memory<'_>, a: u32, source: u32) -> Result<()> {
    if actor_source(ram, source)?
        && ram.read::<u32>(source + 148)? & 0x1000000 != 0
        && ram.read::<i32>(source + CAMERA)? != 49
    {
        let kind = ram.read::<u32>(source + 816)?;
        let id = if ram.read::<u8>(kind)? <= 2 { 6 } else { 25 };
        ram.write(source + CAMERA, bytes_of(&[49i32, id]))?;
        ram.write(source + 1160, bytes_of(&[a, source]))?;
    }
    Ok(())
}

fn delay(ram: &mut Memory<'_>, a: u32, source: u32) -> Result<()> {
    if a != 0 {
        ram.write(a + MODEL + 360, bytes_of(&4u16))?;
    }
    if actor_source(ram, source)? {
        ram.write(source + MODEL + 360, bytes_of(&4u16))?;
    }
    Ok(())
}

fn owner(ram: &Memory<'_>, a: u32) -> Result<u32> {
    ram.read(ram.read::<u32>(a + SOURCE)? + world::OWNER)
}

fn velocity(ram: &mut Memory<'_>, a: u32, pal: bool) -> Result<()> {
    let master = owner(ram, a)?;
    let [x, y, z] = ram.read::<[f32; 3]>(a + STAGE)?;
    let [mx, my, mz] = ram.read::<[f32; 3]>(master + 32)?;
    let dx = x - mx;
    let dz = z - mz;
    let distance = (dx * dx + dz * dz).sqrt()
        - (ram.read::<f32>(a + 64)? + ram.read::<f32>(master + 64)? - 10.);
    // Only the initial vertical speed scales to the shorter PAL duration.
    let vertical = (my - y) / ((if pal { 50. } else { 60. }) * 0.82);
    let duration = 60f32 * 0.82;
    ram.write(
        a + 880,
        bytes_of(&[duration, distance / duration, vertical]),
    )
}

fn pull(ram: &mut Memory<'_>, a: u32, pal: bool) -> Result<()> {
    strikes::movement(ram, a, ram.read(a + ANGLE)?, ram.read(a + 884)?)?;
    let mut speed = ram.read::<f32>(a + 888)?;
    let limit = if pal { -35. } else { -45. };
    if speed < limit {
        speed = limit;
        ram.write(a + 888, bytes_of(&speed))?;
    }
    let t = ram.read::<f32>(a + 880)? - if pal { 2.4 } else { 2. };
    let dy = ram.read::<f32>(a + 636)? + speed - 0.26 * t;
    ram.write(a + 880, bytes_of(&t))?;
    ram.write(a + 636, bytes_of(&dy))?;
    if dy > 0. {
        flags(ram, a + FLAGS, IN_EVENT, DESCENDING)?;
    }
    Ok(())
}

pub(crate) fn request(ram: &mut Memory<'_>, op: u32, [a, b, c, _]: [u32; 4]) -> Result<()> {
    match op {
        op::HookVelocity => velocity(ram, a, b != 0),
        op::HookPull => pull(ram, a, b != 0),
        op::KnockbackStart => begin(ram, a, b, c),
        op::KnockdownTime => knockdown_time(ram, a, b as i32, c != 0),
        op::HitFlame => flame(ram, a, b),
        op::HitDelay => delay(ram, a, b),
        op::HitShot => hit_shot(ram, a, b),
        op::MoveLaunched => launch::move_launched(ram, a, b != 0),
        op::RecoverAlert => recover(ram, a, b),
        op::MoveHeavy | op::MoveRising | op::MoveFirst | op::MoveRepeat => {
            knockback::motion(ram, a, op, b != 0)
        }
        _ => unreachable!(),
    }
}

impl Player<'_, '_> {
    fn impact_angle(&self, source: u32) -> Result<f32> {
        let [x, _, z] = self.read::<[f32; 3]>(STAGE)?;
        let [mx, _, mz] = self.ram.read::<[f32; 3]>(source + 32)?;
        Ok(wrap((x - mx).atan2(z - mz)))
    }

    fn launch_hooked(&mut self) -> Result<()> {
        let landing = self.scene.args[0];
        let mode = self.scene.enemies;
        self.write(CAMERA, 0i32)?;
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, false)?;
        }
        begin(self.ram, self.actor, self.scene.idle, mode)?;
        let source = self.read(SOURCE)?;
        flame(self.ram, self.actor, source)?;
        self.write(POSITION + 4, self.read::<f32>(STAGE + 4)?)?;
        let front = self.has(COMBAT, 0x40000000)?;
        let clips = if front {
            [30u32, 31, 43, 44]
        } else {
            [36, 37, 41, 42]
        };
        self.write(LAUNCH, clips)?;
        self.write(KNOCKED_DOWN, u32::from(front))?;
        self.write(DRIFT, 0f32)?;
        self.write(LANDING_ACTION, landing)?;
        self.write(LAUNCH_OFFSET, 0f32)?;
        self.write(DELAY, 0i16)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        let air = self.has(STATE, 0x200)?;
        self.play(if air { clips[0] } else { 70 }, 0)?;
        self.phase(if air { 2 } else { 1 })?;
        self.write(STATE, 0x10801200u32)?;
        let master = owner(self.ram, self.actor)?;
        let angle = self.impact_angle(master)?;
        self.write(ANGLE, angle)?;
        let yaw = wrap(if front { angle } else { angle + PI });
        self.write(HEADING, yaw)?;
        self.write(DRIFT, wrap(yaw + 0.))?;
        velocity(self.ram, self.actor, self.scene.pal != 0)
    }

    pub(super) fn hooked(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (0, 0) => {
                self.launch_hooked()?;
                Ok(HIT_EFFECTS)
            }
            (_, HIT_EFFECTS) => {
                self.channel(0, 3, 1)?;
                self.channel(1, 5, 1)?;
                self.write(COUNT, 0u32)?;
                self.write(LANDING_PHASE, 0i32)?;
                Ok(SHAKE)
            }
            (1, _) if self.has(FLAGS, ENDED)? => {
                self.play(self.read(LAUNCH)?, 3)?;
                self.phase(2)?;
                Ok(0)
            }
            (2, _) => Ok(LAND),
            _ => Ok(0),
        }
    }

    fn start_hook_drop(&mut self) -> Result<()> {
        actions::release(self.ram, self.actor, true)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(self.read(FALL)?, 0)?;
        self.change(FLAGS, 0, IN_EVENT)?;
        actions::start(self.ram, self.actor)?;
        self.write(STATE, 0x801000u32)?;
        self.write(LANDING_PHASE, 3i32)
    }

    pub(super) fn land_hook(&mut self, resume: u32) -> Result<u32> {
        let phase = self.read::<i32>(LANDING_PHASE)?;
        let player = crate::arena::is_player(self.read::<u8>(915)?);
        match phase {
            0 | 1 => {
                if phase == 0 {
                    self.change(STATE, 0, 0x200)?;
                    self.write(784, self.scene.args[0])?;
                    self.write(LANDING_PHASE, 1i32)?;
                }
                if self.has(FLAGS, LANDED)? {
                    self.change(FLAGS, LANDED | DESCENDING, 0)?;
                    self.snap_landing()?;
                    self.start_hook_drop()?;
                }
                return Ok(0);
            }
            2 => {
                if self.has(FLAGS, ENDED)? {
                    self.start_hook_drop()?;
                }
                return Ok(0);
            }
            3 => {
                if resume == 0 {
                    return self.events(self.scene.args[1]);
                }
                let pal = self.scene.pal != 0;
                if !self.step_drop(op::LandHooked)? {
                    return Ok(0);
                }
                knockdown_time(self.ram, self.actor, if player { 0 } else { 20 }, pal)?;
            }
            4 | 5 => {}
            _ => return Ok(0),
        }
        if phase != 5 {
            self.write(FRAMES, 0i16)?;
            self.write(LANDING_PHASE, 5i32)?;
        }
        self.knockdown(player, if phase == 5 { resume } else { 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_hook_inside_both_radii_pushes_back_with_the_same_horizontal_step_at_both_rates()
    -> Result<()> {
        let a = 128;
        let hook = 2200;
        let owner = 3100;
        let mut ram = Memory(&mut [0; 4096]);
        ram.write(a + SOURCE, bytes_of(&hook))?;
        ram.write(hook + world::OWNER, bytes_of(&owner))?;
        ram.write(owner + 32, bytes_of(&[6f32, -82., 8.]))?;
        ram.write(owner + 64, bytes_of(&30f32))?;
        ram.write(a + 64, bytes_of(&20f32))?;
        velocity(&mut ram, a, false)?;
        let [duration, horizontal, vertical] = ram.read::<[f32; 3]>(a + 880)?;
        velocity(&mut ram, a, true)?;
        assert_eq!(ram.read::<[f32; 3]>(a + 880)?, [duration, horizontal, -2.]);
        assert!(horizontal < 0. && vertical > -2.);
        Ok(())
    }
}
