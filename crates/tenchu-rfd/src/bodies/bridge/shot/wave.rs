//! The traveling sword wave unregisters on impact. Its ribbon keeps
//! moving until the following update, even on an actor hit.
use super::*;
use crate::effects::ribbon;

pub(super) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, pal, _, _]: [u32; 4],
) -> Result<u32> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepWeaponWave),
            alternate: 0,
            priority: 9300,
            group: 16,
            label: *b"WAVE",
            size: PULSE + size_of::<Pulse>() as u32,
        },
    )?;
    let mut body: Record = ram.read(id + BODY)?;
    body.init(30., -200., 13000);
    body.position = ram.read(actor + BODY)?;
    body.rotation = ram.read(actor + MODEL_ROTATION)?;
    body.attack(Attack {
        damage: 10.,
        radius: 30.,
        height: -200.,
        flags: 0x800000,
        shape: 2,
    });
    if crate::actors::target::player(ram, actor)? {
        body.modes[0] = 0;
    }
    body.serial = host.actors.serial();
    ram.write(id + BODY, bytes_of(&body))?;
    let direction = heading(body.rotation[1]);
    let speed = if pal != 0 { 36. } else { 30. };
    let item = ram.read(actor + 876)?;
    let effect = ribbon::wave(host, ram, item, (direction * speed).extend(1.).to_array())?;
    let pulse = Pulse {
        direction: direction.extend(1.).to_array(),
        owner: actor,
        effect,
        speed,
        distance: 0.,
        phase: 0,
        hit: 0,
        ..ram.read(id + PULSE)?
    };
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

pub(super) fn step(
    collision: &mut crate::collision::Stage,
    ram: &mut Memory<'_>,
    [id, ending, _, _]: [u32; 4],
) -> Result<u32> {
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    if ending != 0 || pulse.phase >= 4 {
        return Ok(2);
    }
    if pulse.phase == 0 {
        pulse.phase = 1;
    }
    if pulse.phase == 1 && pulse.distance >= 800. {
        pulse.phase = 2;
    }
    let remove = if matches!(pulse.phase, 2 | 3) {
        ribbon::stop_wave(ram, pulse.effect)?;
        pulse.phase += 1;
        pulse.phase == 3
    } else {
        let mut body: Record = ram.read(id + BODY)?;
        let origin = Vec3::from_slice(&body.position);
        let velocity = Vec3::from_slice(&pulse.direction) * pulse.speed;
        if pulse.hit != 0
            || collision
                .shot_hit(origin, velocity, body.radius, 0xffffff, 0x800000)
                .is_some()
        {
            pulse.phase = 3;
            true
        } else {
            body.position = (origin + velocity).extend(pulse.direction[3]).to_array();
            pulse.distance += pulse.speed;
            ram.write(id + BODY, bytes_of(&body))?;
            false
        }
    };
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(u32::from(remove))
}

#[test]
fn wave_crosses_range_before_stopping_and_keeps_a_different_tail_on_contact() -> Result<()> {
    let mut collision = crate::collision::Stage::default();
    let mut ram = Memory(&mut [0; 1024]);
    let id = 32;
    let args = [id, 0, 0, 0];
    let effect = 320;
    let timer = effect + 304;
    for (distance, hit) in [(790., 0), (0., 1)] {
        let state = Pulse {
            direction: [1., 0., 0., 1.],
            speed: 30.,
            effect,
            distance,
            hit,
            ..Pulse::zeroed()
        };
        ram.write(id + PULSE, bytes_of(&state))?;
        ram.write(timer, bytes_of(&52i16))?;
        if hit == 0 {
            assert_eq!(step(&mut collision, &mut ram, args)?, 0);
            assert_eq!(ram.read::<Pulse>(id + PULSE)?.distance, 820.);
        }
        assert_eq!(step(&mut collision, &mut ram, args)?, 1);
        assert_eq!(ram.read::<i16>(timer)?, if hit == 0 { 0 } else { 52 });
        assert_eq!(step(&mut collision, &mut ram, args)?, 0);
        assert_eq!(ram.read::<i16>(timer)?, 0);
        assert_eq!(step(&mut collision, &mut ram, args)?, 2);
    }
    Ok(())
}
