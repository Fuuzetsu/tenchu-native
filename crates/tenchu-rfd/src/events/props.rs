//! Scene props share models with the level. Attached props wait for an
//! activation marker. Placed props instead follow the owner's slot.
use crate::{
    campaign::process::bits,
    host::{Host, Memory, op},
    lighting::bank::Light,
    math,
    model::{motion::step, submit},
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Models {
    flags: u32,
    display: u32,
    resources: u32,
    bounds: u32,
    cloth: u32,
    device: u32,
    files: u32,
    retire: u32,
    equipped: u32,
    attached: u32,
    actor: u32,
    scene: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Prop {
    phase: u16,
    state: u16,
    joint: u32,
    file: u32,
    index: u32,
    effect: u32,
    owner: u32,
    placement: [f32; 4],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Lamp {
    phase: u16,
    state: u16,
    joint: u32,
    index: u32,
    actor: u32,
    offset: [f32; 4],
    color: [f32; 3],
    radius: f32,
}

fn light(host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, s: Models, task: u32) -> Result<()> {
    let lamp: Lamp = ram.read(task + 32)?;
    let index = lamp.index as usize;
    if lamp.state == 2 || s.flags & 1 == 0 {
        host.lights.enable(index, false);
        return Tasks::destroy(ram, task);
    }
    if lamp.state == 0 {
        return Ok(());
    }
    // The original reads a joint number but always follows joint 5.
    let joint = step::socket(
        ram,
        lamp.actor + 160,
        5,
        [s.display, s.resources, 0],
        host.files.rig.tables.axes,
    )?;
    let mut shift = math::IDENTITY;
    shift[3] = lamp.offset;
    let matrix = math::multiply(shift, joint);
    let [x, y, z, _] = math::transform(&matrix, [0., 0., 0., 1.]);
    host.lights.set(
        index,
        Light::new([x, y, z], lamp.color, lamp.radius, true, 0),
    );
    Ok(())
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [task, address, pass, _]: [u32; 4],
) -> Result<u32> {
    let s: Models = ram.read(address)?;
    if operation == op::PropLight {
        light(host, ram, s, task)?;
        return Ok(0);
    }
    let mut p: Prop = ram.read(task + 32)?;
    let model = task + 72;
    if operation == op::ReleaseSceneProp {
        if p.phase == 0 {
            host.request(ram, op::DropAppearance, [model, s.cloth, 0, 0])?;
            ram.write(task + 32, bytes_of(&1u16))?;
        } else {
            Tasks::destroy(ram, task)?;
        }
        return Ok(0);
    }
    let equipped = operation == op::EquippedProp;
    let attached = matches!(operation, op::AttachedProp | op::LayeredProp);
    if pass == 2 {
        if !equipped {
            submit::update_bounds(ram, model, s.bounds)?;
        }
        let mode = match operation {
            op::EquippedProp => 2,
            op::LayeredProp => 0x7000,
            _ => 0x800,
        };
        return Ok((mode << 8) | 3);
    }
    if p.phase == 0 {
        if pass == 0 {
            if p.file >= 543 {
                return Err("Invalid RFD prop model".into());
            }
            let path = ram.read(s.files + p.file * 4)?;
            let mode = u32::from(!equipped && p.effect == 0);
            host.request(ram, op::InitFileProp, [model, s.device, path, mode])?;
            if !attached {
                bits(ram, model + 76, 0, 2)?;
            }
            if equipped || attached {
                return Ok(1);
            }
        }
        let alternate = if equipped || attached {
            submit::attach(ram, model, p.owner + 160, p.joint as u16, 0)?;
            if equipped { s.equipped } else { s.attached }
        } else {
            ram.write(model + 112, bytemuck::cast_slice(&p.placement[..3]))?;
            ram.write(model + 132, bytes_of(&p.placement[3]))?;
            match operation {
                op::ActorProp => s.actor,
                op::SceneProp => s.scene,
                _ => unreachable!(),
            }
        };
        ram.write(task + 4, bytes_of(&alternate))?;
        p.phase = 1;
        ram.write(task + 32, bytes_of(&p.phase))?;
    }
    let state = if equipped || attached {
        p.state
    } else {
        let base = if operation == op::ActorProp {
            1916
        } else {
            124
        };
        u16::from(ram.read::<u8>(p.owner + base + p.index)?)
    };
    if s.flags & 1 == 0 || state == 2 {
        ram.write(task + 32, &[0; 2])?;
        ram.write(task, bytes_of(&[s.retire, 0]))?;
        return Ok(0);
    }
    if equipped {
        let source = p.owner + 160;
        let nearest: [u16; 4] = ram.read(source + 352)?;
        let ambient: u16 = ram.read(source + 382)?;
        ram.write(model + 352, bytes_of(&nearest))?;
        ram.write(model + 382, bytes_of(&ambient))?;
    } else if state == 0 && (!attached || p.phase == 1) {
        return Ok(0);
    } else if attached && p.phase == 1 {
        ram.write(task + 32, bytes_of(&2u16))?;
    }
    Ok(2)
}
