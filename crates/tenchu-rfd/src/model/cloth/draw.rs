//! Cloth attached to a character is lit separately on each side.
//! Camouflage uses screen coordinates interpolated across the whole grid.
use super::*;
use crate::{
    graphics::{Device, Graphics},
    host::op,
    lighting::model::Model as Lights,
};
use std::mem::offset_of;

pub(crate) fn attachments(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    [model, device, light, scratch]: [u32; 4],
) -> Result<u32> {
    let mut state: Device = ram.read(device)?;
    state.textures[0] = material::cloth_texture(ram, model)?;
    stage::cloth_states(&mut state);
    ram.write(scratch, bytes_of(&math::IDENTITY))?;
    let world: Matrix = ram.read(model + 16)?;
    let origin = Vec3::from_slice(&world[3]);
    let lights: Lights = ram.read(light)?;
    let ambient = Vec3::from_slice(&lights.ambient);
    let sources = std::array::from_fn(|i| {
        let [x, y, z, radius] = lights.positions[i];
        let p = math::transform(&world, [x, y, z, 1.]);
        (
            lights.colors[i],
            (Vec3::from_slice(&p) - origin).extend(radius).to_array(),
        )
    });
    let count = position::attachment_count(ram, model)?;
    for reverse in [false, true] {
        state.render[147] = if reverse { 0x900 } else { 0x901 };
        for i in 0..count {
            let address = ram.read::<u32>(model + 0x98 + 4 * i)?;
            let mut part: Cloth = ram.read(address)?;
            if reverse {
                part.flip()?;
            }
            part.shade(ambient, sources)?;
            if reverse {
                part.flip()?;
            }
            ram.write(address, bytes_of(&part))?;
            part.draw(graphics, ram, address, &mut state)?;
        }
    }
    ram.write(device, bytes_of(&state))?;
    Ok(0)
}

impl Cloth {
    fn prepare(
        &mut self,
        ram: &mut Memory<'_>,
        scratch: u32,
        previous: u32,
        paused: bool,
    ) -> Result<()> {
        let world: Matrix = ram.read(self.owner + 16)?;
        let origin = Vec3::from_slice(&world[3]);
        let corner = |index: u32| -> Result<[f32; 3]> {
            let mut bone: Matrix = ram.read(self.owner + 0x940 + 112 * index)?;
            bone[3][1] += 25.;
            bone[3][2] -= 10.;
            let transform = math::multiply(bone, world);
            Ok((Vec3::from_slice(&transform[3]) - origin).into())
        };
        let right = corner(7)?;
        let left = corner(13)?;
        self.move_world(&world);
        self.corners(left, right)?;
        self.floor = 0.;
        self.soft = 1;
        if !paused {
            self.step(Vec3::from_array(ram.read(previous)?))?;
        }
        let mut light = math::IDENTITY;
        light[3] = [0., 100., 50., 1.];
        light = math::multiply(light, world);
        ram.write(scratch, bytes_of(&light))?;
        let p = Vec3::from_slice(&light[3]) - origin;
        let dark = [0., 0., 0., 1.];
        self.shade(
            Vec3::splat(0.1),
            [
                ([1.1, 1.1, 1.1, 1.], p.extend(500.).to_array()),
                (dark, dark),
            ],
        )
    }

    fn project(&mut self, projection: &Matrix, [mut width, height]: [f32; 2]) -> Result<()> {
        let n = self.len()?;
        if self.columns < 2
            || self.rows < 2
            || n != self.columns as usize * self.rows as usize
            || self.views < 0
        {
            return Err("Invalid RFD camouflage projection".into());
        }
        if self.views != 0 {
            width /= f32::from(self.views);
        }
        let offset = Vec3::from_slice(&self.transform[3]);
        let uv = |i| {
            let p = (self.position(i) + offset).extend(1.);
            let [x, y, _, w] = math::transform(projection, p.to_array());
            let u = ((x / w * 0.5 + 0.5) * width).clamp(0., width);
            let v = (((0. - y / w) * 0.5 + 0.5) * height).clamp(0., height);
            [if self.right_view != 0 { u + width } else { u }, v]
        };
        let [x, y] = uv(0);
        let [last_x, last_y] = uv(n - 1);
        let dx = (last_x - x) / f32::from(self.columns - 1);
        let dy = (last_y - y) / f32::from(self.rows - 1);
        for (row, line) in self.mesh[..n]
            .chunks_exact_mut(self.columns as usize)
            .enumerate()
        {
            for (col, v) in line.iter_mut().enumerate() {
                v.uv = [col as f32 * dx + x, row as f32 * dy + y];
            }
        }
        Ok(())
    }
}

fn prepare(ram: &mut Memory<'_>, [base, scratch, preceding, paused]: [u32; 4]) -> Result<u32> {
    let mut active = 0;
    for i in 0..2 {
        let address = base + i * size_of::<Cloth>() as u32;
        let owner = ram.read::<u32>(address + offset_of!(Cloth, owner) as u32)?;
        if owner == 0 || ram.read::<u8>(owner + 0x93)? == 0 {
            continue;
        }
        let mut part: Cloth = ram.read(address)?;
        if part.device == 0 {
            continue;
        }
        // The Xbox grid's first normal reaches back by one vertex. Slot
        // zero borders the last entries of the actor light array.
        let previous = if i == 0 {
            preceding
        } else {
            address - size_of::<Vertex>() as u32
        };
        part.prepare(ram, scratch, previous, paused != 0)?;
        ram.write(address, bytes_of(&part))?;
        active |= 1 << i;
    }
    Ok(active)
}

fn capture(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    [address, device, texture, size]: [u32; 4],
) -> Result<u32> {
    let mut state: Device = ram.read(device)?;
    let mut part: Cloth = ram.read(address)?;
    let projection = math::multiply(state.transforms[0], state.transforms[1]);
    part.project(&projection, ram.read(size)?)?;
    ram.write(address, bytes_of(&part))?;
    state.textures[0] = texture;
    state.render[143] = 1;
    state.render[64] = 1;
    state.render[59] = 0;
    state.render[102] = 0;
    state.render[60] = 0;
    state.stage[0][..2].fill(3);
    part.draw(graphics, ram, address, &mut state)?;
    state.stage[0][..2].fill(1);
    state.textures[0] = 0;
    ram.write(device, bytes_of(&state))?;
    Ok(0)
}

pub(crate) fn request(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    match service {
        op::DrawAttachments => attachments(graphics, ram, args),
        op::PrepareCamouflage => prepare(ram, args),
        op::DrawCamouflage => capture(graphics, ram, args),
        _ => unreachable!(),
    }
}

#[test]
fn right_view_clamps_endpoints_before_interpolating_the_capture() -> Result<()> {
    let mut cloth = Cloth::zeroed();
    cloth.grid(3, 3, [1., 1.])?;
    cloth.views = 2;
    cloth.right_view = 1;
    cloth.mesh[0].position = [-2., 0.5, 0.];
    cloth.mesh[8].position = [0.5, -1.5, 0.];
    cloth.mesh[4].position = [100.; 3];
    cloth.project(&math::IDENTITY, [1280., 480.])?;
    assert_eq!(cloth.mesh[0].uv, [640., 120.]);
    assert_eq!(cloth.mesh[4].uv, [880., 300.]);
    assert_eq!(cloth.mesh[8].uv, [1120., 480.]);
    Ok(())
}
