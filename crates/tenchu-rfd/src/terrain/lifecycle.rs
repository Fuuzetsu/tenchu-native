//! Stage lifetime and per-actor scene queries. A pending area transfer
//! has its own shutdown tick, even if it finishes synchronously.
use crate::host::{Host, Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

const DISABLE: u32 = 0;
const RELEASE: u32 = 1;
const DRAIN: u32 = 2;
fn shutdown(active: i32, loading: i32, script_released: bool) -> u32 {
    if active == 1 {
        DISABLE
    } else if loading == 1 {
        DRAIN
    } else if script_released {
        RELEASE
    } else {
        DISABLE
    }
}

fn release(host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, ctx: u32) -> Result<u32> {
    let [
        stage,
        enabled,
        loading,
        scene,
        captions,
        meshes,
        stride,
        draw,
        step,
        groups,
    ] = ram.read::<[u32; 10]>(ctx)?;
    let active = ram.read(enabled)?;
    let released = host.request(ram, op::StoryReleased, [stage, scene, captions, 0])? != 0;
    let action = shutdown(active, loading as i32, released);
    if active == 1 {
        ram.write(enabled, &[0; 4])?;
    }
    if action != RELEASE {
        return Ok(action);
    }
    host.request(ram, op::ReleaseMaps, [0; 4])?;
    for i in (0..8).rev() {
        host.request(ram, op::CloseArea, [meshes + stride * i, 0, 0, 0])?;
        ram.write(draw + 4 * i, &[0; 4])?;
    }
    ram.write(step, &[0; 4])?;
    host.request(ram, op::ReleaseMaps, [1, 0, 0, 0])?;
    host.request(ram, op::ClearMaps, [0; 4])?;
    ram.write(groups, &[0; 4])?;
    host.request(ram, op::ReleaseCameras, [0; 4])?;
    Ok(RELEASE)
}

fn reset(host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, ctx: u32) -> Result<()> {
    let [
        active,
        reserve,
        flags,
        effects,
        bamboo,
        groups,
        first,
        second,
        volumes,
        last,
        entered,
        area,
        slots,
        buffers,
    ] = ram.read::<[u32; 14]>(ctx)?;
    for word in [active, reserve, flags, effects, bamboo, groups, volumes] {
        ram.write(word, &[0; 4])?;
    }
    for group in [first, second] {
        ram.write(group, &[0; 8])?;
    }
    for byte in [last, entered, area] {
        ram.write(byte, &[0])?;
    }
    for i in 0..8 {
        ram.write(slots + 8 * i + 4, bytes_of(&(buffers + 256 * i)))?;
    }
    host.request(ram, op::ClearMaps, [0; 4])?;
    host.request(ram, op::ClearCameras, [0; 4])?;
    Ok(())
}

fn lights(host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, actor: u32, ctx: u32) -> Result<()> {
    let [game, mission, active, stage] = ram.read::<[u32; 4]>(ctx)?;
    if game & 0x4000000 != 0 || mission & 1 != 0 {
        return Ok(());
    }
    let alternate = match host.terrain.scene.lighting {
        _ if active == 0 => 0,
        Some(29 | 30) => 1,
        Some(id) => host.request(
            ram,
            op::AlternateLight,
            [id, actor + 600, ram.read(actor + 1348)?, mission],
        )?,
        None => 0,
    };
    let model = actor + 160;
    let ambient = ram.read::<u16>(model + 382)?;
    if let Some((color, light)) =
        crate::lighting::select(stage as i32, alternate != 0, u32::from(ambient))
    {
        ram.write(model + 382, bytes_of(&color))?;
        ram.write(model + 356, bytes_of(&light))?;
    }
    Ok(())
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::ResetStage => reset(host, ram, a)?,
        op::ReleaseStage => return release(host, ram, a),
        op::UpdateActorLights => lights(host, ram, a, b)?,
        op::StageZone if host.terrain.scene.zone => {
            return host.request(ram, op::RevolvingZone, [a, b, c, 0]);
        }
        op::StageZone => {}
        op::StageFocus => {
            if d == 0 {
                host.terrain.scene.room = None;
                return Ok(0);
            }
            if a == 0 {
                return Ok(0);
            }
            let Some(room) = host.terrain.scene.room else {
                return Ok(0);
            };
            let point = ram.read::<[f32; 4]>(if b == 0 { c } else { b + 600 })?;
            ram.write(d, bytes_of(&point))?;
            return Ok(room + 1);
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[test]
fn an_active_stage_waits_one_tick_before_draining_even_a_completed_transfer() {
    assert_eq!(shutdown(1, 1, true), DISABLE);
    assert_eq!(shutdown(0, 1, true), DRAIN);
    assert_eq!(shutdown(0, 0, false), DISABLE);
    assert_eq!(shutdown(0, 0, true), RELEASE);
    assert_eq!(shutdown(2, -1, true), RELEASE);
}
