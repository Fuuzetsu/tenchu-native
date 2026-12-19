//! The cloud refreshes its hit serial while active. Its task outlives
//! its registration, so the mist still has a source on the last tick.
use super::*;
use crate::pool::Pool;

pub(crate) fn cloud(
    ram: &mut Memory<'_>,
    actor: u32,
    callback: u32,
    serial: u16,
    tasks: &mut Tasks,
    pool: &mut Pool,
) -> Result<u32> {
    let id = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            alternate: 0,
            group: 16,
            priority: 9300,
            label: *b"SHOT",
            size: PULSE + size_of::<Pulse>() as u32,
        },
    )?;
    let mut body: Record = ram.read(id + BODY)?;
    body.init(55., 0., 13000);
    body.rotation = ram.read(actor + MODEL_ROTATION)?;
    body.position = model::joint_point(ram, actor + MODEL, 0)?;
    body.attack(Attack::sphere(0., 55., 0., 0x8f0020));
    body.serial = serial;
    let pulse = Pulse {
        owner: actor,
        direction: [0., 0., 0., 1.],
        speed: 1.,
        phase: 0,
        distance: 0.,
        timer: 0,
        hit: 0,
        ..ram.read(id + PULSE)?
    };
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, end, pal, effects]: [u32; 4],
) -> Result<u32> {
    let mut p: Pulse = ram.read(id + PULSE)?;
    if end != 0 || p.phase >= 4 {
        return Ok(2);
    }
    if p.phase == 0 {
        crate::effects::spirit::cloud(
            host,
            ram,
            id + BODY,
            if pal != 0 { 70 } else { 80 },
            ram.read(effects)?,
        )?;
        p.phase = 1;
    }
    if p.phase == 1 {
        let timer = p.timer;
        p.timer = timer.wrapping_add(1);
        if timer >= if pal != 0 { 50 } else { 60 } {
            p.phase = 2;
        }
    }
    let remove = p.phase == 2;
    if matches!(p.phase, 2 | 3) {
        p.phase += 1;
    } else {
        let serial = ram.read::<u16>(id + 152)?.wrapping_add(1);
        ram.write(id + 152, bytes_of(&serial))?;
    }
    ram.write(id + PULSE, bytes_of(&p))?;
    Ok(u32::from(remove))
}

pub(crate) fn trail(ram: &mut Memory<'_>, actor: u32, address: u32, serial: u16) -> Result<Vector> {
    let mut body: Record = ram.read(address + BODY)?;
    body.init(30., 0., 13000);
    body.position = model::joint_point(ram, actor + MODEL, 4)?;
    body.rotation = ram.read(actor + MODEL_ROTATION)?;
    let direction = heading(body.rotation[1]);
    let mut goal = body.position;
    goal[0] += direction.x * 400.;
    goal[1] += 0.;
    goal[2] += direction.z * 400.;
    body.attack(Attack::sphere(10., 30., 0., 0));
    body.serial = serial;
    ram.write(address + 26, &[16])?;
    ram.write(address + BODY, bytes_of(&body))?;
    ram.write(address + PULSE + 16, bytes_of(&actor))?;
    Ok(goal)
}
