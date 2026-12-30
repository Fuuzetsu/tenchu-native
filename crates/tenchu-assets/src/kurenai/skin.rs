//! TgMD skinned characters and TgKP objects. Geometry stays in bind space.
use super::Assets;
use crate::{Result, pixels::Image, slice};

mod character;
mod dynamics;
mod legacy;
mod packets;
pub mod placements;
mod shadow;
mod shapes;
mod textures;

pub use character::{Attachment, Character, Level};
pub use dynamics::{Cloth, Parameters, Strip};
pub(super) use legacy::item_loop_bounds;
pub use shadow::{Shadow, ShadowVertex};
pub use shapes::ShapeCommand;

impl<S: crate::ReadAt> Assets<S> {
    pub fn skin_order(&self) -> Result<[u16; 82]> {
        let table = self.table(0x2b1620, 82 * 2)?;
        Ok(std::array::from_fn(|i| {
            u16::from_le_bytes([table[2 * i], table[2 * i + 1]])
        }))
    }
}

pub struct Skin {
    pub resource: u16,
    /// All texture slots for palette 0, then all for palette 1 and 2 if present.
    pub textures: Vec<Image>,
    pub texture_slots: usize,
    pub geometry: Geometry,
}

pub enum Geometry {
    Character(Box<Character>),
    Object {
        index: u16,
        flags: u8,
        bounds: [[f32; 3]; 2],
        mesh: Mesh,
    },
}

pub type Mesh = Vec<Batch>;

pub struct Batch {
    pub points: Vec<Point>,
    pub corners: Vec<Corner>,
    /// Modes 6 and 9 upload floating point RGB in place of normals.
    pub colors: Option<Vec<[f32; 3]>>,
    pub texture: usize,
    pub primitive: u16,
    /// Legacy mode 9 can replace a suppressed triangle with a clipped fan.
    pub scissor: bool,
}

impl Batch {
    fn triangles(&self) -> usize {
        if self.primitive & 7 == 3 {
            self.corners.len() / 3
        } else {
            self.corners
                .iter()
                .skip(2)
                .filter(|corner| !corner.skip)
                .count()
        }
    }
}

fn check_triangles(mesh: Mesh, expected: u32) -> Result<Mesh> {
    if mesh.iter().map(Batch::triangles).sum::<usize>() != expected as usize {
        return Err("Kurenai model triangle count mismatch".into());
    }
    Ok(mesh)
}

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub bones: [u8; 2],
    pub weights: [i16; 2],
}

#[derive(Debug, Clone, Copy)]
pub struct Corner {
    pub uv: [f32; 2],
    pub index: u8,
    /// The GS still advances the strip for a suppressed vertex.
    pub skip: bool,
}

fn at(data: &[u8], offset: u32) -> Result<&[u8]> {
    data.get(offset as usize..)
        .ok_or_else(|| format!("Kurenai model offset {offset:#x} outside file"))
}

pub(super) fn initial_parts(file: &[u8]) -> Result<u32> {
    let bytes = slice(file, 0, 400)?;
    let present = |word: usize| bytes[word * 4..][..4] != [0xff; 4];
    let mut parts = 0;
    for channel in 0..4 {
        let near = 10 + 9 * channel;
        let far = near + 36;
        let lengths = if channel < 2 { [9, 9] } else { [7, 2] };
        if (near..near + lengths[0]).any(present) || (far..far + lengths[1]).any(present) {
            parts |= 0x100 << channel;
        }
    }
    if (93..100).step_by(2).any(present) {
        parts |= 0x1000;
    }
    if present(5) {
        parts |= 0x2000;
    }
    Ok(parts)
}

#[test]
fn shape_presence_precedes_missing_lod_substitution() {
    let mut data = [0xff; 400];
    for field in [5, 10, 10 + 9, 10 + 18 + 7, 46 + 18 + 2, 46 + 27 + 1, 92] {
        data[field * 4] = 0;
    }
    assert_eq!(initial_parts(&data).unwrap(), 0x2b00);
    data[99 * 4] = 0;
    assert_eq!(initial_parts(&data).unwrap(), 0x3b00);
    assert!(initial_parts(&data[..399]).is_err());
}
