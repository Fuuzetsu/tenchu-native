//! RFD's own item, equipment and scenery meshes from I.CON. Vertices retain
//! their authored, positive-up mesh coordinates and native packed colors.
use super::{archive::Archive, float, layout::resources::Models};
use crate::{ReadAt, Result, disc::Disc, slice, text, u16_le, u32_le};
use std::ops::Range;

pub struct Sections {
    pub vertices: Range<usize>,
    pub indices: Range<usize>,
    pub materials: Range<usize>,
    pub normals: bool,
}

impl Sections {
    pub fn parse(data: &[u8], normals: bool) -> Result<Self> {
        let mut at = 0;
        let mut section = |stride: usize| -> Result<Range<usize>> {
            let count = u32_le(data, at)? as usize;
            let start = at + 4;
            at = count
                .checked_mul(stride)
                .and_then(|len| start.checked_add(len))
                .filter(|&end| end <= data.len())
                .ok_or("Truncated RFD prop section")?;
            Ok(start..at)
        };
        let out = Self {
            vertices: section(if normals { 32 } else { 24 })?,
            indices: section(2)?,
            materials: section(if normals { 120 } else { 56 })?,
            normals,
        };
        if out.material_count() > 16 {
            return Err("Too many RFD prop materials".into());
        }
        Ok(out)
    }

    pub fn vertex_stride(&self) -> usize {
        if self.normals { 32 } else { 24 }
    }

    pub fn material_stride(&self) -> usize {
        if self.normals { 120 } else { 56 }
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len() / self.vertex_stride()
    }

    pub fn material_count(&self) -> usize {
        self.materials.len() / self.material_stride()
    }
}

#[derive(Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
}

pub struct Material {
    pub indices: Range<usize>,
    pub texture: usize,
    pub name: String,
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub materials: Vec<Material>,
}

impl Mesh {
    pub fn parse(data: &[u8], normals: bool) -> Result<Self> {
        let sections = Sections::parse(data, normals)?;
        let mut vertices = Vec::with_capacity(sections.vertex_count());
        for row in data[sections.vertices.clone()].chunks_exact(sections.vertex_stride()) {
            let uv = if normals { 24 } else { 16 };
            vertices.push(Vertex {
                position: [float(row, 0)?, float(row, 4)?, float(row, 8)?],
                uv: [float(row, uv)?, float(row, uv + 4)?],
                color: if normals {
                    0xffff_ffff
                } else {
                    u32_le(row, 12)?
                },
            });
        }
        let indices = data[sections.indices.clone()]
            .chunks_exact(2)
            .map(|b| u16_le(b, 0))
            .collect::<Result<Vec<_>>>()?;
        if indices.iter().any(|&i| usize::from(i) >= vertices.len()) {
            return Err("RFD prop index outside its vertex stream".into());
        }
        let mut materials = Vec::with_capacity(sections.material_count());
        for row in data[sections.materials.clone()].chunks_exact(sections.material_stride()) {
            let first = (u32_le(row, 0)? as usize)
                .checked_mul(3)
                .ok_or("Invalid RFD prop triangle start")?;
            let count = (u32_le(row, 4)? as usize)
                .checked_mul(3)
                .ok_or("Invalid RFD prop triangle count")?;
            let end = first
                .checked_add(count)
                .filter(|&end| end <= indices.len())
                .ok_or("RFD prop material outside its index stream")?;
            let texture = u32_le(row, 16)? as usize;
            if texture >= sections.material_count() {
                return Err("RFD prop texture outside its material table".into());
            }
            materials.push(Material {
                indices: first..end,
                texture,
                name: text(slice(row, 20, 32)?)?.to_ascii_lowercase(),
            });
        }
        Ok(Self {
            vertices,
            indices,
            materials,
        })
    }
}

pub struct Library {
    archive: Archive,
    pub catalog: Models,
}

impl Library {
    pub fn open(disc: &Disc<impl ReadAt>) -> Result<Self> {
        Ok(Self {
            archive: Archive::open(disc, "MEDIA/I.CON")?,
            catalog: Models::read(&super::executable(disc)?)?,
        })
    }

    pub fn load(&self, disc: &Disc<impl ReadAt>, id: usize) -> Result<Mesh> {
        let path = self
            .catalog
            .names
            .prop(id)?
            .replace('\\', "/")
            .to_ascii_lowercase();
        if !path.ends_with(".msh") {
            return Err("RFD cloth resources are not legacy prop meshes".into());
        }
        Mesh::parse(
            &self.archive.read(disc, &path)?,
            id < 107
                || id == 490
                || (499..532).contains(&id)
                || self.catalog.normals.contains(&(id as u32)),
        )
        .map_err(|e| format!("{path}: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_sections_reject_truncation_and_material_indices_stay_in_the_mesh() -> Result<()> {
        let mut data = 3u32.to_le_bytes().to_vec();
        for position in [[0., 0., 0.], [100., 0., 0.], [0., -100., 0.]] {
            for value in position {
                data.extend_from_slice(&f32::to_le_bytes(value));
            }
            data.extend_from_slice(&0xff80_4020u32.to_le_bytes());
            data.extend_from_slice(&[0; 8]);
        }
        data.extend_from_slice(&3u32.to_le_bytes());
        for i in [0u16, 2, 1] {
            data.extend_from_slice(&i.to_le_bytes());
        }
        data.extend_from_slice(&1u32.to_le_bytes());
        let material = data.len();
        data.extend_from_slice(&[0; 56]);
        data[material + 4..material + 8].copy_from_slice(&1u32.to_le_bytes());
        data[material + 12..material + 16].copy_from_slice(&3u32.to_le_bytes());
        data[material + 20..material + 24].copy_from_slice(b"ita2");
        let mesh = Mesh::parse(&data, false)?;
        assert_eq!(mesh.vertices[1].position, [100., 0., 0.]);
        assert_eq!(mesh.vertices[1].color, 0xff80_4020);
        assert_eq!(mesh.indices, [0, 2, 1]);
        assert_eq!(mesh.materials[0].name, "ita2");
        assert!(Mesh::parse(&data[..data.len() - 1], false).is_err());
        data[material + 4..material + 8].copy_from_slice(&2u32.to_le_bytes());
        assert!(Mesh::parse(&data, false).is_err());
        data[..4].fill(255);
        assert!(Sections::parse(&data, false).is_err());
        assert!(Sections::parse(&data[..3], false).is_err());
        Ok(())
    }
}
