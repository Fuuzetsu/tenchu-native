//! BS06's spread, delayed and diving seals. The delayed shot runs its
//! collision query and accrues distance even on the forty stationary ticks.
use super::{
    Attack, BODY, Host, MODEL, MODEL_ROTATION, Memory, PULSE, Pulse, Record, Result, Spec, TARGET,
    Vec3, Vector, Zeroable, bytes_of, heading, model,
};
use crate::{Pad, effects::ofuda::flight};

const SPREAD: u32 = 0;
const DELAYED: u32 = 1;
const DIVE: u32 = 2;
const REGISTER: u32 = 1;
const SOUND: u32 = 2;
const REMOVE: u32 = 4;
const DESTROY: u32 = 8;

pub(super) fn cast<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [owner, kind, scene, _]: [u32; 4],
) -> Result<u32> {
    let [callback, split, pal, point, axis] = ram.read::<[u32; 5]>(scene)?;
    let (position, direction) = if point == 0 {
        (
            model::joint_point(ram, owner + MODEL, 4)?,
            heading(f32::from_bits(axis)),
        )
    } else {
        (ram.read(point)?, Vec3::from_array(ram.read(axis)?))
    };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            priority: 9300,
            group: 16,
            label: *b"CHM_",
            size: PULSE + size_of::<Pulse>() as u32,
        },
    )?;
    let mut body = Record {
        position,
        rotation: ram.read(owner + MODEL_ROTATION)?,
        serial: host.actors.serial(),
        ..Record::zeroed()
    };
    body.attack(if kind == SPREAD {
        Attack::sphere(1., 60., 0., 0x8f0020)
    } else {
        Attack::sphere(18., 10., 0., 0x800000)
    });
    body.modes[0] = u8::from(split == 0);
    body.flags = 4;
    let pulse = Pulse {
        owner,
        direction: direction.extend(1.).to_array(),
        speed: if pal != 0 { 18. } else { 15. },
        ..Pulse::zeroed()
    };
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

fn release<S>(host: &mut Host<S>, ram: &mut Memory<'_>, pulse: &mut Pulse) -> Result<()> {
    if pulse.effect != 0 && flight::advance(host, ram, pulse.effect)? != 0 {
        pulse.effect = 0;
    }
    Ok(())
}

fn offset(ram: &Memory<'_>, body: &mut Record, pulse: &Pulse, radius: f32) -> Result<()> {
    let turn = heading(ram.read(pulse.owner + 52)?);
    body.position = (Vec3::from_slice(&body.position) + turn * radius)
        .extend(1.)
        .to_array();
    Ok(())
}

fn travel(pulse: &Pulse) -> Vector {
    (Vec3::from_slice(&pulse.direction) * pulse.speed)
        .extend(1.)
        .to_array()
}

fn delayed<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    p: &mut Pulse,
    body: &mut Record,
) -> Result<u32> {
    let mut step = [0., 0., 0., 1.];
    if p.phase == 0 {
        p.timer += 1;
        if p.timer > 40 {
            offset(ram, body, p, -40.)?;
            p.timer = 0;
            p.phase = 1;
        }
    }
    if p.phase == 1 {
        step = travel(p);
        if p.distance >= 2400. {
            p.phase = 2;
        }
    }
    if p.phase >= 2 {
        release(host, ram, p)?;
        let flags = if p.phase == 2 { REMOVE } else { 0 };
        p.phase += 1;
        return Ok(flags);
    }
    if p.trace(host, body, step, 0x800000, false).is_none() {
        return Ok(0);
    }
    p.hit = 1;
    p.phase = 3;
    Ok(SOUND | REMOVE)
}

fn spread_ready(ram: &Memory<'_>, p: &Pulse, body: &Record, split: bool) -> Result<bool> {
    if p.distance >= 800. {
        return Ok(true);
    }
    if split {
        return Ok(ram.read::<u32>(p.owner + 824)? & u32::from(Pad::X) != 0);
    }
    let target = ram.read::<u32>(p.owner + TARGET)?;
    let [x, _, z, _] = ram.read::<Vector>(target + BODY)?;
    let dx = x - body.position[0];
    let dz = z - body.position[2];
    Ok(dx * dx + dz * dz < 14400.)
}

fn attack<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    p: &mut Pulse,
    body: &mut Record,
    kind: u32,
    split: bool,
) -> Result<u32> {
    let mut flags = 0;
    let mut step = [0., 0., 0., 1.];
    if p.phase == 0 {
        p.phase = 1;
        offset(ram, body, p, if kind == DIVE { -60. } else { -40. })?;
        if kind == DIVE {
            return Ok(0);
        }
    } else if p.phase == 1 {
        step = travel(p);
        let ready = if kind == DIVE {
            p.distance >= 600.
        } else {
            spread_ready(ram, p, body, split)?
        };
        if ready {
            // Diving seals are already registered. The second entry goes
            // away here at phase three and the first at task retirement.
            flags |= REGISTER;
            release(host, ram, p)?;
            p.phase = 2;
        }
    }
    if p.phase == 2 {
        p.timer += 1;
        if p.timer <= 60 {
            return Ok(flags);
        }
        p.timer = 0;
        p.phase = 3;
    }
    if p.phase == 3 {
        p.timer += 1;
        if p.timer <= 10 {
            return Ok(flags);
        }
        release(host, ram, p)?;
        flags |= REMOVE;
        p.phase = 4;
    }
    if p.phase == 4 {
        p.phase = 5;
    } else if p
        .move_until_hit(host, body, step, 0x800000, false)
        .is_some()
    {
        p.hit = 1;
        if kind == DIVE {
            p.phase = 100;
        } else {
            if p.triggered == 0 {
                release(host, ram, p)?;
                p.triggered = 1;
            }
            p.phase = 2;
        }
    }
    Ok(flags)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, kind, split, end]: [u32; 4],
) -> Result<u32> {
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    let mut body: Record = ram.read(id + BODY)?;
    let last = if kind == DELAYED { 4 } else { 5 };
    let flags = if end != 0 || pulse.phase >= last {
        release(host, ram, &mut pulse)?;
        REMOVE | DESTROY
    } else if kind == DELAYED {
        delayed(host, ram, &mut pulse, &mut body)?
    } else {
        attack(host, ram, &mut pulse, &mut body, kind, split != 0)?
    };
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(flags)
}
