//! BOH archives share the earlier games' 80-byte group format. The W lanes
//! of B and C are coefficients consumed directly by VU0.
use super::Assets;
use crate::{
    ReadAt, Result,
    darkness::{
        collision::{groups, point},
        float,
    },
    u16_le, u32_le,
};

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    pub center: [f32; 3],
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub vertices: [[f32; 3]; 3],
    pub flags: u32,
    pub plane_offset: f32,
    pub normal_squared: f32,
    pub normal: [f32; 3],
    pub sphere: Sphere,
}

#[derive(Clone, Debug)]
pub struct Group {
    pub flags: u8,
    pub object: u8,
    pub index: u16,
    pub minimum: [f32; 3],
    pub maximum: [f32; 3],
    pub sphere: Sphere,
    pub origin: [f32; 3],
    pub faces: Vec<Face>,
}

impl<S: ReadAt> Assets<S> {
    pub fn collision(&self, stage: u8) -> Result<Vec<Group>> {
        let (offset, size, index) = match stage {
            0..=19 => (0x34e080, 0x34e0b0, stage.min(8)),
            20..=26 => (0x34e0e0, 0x34e110, stage - 20),
            50 => (0x462698, 0x46269c, 0),
            _ => return Err(format!("No Kurenai collision for stage {stage}")),
        };
        let entry = self.disc.find("STAGE/BOH/BOH.BIN")?;
        let at = self.pointer(offset + usize::from(index) * 4)?;
        let len = self.pointer(size + usize::from(index) * 4)?;
        let data = self.disc.file(&entry).read(at as u64, len)?;
        parse(&data)
    }
}

fn sphere(row: &[u8], at: usize) -> Result<Sphere> {
    Ok(Sphere {
        center: point(row, at)?,
        radius: float(row, at + 12)?,
    })
}

fn parse(data: &[u8]) -> Result<Vec<Group>> {
    if u32_le(data, 0)? > 4096 || u32_le(data, 12)? != 0 {
        return Err("Unsupported Kurenai collision directory".into());
    }
    let mut remaining = data.len() / 80;
    let mut result = Vec::new();
    for group in groups(data)? {
        let header = group.header;
        let count = group.faces.len() / 80;
        remaining = remaining
            .checked_sub(count + 1)
            .ok_or("Excessive Kurenai collision faces")?;
        let mut faces = Vec::with_capacity(count);
        for row in group.faces.chunks_exact(80) {
            faces.push(face(row)?);
        }
        result.push(Group {
            flags: group.flags,
            object: header[3],
            index: u16_le(header, 4)?,
            minimum: point(header, 16)?,
            maximum: point(header, 32)?,
            sphere: sphere(header, 48)?,
            origin: point(header, 64)?,
            faces,
        });
    }
    Ok(result)
}

fn face(row: &[u8]) -> Result<Face> {
    let vertices = [point(row, 0)?, point(row, 16)?, point(row, 32)?];
    let [a, b, c] = vertices;
    // 28 retail faces repeat a vertex. Keep their original payloads and indices.
    let (plane_offset, normal_squared, normal) = if (a == b || b == c || c == a)
        && u32_le(row, 28)? == 0x7fc00000
        && [44, 48, 52, 56]
            .iter()
            .all(|&at| u32_le(row, at) == Ok(0xffc00000))
    {
        let coefficient = f32::from_bits(0xffc00000);
        (f32::from_bits(0x7fc00000), coefficient, [coefficient; 3])
    } else {
        let squared = float(row, 44)?;
        if squared <= 0.0 {
            return Err("Invalid Kurenai collision normal".into());
        }
        (float(row, 28)?, squared, point(row, 48)?)
    };
    Ok(Face {
        vertices,
        flags: u32_le(row, 12)?,
        plane_offset,
        normal_squared,
        normal,
        sphere: sphere(row, 64)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degenerate_face_requires_a_repeated_vertex_and_the_retail_coefficients() {
        let mut row = [0u8; 80];
        row[28..32].copy_from_slice(&0x7fc00000u32.to_le_bytes());
        for at in [44, 48, 52, 56] {
            row[at..at + 4].copy_from_slice(&0xffc00000u32.to_le_bytes());
        }
        row[16..20].copy_from_slice(&1f32.to_le_bytes());
        assert_eq!(face(&row).unwrap().normal[1].to_bits(), 0xffc00000);
        row[56] = 1;
        assert!(face(&row).is_err());
        row[56] = 0;
        row[36..40].copy_from_slice(&1f32.to_le_bytes());
        assert!(face(&row).is_err());
        row[36..40].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(face(&row).is_err());
    }
}
