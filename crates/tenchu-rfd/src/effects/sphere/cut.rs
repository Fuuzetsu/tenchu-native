use super::*;
use std::mem::offset_of;

const COCOON: u32 = 0;
const EYE: u32 = 1;
const PULSE: u32 = 2;
const ALPHA: u32 = HEADER + offset_of!(Sphere, alpha) as u32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Pulse {
    rise: u8,
    gap: u8,
    fall: i16,
    delay: i16,
    phase: i16,
    cut: i16,
    tail: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Eye {
    position: Vector,
    strength: f32,
    cut: i16,
    phase: i16,
}

fn schedule<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [kind, callback, cut, source]: [u32; 4],
) -> Result<u32> {
    let (size, label) = match kind {
        COCOON if source == 0 => return Ok(0),
        COCOON => (4, *b"PwCo"),
        EYE => (size_of::<Eye>() as u32, *b"EyeF"),
        PULSE => (size_of::<Pulse>() as u32, *b"Puls"),
        _ => unreachable!(),
    };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate: 0,
            group: 17,
            priority: 23000,
            size: HEADER + size,
            label,
        },
    )?;
    let cut = cut as i16;
    match kind {
        COCOON => {
            ram.write(id + HEADER, bytes_of(&[70i16, cut]))?;
            let alpha = ram.read::<u8>(source + ALPHA)?;
            ram.write(source + ALPHA, &[alpha.wrapping_sub(20)])?;
        }
        EYE => {
            let flare = Eye {
                position: ram.read(source)?,
                cut,
                ..Eye::zeroed()
            };
            ram.write(id + HEADER, bytes_of(&flare))?;
        }
        PULSE => ram.write(
            id + HEADER,
            bytes_of(&Pulse {
                fall: 15,
                cut,
                ..Pulse::zeroed()
            }),
        )?,
        _ => unreachable!(),
    }
    Ok(id)
}

fn step<S>(
    host: &Host<S>,
    ram: &mut Memory<'_>,
    [id, kind, scene, frame]: [u32; 4],
) -> Result<u32> {
    let [sphere, current, end] = ram.read::<[u32; 3]>(scene)?;
    let finished = |cut: i16| end != 0 || cut != current as i16;
    let data = id + HEADER;
    match kind {
        COCOON => {
            let [time, cut] = ram.read::<[i16; 2]>(data)?;
            let alpha = ram.read::<u8>(sphere + ALPHA)?;
            if finished(cut) {
                ram.write(sphere + ALPHA, &[alpha.wrapping_sub(50)])?;
                Tasks::destroy(ram, id)?;
            } else if time != 0 {
                ram.write(data, bytes_of(&(time - 1)))?;
                ram.write(sphere + ALPHA, &[alpha.wrapping_add(1)])?;
            }
        }
        EYE => {
            let mut flare: Eye = ram.read(data)?;
            if finished(flare.cut) {
                Tasks::destroy(ram, id)?;
                return Ok(0);
            }
            match flare.phase {
                0 if flare.strength < 1. => flare.strength += 0.02,
                0 => flare.phase = 1,
                1 if flare.strength > 0.05 => flare.strength -= 0.05,
                _ => {}
            }
            ram.write(data, bytes_of(&flare))?;
            Frame::flare(
                ram,
                &host.files.flares,
                [frame, 0x80000008, flare.strength.to_bits(), data],
            )?;
            return Ok(1);
        }
        PULSE => {
            let mut pulse: Pulse = ram.read(data)?;
            if finished(pulse.cut) {
                Tasks::destroy(ram, id)?;
                return Ok(0);
            }
            match pulse.phase {
                0 if pulse.delay != 0 => pulse.delay -= 1,
                0 => {
                    pulse.rise = 0;
                    pulse.fall = 40;
                    pulse.phase = 1;
                }
                1 => {
                    pulse.rise = if i16::from(pulse.rise) < pulse.fall {
                        pulse.rise + 1
                    } else {
                        pulse.fall as u8
                    };
                    ram.write(sphere + ALPHA, &[pulse.rise + 48])?;
                    if pulse.fall != 0 {
                        pulse.fall -= 1;
                    } else {
                        pulse.delay = 10;
                        pulse.phase = 0;
                    }
                }
                _ => {}
            }
            ram.write(data, bytes_of(&pulse))?;
        }
        _ => unreachable!(),
    }
    Ok(0)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    match op {
        op::CutSphere => {
            let center = if args[0] == 6 {
                [420., -500., -74., 1.]
            } else {
                [1500., -1548., 0., 1.]
            };
            create(
                host,
                ram,
                0,
                Light {
                    center,
                    callbacks: ram.read(args[1])?,
                    radius: 336.,
                    rgba: 0x40000080,
                    variant: 60,
                },
            )
        }
        op::SceneLight => schedule(host, ram, args),
        op::StepSceneLight => step(host, ram, args),
        _ => unreachable!(),
    }
}
