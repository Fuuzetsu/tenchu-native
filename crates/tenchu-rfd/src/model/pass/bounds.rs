//! The query updates the device even when the color mask suppresses the box.
use super::*;
use crate::graphics::Layer;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Vertex {
    xyz: [f32; 3],
    color: u32,
}

fn untextured(state: &mut Device) {
    state.shader = 0x42;
    state.pixel_shader = 0;
    state.textures[0] = 0;
}

pub(super) fn query(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    state: &mut Device,
    model: u32,
    scratch: u32,
) -> Result<()> {
    const INDICES: [u16; 36] = [
        0, 2, 1, 1, 2, 4, 1, 4, 5, 5, 4, 7, 5, 7, 3, 3, 7, 6, 3, 6, 0, 0, 6, 2, 2, 6, 4, 4, 6, 7,
        1, 3, 0, 5, 3, 1,
    ];
    ram.write(model + 0x56, &[1])?;
    ram.write(model + 0x58, &[1])?;
    state.render[143] = 1;
    state.render[64] = 0;
    state.render[59] = 0;
    state.render[147] = 0;
    state.render[102] = 0;
    state.render[66] = 0x1d00;
    state.render[67] = 0;
    ram.write(scratch, bytes_of(&math::IDENTITY))?;
    state.transforms[6] = math::IDENTITY;
    untextured(state);
    if state.render[144] != 0 {
        let bounds = ram.read::<[[f32; 3]; 2]>(model + 0x6c)?;
        let vertices = [0, 1, 2, 4, 3, 5, 6, 7].map(|bits| Vertex {
            xyz: std::array::from_fn(|axis| bounds[(bits >> axis) & 1][axis]),
            color: 0xffffffff,
        });
        graphics
            .frame
            .inline_indexed(state, 5, &vertices, INDICES.into_iter(), Layer::World);
    }
    state.render[66] = 0x1d01;
    state.render[67] = 0x01010101;
    Ok(())
}

pub(super) fn axes(
    graphics: &mut Graphics,
    ram: &mut Memory<'_>,
    state: &mut Device,
    model: u32,
    scratch: u32,
) -> Result<()> {
    state.render[143] = 0;
    state.render[64] = 0;
    state.render[59] = 0;
    state.render[62] = 1;
    state.render[63] = 1;
    state.render[147] = COUNTERCLOCKWISE;
    state.render[102] = 0;
    state.transforms[6] = ram.read(model + 16)?;
    let skeleton = ram.read::<u32>(model + 0x938)?;
    let count = ram.read::<i8>(model + 0x1890)?.max(0) as u32;
    if count > 35 {
        return Err("Invalid RFD joint count".into());
    }
    let bone = |i: u32| model + 0x940 + i * 112;
    for i in 0..count {
        if ram.read::<[u8; 4]>(skeleton + 224 * i + 2)? != *b"-jnt" {
            continue;
        }
        let mut parent = 0;
        let mut link = i;
        for _ in 0..count {
            let next = ram.read::<i8>(skeleton + 224 * link + 204)?;
            if next < 0 {
                break;
            }
            link = next as u32;
            if link >= count {
                return Err("Invalid RFD joint parent".into());
            }
            if ram.read::<[u8; 4]>(skeleton + 224 * link + 2)? == *b"-jnt" {
                parent = link;
                break;
            }
        }
        let transform: Matrix = ram.read(bone(i))?;
        ram.write(scratch, bytes_of(&transform))?;
        let start = Vec3::from_slice(&transform[3]);
        let end = ram.read::<[f32; 3]>(bone(parent) + 48)?;
        untextured(state);
        // The Xbox asks for two segments but supplies only one. Keep the
        // second degenerate instead of reading beyond the endpoint array.
        let mut line = [Vertex::zeroed(); 4];
        line[0] = Vertex {
            xyz: start.to_array(),
            color: 0xffff0000,
        };
        line[1] = Vertex {
            xyz: end,
            color: 0xff00ff00,
        };
        graphics.frame.inline(state, 2, &line, Layer::World);
        for (row, color) in transform[..3]
            .iter()
            .zip([0xff00ffff, 0xffff00ff, 0xffffff00])
        {
            line[0].color = color;
            line[1] = Vertex {
                xyz: (Vec3::from_slice(row) * 5. + start).to_array(),
                color,
            };
            graphics.frame.inline(state, 2, &line, Layer::World);
        }
    }
    Ok(())
}
