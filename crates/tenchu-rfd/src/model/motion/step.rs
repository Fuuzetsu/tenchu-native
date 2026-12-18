//! One animation tick, including the parent transform, hit slowdown,
//! the separate last-frame flag and publication of the origin.
use super::*;
use crate::{collision::Stage, host::op, terrain::Terrain};

pub(crate) fn reset(ram: &mut Memory<'_>, model: u32) -> Result<()> {
    let transform: Matrix = ram.read(model + 288)?;
    let joints = ram.read::<u32>(model + 40)?;
    for i in 0..u32::from(ram.read::<u16>(model + 362)?) {
        ram.write(
            joints + i * size_of::<Pose>() as u32 + 144,
            bytes_of(&transform),
        )?;
    }
    Ok(())
}

pub(crate) fn socket(
    ram: &Memory<'_>,
    parent: u32,
    joint: u32,
    [display, resources, mode]: [u32; 3],
    basis: Matrix,
) -> Result<Matrix> {
    if parent == 0 {
        return Ok(math::IDENTITY);
    }
    if mode == 0 {
        return attachment(ram, parent, joint, display, basis);
    }
    let Some((joint, world)) = socket_world(ram, parent, joint, display)? else {
        return Ok(math::IDENTITY);
    };
    match mode {
        1 => Ok(world),
        2 => {
            let id = u32::from(ram.read::<u16>(parent + 216)?);
            let parts = ram.read::<[i32; 3]>(resources + id * slots::SIZE + 16)?;
            let address = parts
                .into_iter()
                .find(|&p| p >= 0)
                .ok_or("Missing RFD attachment part")? as u32;
            let matrices = ram.read::<u32>(address + 0x14)?;
            Ok(math::multiply(ram.read(matrices + joint * 64)?, world))
        }
        _ => Ok(math::IDENTITY),
    }
}

pub(super) fn placement(ram: &Memory<'_>, model: u32, with_roll: bool) -> Result<Matrix> {
    let [pitch, yaw, roll] = ram.read::<[f32; 3]>(model + 128)?;
    let mut transform = math::multiply(
        math::multiply(math::IDENTITY, math::rotation_x(pitch)),
        math::rotation_y(yaw),
    );
    // rotateXYZ omits the last multiplication only for positive zero.
    if with_roll && roll.to_bits() != 0 {
        transform = math::multiply(transform, math::rotation_z(roll));
    }
    transform[3] = ram.read(model + 112)?;
    Ok(transform)
}

fn publish(ram: &mut Memory<'_>, model: u32, parent: u32, flags: u32) -> Result<()> {
    let origin: [f32; 4] = if parent == 0 && ram.read::<u16>(model + 362)? > 1 {
        ram.read(pose(ram, model, 1)? + 192)?
    } else {
        ram.read(model + 288 + 48)?
    };
    ram.write(model + 144, bytes_of(&origin))?;
    ram.write(model + 80, bytes_of(&(flags & !0x80)))
}

impl Scene {
    pub(super) fn advance(
        &self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        terrain: &Terrain,
        model: u32,
        rig: &Rig,
    ) -> Result<u32> {
        let mut flags = ram.read::<u32>(model + 80)?;
        let parent = ram.read::<u32>(model + 68)?;
        if flags & FIXED == 0 {
            let mut transform = placement(ram, model, false)?;
            if parent != 0 {
                let [mode, joint] = ram.read::<[u16; 2]>(model + 218)?.map(u32::from);
                let target = socket(
                    ram,
                    parent,
                    joint,
                    [self.display, self.resources, mode],
                    rig.tables.axes,
                )?;
                transform = math::multiply(transform, target);
            }
            ram.write(model + 288, bytes_of(&transform))?;
        }
        if flags & NO_MOTION != 0 {
            reset(ram, model)?;
            publish(ram, model, parent, flags)?;
            return Ok(0);
        }
        let mesh = ram.read::<u32>(model + 384)?;
        let mut speed = ram.read::<f32>(mesh + 0x18a4)?;
        if self.flags & 0x08000000 != 0 {
            speed *= 1.2;
        }
        let [slow, count] = ram.read::<[u16; 2]>(model + 360)?;
        if slow != 0 {
            speed *= SLOW
                .get(usize::from(slow))
                .ok_or("Invalid RFD motion rate")?;
            ram.write(model + 360, bytes_of(&(slow - 1)))?;
        }
        ram.write(mesh + 0x18a0, bytes_of(&speed))?;
        for i in 0..u32::from(count) {
            let at = pose(ram, model, i)?;
            let flags = ram.read::<u16>(at)? & !WORLD_READY;
            ram.write(at, bytes_of(&flags))?;
        }
        ram.write(mesh + 0x18aa, &[u8::from(flags & DISABLE == 0)])?;
        ram.write(mesh + 0x1892, &[u8::from(flags & HOLD == 0)])?;
        let dust = update(ram, stage, terrain, model, self, rig)? & !1;
        flags = ram.read(model + 80)?;
        let ended = ram.read::<u8>(mesh + 0x1891)? != 0;
        if !ended {
            flags &= !FINISHED;
            let frame = ram.read::<f32>(mesh + 0x189c)? * 2.;
            ram.write(model + 84, bytes_of(&frame))?;
            ram.write(model + 96, bytes_of(&(frame as i32)))?;
        }
        if flags & FINISHED != 0 && ram.read::<u8>(mesh + 0x1892)? == 0 {
            return Ok(dust | 1);
        }
        if ended {
            if flags & HOLD != 0 {
                flags |= FINISHED;
                let frame = ram.read::<f32>(model + 88)?;
                ram.write(model + 84, bytes_of(&frame))?;
                ram.write(model + 96, bytes_of(&(frame as i32)))?;
                let time = (f32::from(ram.read::<i16>(mesh + 0x18a8)?) - 1.) * 0.5;
                ram.write(mesh + 0x1892, &[0])?;
                ram.write(mesh + 0x189c, bytes_of(&time))?;
                ram.write(mesh + 0x1894, bytes_of(&(time as i32 as i16)))?;
            } else {
                ram.write(model + 84, &[0; 4])?;
                ram.write(model + 96, &[0; 4])?;
            }
        }
        publish(ram, model, parent, flags)?;
        Ok(dust | u32::from(ended))
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    rig: &Rig,
    service: u32,
    [model, scene, bank, index]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(scene)?;
    match service {
        op::PlayActor | op::PlayShared => {
            actor::play(
                ram,
                scene,
                rig,
                service == op::PlayShared,
                model,
                bank,
                index,
            )?;
            return Ok(0);
        }
        op::ActorPlayback => return actor::tick(ram, stage, terrain, &scene, rig, model, bank),
        _ => {}
    }
    if service == op::Pose {
        return update(ram, stage, terrain, model, &scene, rig);
    }
    if service != op::AdvanceModel && !scene.start(ram, service, model, bank, index, rig)? {
        return Ok(0);
    }
    let result = scene.advance(ram, stage, terrain, model, rig)?;
    if service == op::OffsetMotion && index != u32::MAX || service == op::BaseMotion && index == 0 {
        let transform: Matrix = ram.read(model + 288)?;
        ram.write(scene.bounds, bytes_of(&transform))?;
        let bounds = ram.read::<[[f32; 4]; 2]>(model + 224)?;
        ram.write(
            model + 256,
            bytes_of(&bounds.map(|v| math::transform(&transform, v))),
        )?;
    }
    Ok(result)
}
