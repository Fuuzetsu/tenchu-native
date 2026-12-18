//! Normal throws sight from the eye while pinwheels trace from the camera
//! target. Only the latter stops at a surface along the way.
use super::world::*;
use crate::{
    collision::Stage,
    host::{Memory, op},
    terrain::{Terrain, normalize},
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::Result;

pub(super) fn heading(yaw: f32) -> Vec3 {
    normalize(Vec3::new(-yaw.sin() * 2., 0., -yaw.cos() * 2.))
}

pub(crate) fn camera(ram: &Memory<'_>, owner: u32) -> Result<([f32; 4], [f32; 4])> {
    let slot = ram.read::<u32>(owner + 936)?;
    let camera = ram.read::<u32>(slot)?;
    Ok((ram.read(camera)?, ram.read(camera + 64)?))
}

pub(super) fn thrown(ram: &Memory<'_>, item: u32, yaw: f32) -> Result<Vec3> {
    let owner = ram.read::<u32>(item + OWNER)?;
    if owner == 0
        || ram.read::<u8>(owner + 915)? > 1
        || ram.read::<u32>(owner + 824)? & 0x2000 == 0
        || ram.read::<i8>(item + MODE)? != 0
    {
        return Ok(heading(yaw));
    }
    let (eye, target) = camera(ram, owner)?;
    let eye = Vec3::from_slice(&eye);
    let goal = normalize(Vec3::from_slice(&target) - eye) * 2000. + eye;
    Ok(normalize(
        goal - Vec3::from_array(ram.read(item + POSITION)?),
    ))
}

fn trace(
    ram: &Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    item: u32,
    mut range: f32,
    spacing: f32,
) -> Result<(Option<[f32; 4]>, bool)> {
    if spacing <= 0. {
        return Err("Invalid RFD aiming grid spacing".into());
    }
    let (eye, target) = camera(ram, ram.read(item + OWNER)?)?;
    let origin = Vec3::from_slice(&target);
    let step = normalize(origin - Vec3::from_slice(&eye)) * spacing;
    let mut delta = Vec3::ZERO;
    let mut found = false;
    let mut target_point = None;
    if range > 0. {
        let end = loop {
            delta += step;
            let point = origin + delta;
            range -= spacing;
            if point.y >= terrain.height(point, false).0 {
                found = true;
                break point;
            }
            if range <= 0. {
                break point;
            }
        };
        let w = target[3] + (target[3] - eye[3]);
        target_point = Some(end.extend(w).to_array());
    }
    if let Some(hit) = stage.surface_line(origin, delta, 0x60000, false) {
        target_point = Some(
            hit.point
                .extend(target_point.map_or(0., |point| point[3]))
                .to_array(),
        );
        found = true;
    }
    Ok((target_point, found))
}

pub(super) fn locked(ram: &Memory<'_>, player: u8, bindings: u32) -> Result<bool> {
    if player > 1 {
        return Ok(false);
    }
    let view = ram.read::<u32>(bindings + u32::from(player) * 4)?;
    Ok(view != 0 && ram.read::<u16>(view + 40)? & 2 != 0)
}

pub(super) fn sight(
    ram: &Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    item: u32,
    range: f32,
    spacing: f32,
) -> Result<[f32; 4]> {
    let (point, _) = trace(ram, stage, terrain, item, range, spacing)?;
    point.ok_or_else(|| "Missing RFD item aim point".into())
}

pub(super) fn power(ram: &Memory<'_>, owner: u32) -> Result<f32> {
    Ok(if owner != 0 && ram.read::<u8>(owner + 914)? & 0x40 != 0 {
        1.5
    } else {
        1.
    })
}

fn pinwheel(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    item: u32,
    out: u32,
    yaw: f32,
    context: u32,
) -> Result<Vec3> {
    let owner = ram.read::<u32>(item + OWNER)?;
    let player = ram.read::<u8>(owner + 915)?;
    let [bindings, spacing] = ram.read::<[u32; 2]>(context)?;
    if locked(ram, player, bindings)? {
        let point = sight(ram, stage, terrain, item, 1000., f32::from_bits(spacing))?;
        ram.write(out, bytes_of(&point))?;
        return Ok(normalize(
            Vec3::from_slice(&point) - Vec3::from_array(ram.read(item + POSITION)?),
        ));
    }
    Ok(heading(yaw))
}

pub(super) fn turn(ram: &mut Memory<'_>, item: u32, direction: u32) -> Result<f32> {
    let v = Vec3::from_array(ram.read(direction)?);
    if v.x == 0. && v.z == 0. {
        return Ok(0.);
    }
    let n = Vec3::from_array(ram.read(item + SURFACE_NORMAL)?);
    let alpha = n.dot(Vec3::new(-v.x, 0., -v.z));
    let turned = normalize(n * alpha + v * (1. - alpha));
    ram.write(direction, bytes_of(&turned.to_array()))?;
    Ok(alpha)
}

pub(super) fn trace_step(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    item: u32,
    out: u32,
    delta: [f32; 4],
    index: u32,
) -> Result<u32> {
    let position = ram.read::<[f32; 4]>(item + POSITION)?;
    let origin = Vec3::from_slice(&position);
    let step = Vec3::from_slice(&delta);
    let radius = ram.read::<f32>(item + 64)?;
    for hit in stage.wall_contacts(origin, step, radius, 0x60000, false) {
        if let Some(id) = hit.index {
            ram.write(index, bytes_of(&id))?;
        } else if hit.distance >= radius {
            continue;
        }
        ram.write(out, bytes_of(&hit.point.extend(position[3]).to_array()))?;
        return Ok(1);
    }
    // A ground crossing keeps the item at its start, unlike a face hit.
    let next = origin + step;
    let hit = next.y >= terrain.height(next, false).0;
    let p = if hit {
        origin.extend(1.)
    } else {
        // addPosition copies the displacement's fourth component.
        next.extend(delta[3])
    };
    ram.write(out, bytes_of(&p.to_array()))?;
    Ok(hit.into())
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    op: u32,
    [item, out, value, extra]: [u32; 4],
) -> Result<u32> {
    let angle = f32::from_bits(value);
    let direction = match op {
        op::ItemHeading => heading(angle),
        op::ThrownHeading => thrown(ram, item, angle)?,
        op::TraceItemAim => {
            let (point, found) = trace(ram, stage, terrain, item, angle, f32::from_bits(extra))?;
            if let Some(point) = point {
                let len = if angle > 0. { 16 } else { 12 };
                ram.write(out, &bytes_of(&point)[..len])?;
            }
            return Ok(found.into());
        }
        op::PinwheelHeading => pinwheel(ram, stage, terrain, item, out, angle, extra)?,
        op::TurnItem => return Ok(turn(ram, item, out)?.to_bits()),
        op::TraceItemStep => {
            return trace_step(ram, stage, terrain, item, out, ram.read(value)?, extra);
        }
        op::ItemPower => return Ok(power(ram, item)?.to_bits()),
        op::ItemPulse => return Ok(pulse(item as i32).sin().to_bits()),
        _ => unreachable!(),
    };
    ram.write(out, bytes_of(&direction.extend(0.).to_array()))?;
    Ok(0)
}
