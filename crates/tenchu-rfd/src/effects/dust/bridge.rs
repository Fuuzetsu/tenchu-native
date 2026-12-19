use super::{Burst, Cloud, Drift, blade};
use crate::{
    effects::Frame,
    host::{Host, Memory, op},
    tasks::Spec,
};
use glam::Vec3;
use tenchu_assets::Result;

pub(super) fn spawn<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    callbacks: u32,
    cloud: Cloud,
    label: [u8; 4],
    size: u32,
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 23000,
            group: 17,
            size,
            label,
        },
    )?;
    host.dust.clouds.insert(id, cloud);
    Ok(id)
}

fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [point, stage, callbacks, flags]: [u32; 4],
) -> Result<u32> {
    if flags & 2 != 0 {
        return Ok(0);
    }
    let origin = Vec3::from_array(ram.read(point)?);
    if host
        .terrain
        .water_at(stage, origin, &host.files.regions.shallows)
        .0
        != 0
    {
        return Ok(0);
    }
    let label = if flags & 1 != 0 {
        if stage == 1 {
            return Ok(0);
        }
        *b"GDst"
    } else {
        if !matches!(stage, 2 | 3 | 5..=9 | 30) {
            return Ok(0);
        }
        *b"GDus"
    };
    let cloud = Cloud::Ground(Drift::new(origin, 40));
    let id = spawn(host, ram, callbacks, cloud, label, 444)?;
    ram.write(point + 12, bytemuck::bytes_of(&1f32))?;
    Ok(id)
}

fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, frame, flags, _]: [u32; 4],
) -> Result<u32> {
    let Some(cloud) = host.dust.clouds.get_mut(&id) else {
        return Ok(1);
    };
    let advance = flags & 1 != 0;
    let ending = flags & 2 != 0;
    let frame: Frame = ram.read(frame)?;
    let mut view = frame.view(ram, 0)?;
    let rng = &mut host.rng;
    match cloud {
        Cloud::Ground(drift) => {
            if advance && (ending || drift.life == 0) {
                host.dust.clouds.remove(&id);
                return Ok(1);
            }
            let draw = drift.scattered;
            if advance {
                drift.advance(rng, None);
            }
            if draw {
                drift.draw(&mut view, false);
            }
        }
        Cloud::Weapon {
            drift,
            owner,
            slot,
            velocity,
        } => {
            let draw = drift.scattered;
            if advance {
                let Some(blade) = host.dust.blades.get_mut(owner) else {
                    host.dust.clouds.remove(&id);
                    return Ok(1);
                };
                if ending || drift.life == 0 || !blade.active[*slot] {
                    blade.active[*slot] = false;
                    host.dust.clouds.remove(&id);
                    return Ok(1);
                }
                drift.advance(rng, Some((blade, *velocity)));
            }
            if draw {
                drift.draw(&mut view, true);
            }
        }
        Cloud::Colored(burst) => {
            if advance {
                if ending || burst.life == 0 {
                    host.dust.clouds.remove(&id);
                    return Ok(1);
                }
                burst.advance(rng);
            }
            burst.draw(&mut view);
        }
    }
    frame.append(ram, &view)?;
    Ok(0)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    match op {
        op::StartDust => start(host, ram, args),
        op::StartTintedDust => {
            let [point, color, callbacks, _] = args;
            let origin = Vec3::from_array(ram.read(point)?);
            let cloud = Cloud::Colored(Box::new(Burst::new(origin, color)));
            spawn(host, ram, callbacks, cloud, *b"SDus", 1584)
        }
        op::StepDust => step(host, ram, args),
        op::StartBladeDust | op::StartBladeSpray => {
            blade::start(host, ram, op == op::StartBladeSpray, args)
        }
        op::StepBladeDust => blade::step(host, ram, args),
        _ => unreachable!(),
    }
}
