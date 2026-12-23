//! EM10 steers from a stationary charge. EM23 and BS19 wait for
//! the end of the cast and then keep the heading taken at launch.
use super::*;
use crate::math::wrap;

const EM10: u32 = 0;
const EM23: u32 = 1;
const BS19: u32 = 2;
const PAL: u32 = 4;
const END: u32 = 8;
const FADE: u32 = 32;

pub(super) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, mode, parameter, callback]: [u32; 4],
) -> Result<u32> {
    let kind = mode & 3;
    let speed = match (kind, mode & PAL != 0) {
        (EM10, true) => 6.6,
        (EM10, false) => 5.5,
        (_, true) => 38.4,
        (_, false) => 32.,
    };
    let mut body = Record {
        position: model::joint_point(ram, actor + MODEL, 6)?,
        rotation: ram.read(actor + MODEL_ROTATION)?,
        ..Record::zeroed()
    };
    body.attack(match kind {
        EM10 => Attack::sphere(8., 20., 0., 0x800000),
        EM23 => Attack::sphere(10., 20., 0., 0x800000),
        BS19 => Attack::sphere(10., 30., 0., 0x800000),
        _ => unreachable!(),
    });
    if kind != EM10 && crate::arena::is_player(ram.read::<u8>(actor + PLAYER)?) {
        body.modes[0] = 0;
    }
    let pulse = Pulse {
        owner: actor,
        speed,
        parameter: f32::from_bits(parameter),
        ..Pulse::zeroed()
    };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            group: 16,
            priority: 9300,
            label: *b"HADO",
            size: PULSE + size_of::<Pulse>() as u32,
        },
    )?;
    body.serial = host.actors.serial();
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

fn turn(angle: f32, rate: f32) -> f32 {
    if angle > 0. {
        angle.min(rate)
    } else if angle < 0. {
        angle.max(-rate)
    } else {
        0.
    }
}

fn steer(ram: &Memory<'_>, body: &mut Record, pulse: &mut Pulse) -> Result<Vector> {
    let target = ram.read::<u32>(pulse.owner + TARGET)?;
    let offset = model::joint(ram, target + MODEL, 9)? - Vec3::from_slice(&body.position);
    let yaw = wrap(offset.x.atan2(offset.z));
    let basis = math::multiply(math::IDENTITY, math::rotation_y(-yaw));
    let [_, y, z, _] = math::transform(&basis, offset.extend(1.).to_array());
    let pitch = wrap(y.atan2(z));
    let [x, y, _, _] = body.rotation;
    body.rotation[0] = wrap(x + turn(wrap(pitch - x), 0.08));
    body.rotation[1] = wrap(y - turn(wrap(yaw - y), 0.05));
    body.rotation[2] = 0.;
    let basis = math::pitch_yaw(body.rotation[0], body.rotation[1]);
    pulse.direction = [0., 0., -pulse.speed, 1.];
    Ok(math::transform(&basis, pulse.direction))
}

fn advance(
    ram: &Memory<'_>,
    kind: u32,
    pal: bool,
    body: &mut Record,
    pulse: &mut Pulse,
) -> Result<Option<Vector>> {
    if pulse.phase == 0 {
        pulse.timer += 1;
        if kind == EM10 {
            if pulse.timer < if pal { 25 } else { 30 } {
                // The stationary projectile still checks for contact and advances distance.
                return Ok(Some([0., 0., 0., 1.]));
            }
        } else {
            if pulse.timer < if pal { 39 } else { 47 } {
                return Ok(None);
            }
            let axis = heading(ram.read(pulse.owner + 52)?);
            pulse.direction = axis.extend(0.).to_array();
            if kind == BS19 {
                let p = Vec3::from_slice(&body.position) + axis * (-40.);
                body.position = p.extend(1.).to_array();
            }
        }
        pulse.phase = 1;
    }
    if pulse.phase != 1 {
        return Ok(None);
    }
    let (delta, limit) = if kind == EM10 {
        (steer(ram, body, pulse)?, if pal { 200 } else { 240 })
    } else {
        let d = Vec3::from_slice(&pulse.direction) * pulse.speed;
        (
            d.extend(pulse.direction[3]).to_array(),
            if pal { 58 } else { 70 },
        )
    };
    pulse.timer += 1;
    if pulse.timer >= limit {
        pulse.phase = 2;
        Ok(None)
    } else {
        Ok(Some(delta))
    }
}

pub(super) fn fly<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, mode, impact, _]: [u32; 4],
) -> Result<u32> {
    let kind = mode & 3;
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    if mode & END != 0 || pulse.phase >= 4 {
        return Ok(REMOVE | RETIRE);
    }
    let mut body: Record = ram.read(id + BODY)?;
    if pulse.phase == 0 && kind != EM10 && ram.read::<i32>(pulse.owner + 808)? != 57 {
        pulse.phase = 2;
        ram.write(id + PULSE, bytes_of(&pulse))?;
        return Ok(0);
    }
    let delta = advance(ram, kind, mode & PAL != 0, &mut body, &mut pulse)?;
    let mut result = 0;
    if let Some(step) = delta {
        if let Some(hit) = pulse.trace(host, &mut body, step, 0x800000, false) {
            if pulse.hit == 0 {
                pulse.hit = 1;
            }
            let point = hit.extend(1.).to_array();
            if kind == BS19 {
                ram.write(impact, bytes_of(&point))?;
            } else {
                gun::impact(host, ram, point, false)?;
            }
            pulse.phase = 3;
            result = BOSS_IMPACT | REMOVE;
        }
    } else if pulse.phase >= 2 {
        // A timeout releases on both phases. An interrupted cast waits one tick.
        result = FADE | if pulse.phase == 2 { REMOVE } else { 0 };
        pulse.phase += 1;
    }
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(result)
}
