use crate::{Result, darkness::float, slice, u16_le, u32_le};

pub struct ShadowVertex {
    pub position: [f32; 3],
    pub bone: u32,
}

pub struct Shadow {
    pub vertices: Vec<ShadowVertex>,
    pub faces: Vec<[u16; 3]>,
}

impl Shadow {
    pub(super) fn parse(data: &[u8]) -> Result<Self> {
        let offset = u32_le(data, 0)? as usize;
        let count = u32_le(data, 4)? as usize;
        let triangles = u32_le(data, 8)? as usize;
        let points = slice(data, 16, count.saturating_mul(16))?;
        let indices = slice(data, offset, triangles.saturating_mul(6))?;
        let mut vertices = Vec::with_capacity(count);
        for v in points.chunks_exact(16) {
            vertices.push(ShadowVertex {
                position: [float(v, 0)?, float(v, 4)?, float(v, 8)?],
                bone: u32_le(v, 12)?,
            });
        }
        let mut faces = Vec::with_capacity(triangles);
        for f in indices.chunks_exact(6) {
            let face = [u16_le(f, 0)?, u16_le(f, 2)?, u16_le(f, 4)?];
            if face.iter().any(|&i| usize::from(i) >= count) {
                return Err("Invalid Kurenai shadow vertex reference".into());
            }
            faces.push(face);
        }
        Ok(Self { vertices, faces })
    }
}
