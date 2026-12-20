use super::{Burst, Cloud, Drift, blade};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
};
use glam::Vec3;
use tenchu_assets::Result;

pub(super) fn spawn<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    cloud: Cloud,
    label: [u8; 4],
    size: u32,
) -> Result<u32> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepDust),
            alternate: callback(op::DrawDust),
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
    [point, stage, flags, _]: [u32; 4],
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
    let id = spawn(host, ram, cloud, label, 444)?;
    ram.write(point + 12, bytemuck::bytes_of(&1f32))?;
    Ok(id)
}

pub(crate) fn colored<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    origin: Vec3,
    color: u32,
) -> Result<u32> {
    let cloud = Cloud::Colored(Box::new(Burst::new(origin, color)));
    spawn(host, ram, cloud, *b"SDus", 1584)
}

pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &crate::effects::story::Scene,
    advance: bool,
) -> Result<()> {
    let Some(cloud) = host.dust.clouds.get_mut(&id) else {
        return Tasks::destroy(ram, id);
    };
    let ending = scene.end;
    let frame = scene.frame;
    let mut view = frame.view(ram, 0)?;
    let rng = &mut host.rng;
    match cloud {
        Cloud::Ground(drift) => {
            if advance && (ending || drift.life == 0) {
                host.dust.clouds.remove(&id);
                return Tasks::destroy(ram, id);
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
                    return Tasks::destroy(ram, id);
                };
                if ending || drift.life == 0 || !blade.active[*slot] {
                    blade.active[*slot] = false;
                    host.dust.clouds.remove(&id);
                    return Tasks::destroy(ram, id);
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
                    return Tasks::destroy(ram, id);
                }
                burst.advance(rng);
            }
            burst.draw(&mut view);
        }
    }
    frame.append(ram, &view)?;
    Ok(())
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    match op {
        op::StartDust => start(host, ram, args),
        op::StartTintedDust => colored(host, ram, ram.read(args[0])?, args[1]),
        op::StartBladeDust | op::StartBladeSpray => {
            blade::start(host, ram, op == op::StartBladeSpray, args)
        }
        op::StepBladeDust => blade::step(host, ram, args),
        _ => unreachable!(),
    }
}
