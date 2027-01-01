//! eff_param and eff_tex_param indexed by particle type.
use super::Assets;
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

#[derive(Debug, Clone, Copy)]
pub struct Range {
    pub minimum: [f32; 3],
    pub maximum: [f32; 3],
}

#[derive(Debug)]
pub struct Recipe {
    pub count: usize,
    pub duration: [i32; 2],
    pub position_frame: i32,
    pub position: Range,
    pub velocity: Range,
    pub acceleration: Range,
    pub size_frame: i32,
    pub size_duration: i32,
    pub start_size: Range,
    pub target_size: Range,
    pub material_frame: i32,
    pub material_duration: i32,
    pub colors: [[u8; 4]; 2],
    pub environment: u8,
    pub blend: u8,
    pub repeat: bool,
    pub rotating: bool,
    pub spin: [f32; 2],
    pub next: u16,
    pub primitive: u8,
    pub texture: Texture,
}

#[derive(Debug)]
pub struct Texture {
    pub frame_duration: i32,
    pub pictures: i32,
    pub uv: [u16; 2],
    pub extent: [u16; 2],
    pub mask: u32,
    pub shift: u32,
}

fn range(row: &[u8], i: usize) -> Result<Range> {
    let triple =
        |p| -> Result<[f32; 3]> { Ok([float(row, p)?, float(row, p + 4)?, float(row, p + 8)?]) };
    Ok(Range {
        minimum: triple(i)?,
        maximum: triple(i + 12)?,
    })
}

impl Texture {
    /// tnTexAnimPlay steps by the full cell size. tnTexAnimGetSU/SV
    /// return the distance between the first and last texel centers.
    pub fn span(&self) -> [f32; 2] {
        self.extent.map(|size| f32::from(size.wrapping_sub(1)))
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn effects(&self) -> Result<Vec<Recipe>> {
        const COUNT: usize = 355;
        let parameters = self.table(0x357b70, COUNT * 176)?;
        let textures = self.table(0x3ddf90, COUNT * 24)?;
        let mut recipes = Vec::with_capacity(COUNT);
        for (r, t) in parameters.chunks_exact(176).zip(textures.chunks_exact(24)) {
            recipes.push(Recipe {
                count: u32_le(r, 0)? as usize,
                duration: [u32_le(r, 4)? as i32, u32_le(r, 8)? as i32],
                position_frame: u32_le(r, 12)? as i32,
                position: range(r, 16)?,
                velocity: range(r, 40)?,
                acceleration: range(r, 64)?,
                size_frame: u32_le(r, 88)? as i32,
                size_duration: u32_le(r, 92)? as i32,
                start_size: range(r, 96)?,
                target_size: range(r, 120)?,
                material_frame: u32_le(r, 144)? as i32,
                material_duration: u32_le(r, 148)? as i32,
                colors: [
                    r[152..156].try_into().unwrap(),
                    r[156..160].try_into().unwrap(),
                ],
                environment: r[160],
                blend: r[161],
                repeat: r[162] != 0,
                rotating: r[163] != 0,
                spin: [float(r, 164)?, float(r, 168)?],
                next: u16_le(r, 172)?,
                primitive: r[174],
                texture: Texture {
                    frame_duration: u32_le(t, 0)? as i32,
                    pictures: u32_le(t, 4)? as i32,
                    uv: [u16_le(t, 8)?, u16_le(t, 10)?],
                    extent: [u16_le(t, 12)?, u16_le(t, 14)?],
                    mask: u32_le(t, 16)?,
                    shift: u32_le(t, 20)?,
                },
            });
        }
        Ok(recipes)
    }
}
