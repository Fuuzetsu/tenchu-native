//! The spray and the damaging body have independent lifetimes. A
//! collision removes the body immediately, then retires its task later.
use super::*;
use std::f32::consts::FRAC_PI_2;

pub(super) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [actor, display, resources, _]: [u32; 4],
) -> Result<u32> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepBloodPulse),
            alternate: 0,
            priority: 9300,
            group: 16,
            label: *b"BLBT",
            size: PULSE + size_of::<Pulse>() as u32,
        },
    )?;
    let mut body: Record = ram.read(id + BODY)?;
    body.init(100., -10., 13000);
    body.rotation = ram.read(actor + MODEL_ROTATION)?;
    body.position = model::joint_point(ram, actor + MODEL, 1)?;
    let mut matrix = model::motion::step::socket(
        ram,
        actor + MODEL,
        9,
        [display, resources, 1],
        host.files.rig.tables.axes,
    )?;
    matrix[3] = math::IDENTITY[3];
    let rotated = math::multiply(matrix, math::rotation_y(-FRAC_PI_2));
    let delta = math::transform(&rotated, [0., 0., 300., 1.]);
    for (value, step) in body.position[..3].iter_mut().zip(delta) {
        *value += step;
    }
    body.position[3] = delta[3];
    body.attack(Attack::sphere(5., 100., -10., 0x800000));
    body.serial = host.actors.serial();
    let pulse = Pulse {
        owner: actor,
        speed: 0.,
        phase: 0,
        distance: 0.,
        hit: 0,
        timer: 0,
        ..ram.read(id + PULSE)?
    };
    ram.write(id + BODY, bytes_of(&body))?;
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(id)
}

pub(super) fn step(ram: &mut Memory<'_>, [id, ending, pal, _]: [u32; 4]) -> Result<u32> {
    let mut pulse: Pulse = ram.read(id + PULSE)?;
    if ending != 0 || pulse.phase >= 4 {
        return Ok(2);
    }
    if pulse.phase == 0 {
        pulse.phase = 1;
    }
    let remove = match pulse.phase {
        1 => {
            let elapsed = pulse.timer;
            pulse.timer = pulse.timer.wrapping_add(1);
            if elapsed >= if pal != 0 { 8 } else { 10 } || pulse.hit != 0 {
                pulse.phase = 3;
                true
            } else {
                false
            }
        }
        2 | 3 => {
            pulse.phase += 1;
            pulse.phase == 3
        }
        _ => false,
    };
    ram.write(id + PULSE, bytes_of(&pulse))?;
    Ok(u32::from(remove))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_expires_before_the_pulse_task_is_reclaimed() -> Result<()> {
        let mut ram = Memory(&mut [0; 512]);
        for (pal, active, hit) in [(0, 10, 0), (1, 8, 0), (1, 1, 1), (0, 0, 1)] {
            let id = 64;
            ram.write(id + PULSE, bytes_of(&Pulse::zeroed()))?;
            let args = [id, 0, pal, 0];
            for _ in 0..active {
                assert_eq!(step(&mut ram, args)?, 0);
            }
            let mut state: Pulse = ram.read(id + PULSE)?;
            state.hit = hit;
            ram.write(id + PULSE, bytes_of(&state))?;
            assert_eq!(step(&mut ram, args)?, 1);
            assert_eq!(step(&mut ram, args)?, 0);
            assert_eq!(step(&mut ram, args)?, 2);
        }
        Ok(())
    }
}
