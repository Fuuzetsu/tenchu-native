use super::*;
use std::mem::offset_of;

const COCOON: u32 = op::StepCocoon;
const EYE: u32 = op::StepEyeFlare;
const PULSE: u32 = op::StepSpherePulse;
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

pub(crate) fn cocoon<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    schedule(host, ram, COCOON, [0.; 4])
}
pub(crate) fn pulse<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    schedule(host, ram, PULSE, [0.; 4])
}
pub(crate) fn eye<S>(host: &mut Host<S>, ram: &mut Memory<'_>, position: Vector) -> Result<()> {
    schedule(host, ram, EYE, position)
}
fn schedule<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    kind: u32,
    position: Vector,
) -> Result<()> {
    let source = host.cut_sphere;
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    let (size, label) = match kind {
        COCOON if source == 0 => return Ok(()),
        COCOON => (4, *b"PwCo"),
        EYE => (size_of::<Eye>() as u32, *b"EyeF"),
        PULSE => (size_of::<Pulse>() as u32, *b"Puls"),
        _ => unreachable!(),
    };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(kind),
            alternate: 0,
            group: 17,
            priority: 23000,
            size: HEADER + size,
            label,
        },
    )?;
    match kind {
        COCOON => {
            ram.write(id + HEADER, bytes_of(&[70i16, cut]))?;
            let alpha = ram.read::<u8>(source + ALPHA)?;
            ram.write(source + ALPHA, &[alpha.wrapping_sub(20)])?;
        }
        EYE => {
            let flare = Eye {
                position,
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
    Ok(())
}

pub(in crate::effects) fn step<S>(
    host: &Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &crate::effects::story::Scene,
    kind: u32,
) -> Result<()> {
    let sphere = host.cut_sphere;
    let finished = |cut: i16| scene.end || !scene.running || cut != scene.cut;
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
                return Ok(());
            }
            match flare.phase {
                0 if flare.strength < 1. => flare.strength += 0.02,
                0 => flare.phase = 1,
                1 if flare.strength > 0.05 => flare.strength -= 0.05,
                _ => {}
            }
            ram.write(data, bytes_of(&flare))?;
            scene
                .frame
                .project_flare(ram, &host.files.flares, 0x80000008, flare.strength, data)?;
            return ram.write(host.cues.roles.view, bytes_of(&scene.frame.split));
        }
        PULSE => {
            let mut pulse: Pulse = ram.read(data)?;
            if finished(pulse.cut) {
                Tasks::destroy(ram, id)?;
                return Ok(());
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
    Ok(())
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let center = if ram.read::<i16>(host.layout.stage)? == 6 {
        [420., -500., -74., 1.]
    } else {
        [1500., -1548., 0., 1.]
    };
    host.cut_sphere = create(
        host,
        ram,
        0,
        Light {
            center,
            radius: 336.,
            rgba: 0x40000080,
            variant: 60,
        },
    )?;
    Ok(())
}
pub(in crate::effects) fn red(ram: &mut Memory<'_>, sphere: u32) -> Result<()> {
    if sphere != 0 {
        ram.write(
            sphere + HEADER + offset_of!(Sphere, color) as u32,
            bytes_of(&0x800000u32),
        )?;
    }
    Ok(())
}
