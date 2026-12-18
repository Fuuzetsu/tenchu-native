//! Wall kick launch, airborne strike and recovery. The launch compares
//! a pitch angle with two sine values, then uses the result as an angle.
use super::{Actors, actions, flags, strikes, target};
use crate::{
    bodies::Contacts,
    host::Memory,
    math::{self, wrap},
    model::{self, Rig, motion},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, PI};
use tenchu_assets::Result;

const DIRECTION: u32 = 1744;
const YAW: u32 = DIRECTION + 16;
const PITCH: u32 = DIRECTION + 40;
const SPEED: u32 = DIRECTION + 76;
const PHASE: u32 = 762;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const COMBAT: u32 = 1228;
const MODEL: u32 = 160;
const POSITION: u32 = MODEL + 112;
const HEADING: u32 = MODEL + 132;
const MOTION: u32 = MODEL + 80;
const SLIDE: u32 = 892;
const TIME: u32 = 1212;
const LANDED: u32 = 0x20000;
const ENDED: u32 = 8;

fn normalize(v: Vec3) -> Vec3 {
    let length = v.length();
    if length == 0. {
        Vec3::ZERO
    } else {
        v * length.recip()
    }
}

fn aim(normal: f32, mut direction: [f32; 4], target: Option<[f32; 4]>) -> ([f32; 4], f32, f32) {
    let mut heading = normal;
    let mut pitch = FRAC_PI_4.sin();
    if let Some(offset) = target {
        let [x, y, z] = normalize(Vec3::from_slice(&offset)).to_array();
        heading = wrap((-x).atan2(-z) + PI);
        pitch = wrap(y.atan2((x * x + z * z).sqrt()));
        direction[3] = offset[3];
        let low = FRAC_PI_6.sin();
        let high = 1.3962635f32.sin();
        if pitch < low {
            pitch = low;
        } else if pitch > high {
            pitch = high;
        } else {
            return ([x, y, z, direction[3]], heading, pitch);
        }
    }
    let rotation = math::multiply(
        math::multiply(math::IDENTITY, math::rotation_x(wrap(FRAC_PI_2 - pitch))),
        math::rotation_y(heading),
    );
    let point = math::transform(&rotation, [0., 100., 0., 0.]);
    direction[..3].copy_from_slice(&normalize(Vec3::from_slice(&point)).to_array());
    (direction, heading, pitch)
}

pub(crate) fn prepare(
    ram: &mut Memory<'_>,
    bodies: &Contacts,
    [actor, skills, stage, idle]: [u32; 4],
) -> Result<u32> {
    let player = u32::from(ram.read::<u8>(actor + 915)?);
    if player >= 2
        || ram.read::<u16>(skills + 2 * player)? & 4 == 0
        || ram.read::<u16>(actor + 1408)? & 2 != 0
        || ram.read::<u32>(actor + 828)? & 0x400 == 0
        || ram.read::<u32>(actor + FLAGS)? & (LANDED | 0x8000) != 0x8000
        || ram.read::<u32>(actor + STATE)? & 4 != 0
    {
        return Ok(0);
    }
    let [x, _, z] = ram.read::<[f32; 3]>(actor + 744)?;
    let normal = wrap(target::heading(x, z) + PI);
    let delta = wrap(normal - ram.read::<f32>(actor + 52)?).abs();
    if !(0.0..2.792527).contains(&delta) {
        return Ok(0);
    }
    let victim = target::Targets::new(ram, bodies, actor, stage)?.wall(ram, actor, normal)?;
    let offset = if victim != 0 {
        let joint = model::joint_point(ram, victim + MODEL, 1)?;
        let point = ram.read::<[f32; 4]>(actor + 600)?;
        Some(std::array::from_fn(|i| joint[i] - point[i]))
    } else {
        None
    };
    let (direction, heading, pitch) = aim(normal, ram.read(actor + DIRECTION)?, offset);
    ram.write(actor + DIRECTION, bytes_of(&direction))?;
    ram.write(actor + YAW, bytes_of(&heading))?;
    ram.write(actor + PITCH, bytes_of(&pitch))?;
    actions::set(ram, actor, 20)?;
    target::idle(ram, actor, idle)?;
    flags(ram, actor + FLAGS, 0x100000, 0)?;
    Ok(1)
}

fn dive(direction: [f32; 4], speed: f32, pal: bool, landed: bool) -> ([f32; 4], f32) {
    let [x, y, z, _] = direction;
    let mut movement = [x * speed, y * speed, z * speed, 0.];
    let limit = if pal { 35. } else { 45. };
    let next = if speed > limit { limit } else { speed + 0.8 };
    if !landed {
        movement[1] += 2.;
        if movement[1] > limit {
            movement[1] = limit;
        }
    }
    (movement, next)
}

const CEILING: u32 = 1;
const EVENTS: u32 = 2;
const SOUND: u32 = 3;
const VOICE: u32 = 4;
const SHAKE: u32 = 5;
const STEP: u32 = 6;
const DUST: u32 = 7;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    bank: [u32; 2],
    projection: u32,
    idle: u32,
    pal: u32,
    final_phase: u32,
    codes: u32,
    gauge: [u16; 2],
    old: [f32; 4],
}

fn turn(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let yaw = wrap(ram.read::<f32>(actor + HEADING)? + PI);
    ram.write(actor + HEADING, bytes_of(&yaw))
}

pub(crate) fn step(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    rig: &Rig,
    [actor, address, resume, _]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(address)?;
    let pal = scene.pal != 0;
    let play =
        |ram: &mut Memory<'_>, clip| motion::play_action(ram, rig, scene.bank, actor, clip, 0);
    let phase = ram.read::<i16>(actor + PHASE)?;
    let state = ram.read::<u32>(actor + FLAGS)?;
    match phase {
        0 if resume == 0 => {
            ram.write(actor + STATE, bytes_of(&0x300u32))?;
            if state & 0x400000 != 0 {
                turn(ram, actor)?;
            }
            play(ram, 73)?;
            flags(ram, actor + FLAGS, 0x460000, 0x80)?;
            target::idle(ram, actor, scene.idle)?;
            ram.write(actor + HEADING, bytes_of(&ram.read::<f32>(actor + YAW)?))?;
            ram.write(actor + SPEED, bytes_of(&8f32))?;
            let joint = model::joint(ram, actor + MODEL, 1)?.extend(1.).to_array();
            let old = ram.read::<[f32; 4]>(actor + POSITION)?;
            ram.write(address + 32, bytes_of(&old))?;
            ram.write(actor + POSITION, bytes_of(&joint))?;
            return Ok(CEILING);
        }
        0 => ram.write(actor + PHASE + 2, &[0; 2])?,
        1 if resume == 0 => return Ok(EVENTS),
        1 if resume == SOUND => flags(ram, actor + FLAGS, 0, 0x40000)?,
        1 if state & ENDED != 0 => {
            ram.write(actor + 768, bytes_of(&5u32))?;
            turn(ram, actor)?;
            play(ram, 74)?;
            return Ok(SOUND);
        }
        2 if resume == VOICE => {}
        2 if state & ENDED != 0 => {
            play(ram, 75)?;
            let clip = ram.read(actor + 792)?;
            let model = motion::clip(ram, actor, false, clip)?[2];
            let (mask, bits) = if model == 6 {
                flags(ram, actor + MOTION, 1, 0)?;
                (0x10000, 0x1040)
            } else {
                ram.write(
                    actor + MODEL + 128,
                    bytes_of(&ram.read::<f32>(actor + PITCH)?),
                )?;
                (0xc0000, 0xa11041)
            };
            actors.begin(
                ram,
                actor,
                strikes::Strike {
                    hit: strikes::Damage {
                        mask,
                        power: 10.,
                        flags: bits,
                    },
                    impact: 10,
                    final_phase: scene.final_phase as i16,
                    codes: scene.codes,
                    gauge: scene.gauge,
                },
            )?;
            flags(ram, actor + COMBAT, 0, 64)?;
            return Ok(VOICE);
        }
        3 if resume == SHAKE => {
            ram.write(
                actor + POSITION + 4,
                bytes_of(&ram.read::<f32>(actor + 684)?),
            )?;
            ram.write(actor + MODEL + 128, &[0; 4])?;
            ram.write(actor + PHASE, bytes_of(&4i16))?;
            ram.write(actor + SLIDE, bytes_of(&9f32))?;
            ram.write(actor + TIME, &[0; 2])?;
            return Ok(STEP);
        }
        3 => {
            let landed = state & LANDED != 0;
            let (movement, speed) = dive(
                ram.read(actor + DIRECTION)?,
                ram.read(actor + SPEED)?,
                pal,
                landed,
            );
            ram.write(actor + 632, bytes_of(&movement))?;
            ram.write(actor + SPEED, bytes_of(&speed))?;
            if !landed {
                return Ok(0);
            }
            ram.write(actor + 768, &[0; 4])?;
            flags(ram, actor + FLAGS, 0x60000, 0)?;
            flags(ram, actor + STATE, 0x200, 0)?;
            play(ram, 76)?;
            strikes::end(ram, actor)?;
            flags(ram, actor + COMBAT, 64, 0)?;
            return Ok(SHAKE);
        }
        4 => {
            let time = ram.read::<i16>(actor + TIME)?;
            if time % 3 == 0 && resume == 0 {
                return Ok(DUST);
            }
            let slide = ram.read::<f32>(actor + SLIDE)?;
            strikes::movement(ram, actor, ram.read(actor + HEADING)?, slide)?;
            ram.write(actor + SLIDE, bytes_of(&(slide * 0.94)))?;
            let next = time.wrapping_add(1);
            ram.write(actor + TIME, bytes_of(&next))?;
            if next <= if pal { 10 } else { 12 } {
                return Ok(0);
            }
            flags(ram, actor + MOTION, 0, 1)?;
            actions::anchor(ram, actor, scene.projection)?;
            play(ram, 77)?;
        }
        5 if state & ENDED != 0 => {
            flags(ram, actor + MOTION, 1, 0)?;
            actions::release(ram, actor, false)?;
            let [clip, _, action] = actions::rest(ram, actor, 0, 0)?;
            play(ram, clip)?;
            actions::set(ram, actor, action)?;
            return Ok(0);
        }
        _ => return Ok(0),
    }
    ram.write(actor + PHASE, bytes_of(&(phase + 1)))?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_limits_rebuild_the_direction_but_an_aimed_kick_keeps_the_joint_vector() {
        let (straight, _, pitch) = aim(0., [0.; 4], Some([0., 3., 4., 1.]));
        assert_eq!(straight, [0., 0.6, 0.8, 1.]);
        assert_eq!(pitch, 0.6f32.atan2(0.8));
        let (low, _, pitch) = aim(0., [0.; 4], Some([0., 0., 4., 1.]));
        assert_eq!(pitch, 0.5);
        assert!((low[1] - pitch.sin()).abs() < 0.000001);
        assert_eq!(low[3], 1.);
        let (_, _, pitch) = aim(0., [0.; 4], Some([0., 10., 0., 0.]));
        assert_eq!(pitch, 1.3962635f32.sin());
    }

    #[test]
    fn kick_uses_the_overshoot_once_before_clamping_and_skips_lift_on_landing() {
        for (pal, limit) in [(true, 35.), (false, 45.)] {
            let (movement, next) = dive([1., 0., 0., 0.], limit, pal, false);
            assert_eq!(movement, [limit, 2., 0., 0.]);
            let (movement, speed) = dive([1., 0., 0., 0.], next, pal, true);
            assert_eq!(movement, [limit + 0.8, 0., 0., 0.]);
            assert_eq!(speed, limit);
            let (movement, _) = dive([0., 1., 0., 0.], next, pal, false);
            assert_eq!(movement[1], limit);
        }
    }
}
