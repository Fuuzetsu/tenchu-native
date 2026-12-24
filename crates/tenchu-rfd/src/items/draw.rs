//! The height cutoff is relative to the first eye even in split screen.
//! The cull flag only changes after the horizontal and area checks.
use super::world::*;
use crate::host::{Host, Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::Result;

pub(super) fn flash(ram: &mut Memory<'_>, item: u32, pal: bool) -> Result<()> {
    let mut elapsed = ram.read::<i16>(item + TIME)?.wrapping_add(1);
    let brightness = if elapsed % if pal { 150 } else { 180 } == 0 {
        elapsed = 0;
        255f32
    } else {
        128.
    };
    ram.write(item + TIME, bytes_of(&elapsed))?;
    ram.write(item + MODEL + 160, bytes_of(&[brightness; 3]))
}

pub(crate) fn view<S>(
    ram: &mut Memory<'_>,
    host: &Host<S>,
    op: u32,
    [item, eyes, activity, mode]: [u32; 4],
) -> Result<u32> {
    let flags = ram.read::<u32>(item + FLAGS)?;
    if op == op::DrawWorldItem && flags & CULLED != 0 {
        return Ok(0);
    }
    if op == op::FlashKey || (op == op::DrawWorldKey && ram.read::<i16>(item + CATEGORY)? == 10049)
    {
        flash(ram, item, mode & 4 != 0)?;
        if op == op::FlashKey {
            return Ok(0);
        }
    }
    let [primary, secondary] = ram.read::<[u32; 2]>(eyes)?;
    let position = if flags & ATTACHED != 0 {
        ram.read::<u32>(item + OWNER)? + POSITION
    } else {
        item + HEAD
    };
    let [x, y, z] = ram.read::<[f32; 3]>(position)?;
    let mut eye = ram.read::<[f32; 3]>(primary)?;
    let split = mode & 1 != 0;
    let (limit, height) = if split {
        (9000000., 2800.)
    } else if mode & 2 != 0 {
        (1000000., 700.)
    } else {
        (6250000., 1500.)
    };
    // Both alternate draws reuse the stored shadow even when this test fails.
    let shadow = if matches!(op, op::DrawWorldItem | op::DrawWorldKey) {
        2
    } else {
        0
    };
    let horizontal = |eye: [f32; 3]| {
        let dx = eye[0] - x;
        let dz = eye[2] - z;
        dx * dx + dz * dz
    };
    // Story rooms share the draw list. One camera must pass both tests.
    if host.story_room() {
        for actor in host.story_partners(ram)? {
            if (eye[1] - y).abs() <= height && horizontal(eye) < limit {
                break;
            }
            if let Some(camera) = crate::application::player_camera(ram, actor)? {
                let other = ram.read::<[f32; 3]>(camera)?;
                if (other[1] - y).abs() <= height {
                    eye = other;
                }
            }
        }
    }
    if (eye[1] - y).abs() > height {
        return Ok(shadow);
    }
    let mut distance = horizontal(eye);
    if split {
        let other = horizontal(ram.read(secondary)?);
        if distance > other {
            distance = other;
        }
    }
    let active =
        host.region_query(ram, op::ActiveArea, [position, item + LAYER, activity, 0])? != 0;
    let visible = active && limit > distance;
    let flags = if visible {
        flags & !CULLED
    } else {
        flags | CULLED
    };
    ram.write(item + FLAGS, bytes_of(&flags))?;
    Ok(shadow | u32::from(visible))
}

pub(crate) fn orient(ram: &mut Memory<'_>, item: u32, dart: bool) -> Result<()> {
    use crate::math::{IDENTITY, multiply, rotation_x, rotation_y, rotation_z};
    let [pitch, yaw, roll] = ram.read::<[f32; 3]>(item + ROTATION)?;
    let mut transform = IDENTITY;
    if !dart {
        transform = multiply(transform, rotation_y(ram.read(item + 52)?));
        transform = multiply(transform, rotation_x(pitch));
        transform = multiply(transform, rotation_z(roll));
    }
    transform = multiply(transform, rotation_y(yaw));
    let mut shift = IDENTITY;
    shift[3][..3].copy_from_slice(&ram.read::<[f32; 3]>(item + HEAD)?);
    ram.write(item + MODEL + 288, bytes_of(&multiply(transform, shift)))?;
    crate::model::motion::step::reset(ram, item + MODEL)
}
