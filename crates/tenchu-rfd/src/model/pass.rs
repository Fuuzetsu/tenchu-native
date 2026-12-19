//! Character color, stencil and screen-capture passes share the palette.
//! Each pass restores only the nine render states saved by the model code.
mod group;
use super::*;
use crate::{
    graphics::{Device, Graphics},
    host::{Host, op},
    lighting::model::Model as Lights,
    model::skin::{Palette, transpose},
};

const CLOCKWISE: u32 = 0x900;
const COUNTERCLOCKWISE: u32 = 0x901;
const SAVED: [usize; 9] = [143, 64, 60, 61, 59, 62, 63, 147, 102];

fn light_constants(
    ram: &mut Memory<'_>,
    state: &mut Device,
    world: Matrix,
    lights: &Lights,
    scratch: u32,
    legacy: bool,
) -> Result<()> {
    let [view, projection, ..] = state.transforms;
    let mut previous = view;
    if legacy {
        previous = transpose(math::multiply(math::multiply(world, view), projection));
        state.constants[..4].copy_from_slice(&previous);
    }
    let inverse = math::inverse(&world).unwrap_or(previous);
    ram.write(scratch, bytes_of(&inverse))?;
    let [x, y, z, _] = view[3];
    let mut eye = math::transform(&inverse, [x, y, z, 1.]);
    eye[3] = lights.specular;
    state.constants[4] = [0., 0.5, 1., 1.];
    state.constants[5] = lights.ambient;
    state.constants[6] = eye;
    for i in 0..3 {
        state.constants[7 + 2 * i] = lights.colors[i];
        state.constants[8 + 2 * i] = lights.positions[i];
    }
    Ok(())
}

fn mesh<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    state: &mut Device,
    model: u32,
    scratch: u32,
    scene: u32,
) -> Result<()> {
    let [address, mode] = ram.read::<[u32; 2]>(scene)?;
    let mut lights: Lights = ram.read(address)?;
    let [blend, depth] = ram.read::<[i8; 2]>(model + 0x90)?;
    state.render[143] = 1;
    state.render[64] = 1;
    state.render[60] = 1;
    state.render[59] = 0;
    state.render[147] = COUNTERCLOCKWISE;
    state.render[102] = 0;
    if ram.read::<u8>(model + 0x60)? != 0 {
        state.render[61] = 127;
    }
    if blend == 1 {
        state.render[59] = 1;
        state.render[62] = 1;
        state.render[63] = 1;
    } else if lights.ambient[3] < 1. || blend == 2 {
        if blend == 2 {
            lights.ambient[3] = 0.5;
        }
        state.render[59] = 1;
        state.render[62] = 0x302;
        state.render[63] = 0x303;
    }
    let world: Matrix = ram.read(model + 16)?;
    let level = group::detail(ram, model, world, state.transforms[0], scratch)?;
    let shader = if level >= 2 && ram.read::<u8>(model + 0x68)? == 0 {
        0x1000
    } else if ram.read::<u8>(model + 0x5e)? != 0 {
        0x1004
    } else {
        0x1001
    };
    host.graphics.palette = Palette::upload(ram, model, state, scratch)?;

    let mut light_world = world;
    for (coord, root) in light_world[3]
        .iter_mut()
        .zip(ram.read::<[f32; 3]>(model + 0x18b0)?)
    {
        *coord += root;
    }
    lights.transform(
        &host.lights,
        mode,
        &math::inverse(&light_world).unwrap_or_default(),
    );
    ram.write(address, bytes_of(&lights))?;
    light_constants(ram, state, world, &lights, scratch, false)?;
    state.constants[16] = [27., 30., 0., 0.];

    if state.render[59] != 0 || depth != 0 {
        state.render[66] = 0x1d00;
        state.render[67] = 0;
        group::color(&mut host.graphics, ram, state, model, shader, level, true)?;
        state.render[66] = 0x1d01;
        state.render[67] = 0x01010101;
        state.render[64] = 0;
    }
    group::color(&mut host.graphics, ram, state, model, shader, level, false)
}

fn shadow<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    state: &mut Device,
    model: u32,
    scratch: u32,
    scene: u32,
) -> Result<()> {
    if ram.read::<i8>(model + 0x66)? != 0 {
        return Ok(());
    }
    let [address, out] = ram.read::<[u32; 2]>(scene)?;
    let lights: Lights = ram.read(address)?;
    let world: Matrix = ram.read(model + 16)?;
    let direction = host.lights.shadow(
        host.lamps.count,
        Vec3::from_slice(&world[3]),
        lights.radius_scale,
        math::inverse(&world).unwrap_or_default(),
    );
    ram.write(out, bytes_of(&direction.to_array()))?;
    if ram.read::<f32>(model + 0x50)? < 100. {
        return Ok(());
    }
    host.graphics.palette = Palette::upload(ram, model, state, scratch)?;
    state.constants[4] = [0., 0.5, 1., 400.];
    state.constants[5] = ram.read(out)?;
    state.constants[6] = [0.; 4];
    group::shadow(&mut host.graphics, ram, state, model)
}

fn camouflage(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    state: &mut Device,
    model: u32,
    scratch: u32,
    scene: u32,
) -> Result<()> {
    let [texture, width, height] = ram.read::<[u32; 3]>(scene)?;
    state.render[143] = 1;
    state.render[64] = 1;
    state.render[59] = 0;
    state.render[60] = 0;
    state.render[62] = 0x302;
    state.render[63] = 0x303;
    state.render[147] = 0;
    state.render[102] = 0;
    state.stage[0][..2].fill(3);
    graphics.palette = Palette::upload(ram, model, state, scratch)?;
    state.constants[11] = [1., 0.5, 0., 2.];
    state.constants[12] = [1., 1., 0., 0.];
    state.constants[13] = [f32::from_bits(width), f32::from_bits(height), 1., 1.];
    state.constants[14] = [1.; 4];
    state.textures[0] = texture;
    state.shader = 0x1005;
    group::camouflage(graphics, ram, state, model)?;
    state.textures[0] = 0;
    state.stage[0][..2].fill(1);
    Ok(())
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [model, device, scratch, scene]: [u32; 4],
) -> Result<u32> {
    if service != op::LegacyConstants && ram.read::<u8>(model + 0x5a)? == 0 {
        return Ok(0);
    }
    let mut state: Device = ram.read(device)?;
    let saved = SAVED.map(|i| state.render[i]);
    match service {
        op::DrawActorMesh => mesh(host, ram, &mut state, model, scratch, scene)?,
        op::DrawActorShadow => shadow(host, ram, &mut state, model, scratch, scene)?,
        op::DrawActorCapture => {
            camouflage(&mut host.graphics, ram, &mut state, model, scratch, scene)?
        }
        op::LegacyConstants => {
            let world = ram.read(model)?;
            let lights = ram.read(scene)?;
            light_constants(ram, &mut state, world, &lights, scratch, true)?;
        }
        _ => unreachable!(),
    }
    for (i, value) in SAVED.into_iter().zip(saved) {
        state.render[i] = value;
    }
    ram.write(device, bytes_of(&state))?;
    Ok(1)
}
