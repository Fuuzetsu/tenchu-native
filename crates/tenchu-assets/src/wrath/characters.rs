use super::{float, texture};
use crate::{ReadAt, Result, disc::Disc, i16_le, slice, u16_le, u32_le};

pub struct Character {
    pub offset: usize,
    pub kinds: Vec<u8>,
    pub mesh: Mesh,
    pub textures: Vec<texture::Image>,
}

pub struct Mesh {
    pub parents: Vec<Option<usize>>,
    /// Column-major inverse bind transforms in the source model coordinates.
    pub inverse_bind: Vec<[f32; 16]>,
    pub triangles: Vec<Triangle>,
}

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub joints: [u8; 2],
    pub weights: [f32; 2],
    pub uv: [f32; 2],
}

pub struct Triangle {
    pub vertices: [Vertex; 3],
    pub texture: usize,
}

pub fn load(disc: &Disc<impl ReadAt>) -> Result<Vec<Character>> {
    let executable = super::executable(disc)?;
    let mut characters = parse(&super::read(disc, "ARC/CHARA.BIN", 96 * 1024 * 1024)?)?;
    for kind in 0..101 {
        let at = 0x433040 - 0x0fff80 + kind * 24;
        let offset = u32_le(&executable, at)? as usize;
        if u32_le(&executable, at + 4)? != 0
            && let Some(character) = characters.iter_mut().find(|c| c.offset == offset)
        {
            character.kinds.push(kind as u8);
        }
    }
    Ok(characters)
}

pub fn parse(data: &[u8]) -> Result<Vec<Character>> {
    let offsets: Vec<_> = data
        .chunks_exact(16)
        .enumerate()
        .filter_map(|(i, chunk)| (chunk[..4] == *b"MDSP").then_some(i * 16))
        .collect();
    if offsets.is_empty() || offsets.len() > 256 {
        return Err("Invalid Wrath of Heaven character archive".into());
    }
    offsets
        .iter()
        .enumerate()
        .map(|(index, &offset)| {
            let end = offsets.get(index + 1).copied().unwrap_or(data.len());
            let body = slice(data, offset, end - offset)?;
            let (detail, model) = (1..=4)
                .map(|i| u32_le(body, i * 4))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .enumerate()
                .find(|&(_, v)| v != u32::MAX)
                .ok_or("Character has no body mesh")?;
            let model = model as usize;
            let mut mesh = mesh(body.get(model..).ok_or("Invalid body offset")?)
                .map_err(|e| format!("WoH character {offset:x}: {e}"))?;
            include_parts(body, detail, &mut mesh)
                .map_err(|e| format!("WoH character {offset:x} parts: {e}"))?;
            let tex = u32_le(body, 0x148)? as usize;
            let tex = body.get(tex..).ok_or("Invalid character texture offset")?;
            if slice(tex, 0, 4)? != b"TEXx" {
                return Err("Invalid character texture list".into());
            }
            let count = (u32_le(tex, 4)? & 31) as usize;
            let textures = (0..count)
                .map(|i| {
                    let start = u32_le(tex, 8 + i * 4)? as usize;
                    texture::decode(tex.get(start..).ok_or("Invalid texture offset")?)
                })
                .collect::<Result<Vec<_>>>()?;
            if mesh.triangles.iter().any(|t| t.texture >= textures.len()) {
                return Err(format!("Character {offset:x} refers to a missing texture"));
            }
            for triangle in &mut mesh.triangles {
                let size = textures[triangle.texture].size;
                for vertex in &mut triangle.vertices {
                    for (uv, dimension) in vertex.uv.iter_mut().zip(size) {
                        *uv /= dimension as f32;
                    }
                }
            }
            Ok(Character {
                offset,
                kinds: Vec::new(),
                mesh,
                textures,
            })
        })
        .collect()
}

fn include_parts(body: &[u8], detail: usize, mesh: &mut Mesh) -> Result<()> {
    if detail >= 2 {
        return Ok(());
    }
    let hair = if detail == 1 && u32_le(body, 0x18)? != u32::MAX {
        0x18
    } else {
        0x14
    };
    for field in [hair, 0x20] {
        let offset = u32_le(body, field)?;
        if offset != u32::MAX {
            let data = body
                .get(offset as usize..)
                .ok_or("Invalid skinned part offset")?;
            if slice(data, 0, 4)? != b"KMDs" {
                return Err("Invalid skinned character part".into());
            }
            mesh.triangles
                .extend(triangles(data, u32_le(data, 24)? as usize)?);
        }
    }
    // Neutral upper/lower face and hand shapes, selected like SLUS-20397 2dec20.
    let fields = if detail == 0 {
        [0x28, 0x4c, 0x70, 0x94]
    } else {
        [0xb8, 0xdc, 0x100, 0x124]
    };
    for field in fields {
        let offset = u32_le(body, field)?;
        if offset != u32::MAX {
            let data = body
                .get(offset as usize..)
                .ok_or("Invalid rigid part offset")?;
            if slice(data, 0, 4)? != b"KMDp" {
                return Err("Invalid rigid character part".into());
            }
            mesh.triangles
                .extend(triangles(data, u32_le(data, 12)? as usize)?);
        }
    }
    Ok(())
}

pub fn mesh(data: &[u8]) -> Result<Mesh> {
    if slice(data, 0, 4)? != b"KMDs" {
        return Err("Invalid KMDs character mesh".into());
    }
    let hierarchy = u32_le(data, 12)? as usize;
    let translations = u32_le(data, 16)? as usize;
    let matrices = u32_le(data, 20)? as usize;
    let stream = u32_le(data, 24)? as usize;
    let count = translations
        .checked_sub(hierarchy)
        .ok_or("Invalid character hierarchy")?
        / 4;
    if count != 31 {
        return Err("Unsupported WoH character skeleton".into());
    }
    let mut parents = Vec::new();
    let mut inverse_bind = Vec::new();
    for index in 0..count {
        if usize::from(u16_le(data, hierarchy + index * 4)?) != index {
            return Err("Unordered WoH character bones".into());
        }
        let parent = i16_le(data, hierarchy + index * 4 + 2)?;
        if parent < -1 || parent >= count as i16 || parent == index as i16 {
            return Err("Invalid WoH character parent".into());
        }
        parents.push((parent >= 0).then_some(parent as usize));
        let mut matrix = [0.; 16];
        for (i, value) in matrix.iter_mut().enumerate() {
            *value = float(data, matrices + index * 64 + i * 4)?;
        }
        inverse_bind.push(matrix);
    }
    for index in 0..count {
        let mut parent = Some(index);
        for depth in 0..=count {
            let Some(bone) = parent else { break };
            if depth == count {
                return Err("Cyclic WoH skeleton".into());
            }
            parent = parents[bone];
        }
    }
    Ok(Mesh {
        parents,
        inverse_bind,
        triangles: triangles(data, stream)?,
    })
}

fn triangles(data: &[u8], stream: usize) -> Result<Vec<Triangle>> {
    let bytes = usize::from(u16_le(data, stream)?) * 16;
    let packet = slice(data, stream + 16, bytes)?;
    let mut at = 0;
    let mut vertices = Vec::<Vertex>::new();
    let mut weighted = 0;
    let mut texture = 0;
    let mut triangles = Vec::new();
    while at < packet.len() {
        let command = u32_le(packet, at)?;
        at += 4;
        let operation = command >> 24;
        let destination = command & 0xffff;
        let count = ((command >> 16) & 255) as usize;
        match (operation, destination) {
            (0 | 0x17, 0) => {}
            (0x7d, 0x8000) => {
                let block = slice(packet, at, count * 8)?;
                at += block.len();
                weighted = usize::from(u16_le(block, 0)?);
                let rigid = usize::from(u16_le(block, 2)?);
                texture = usize::from(u16_le(block, 6)?);
                let actual = count.saturating_sub(1) / 2;
                if count & 1 == 0
                    || weighted > actual
                    || !(actual..=actual + 1).contains(&(weighted + rigid))
                {
                    return Err("Invalid WoH skin batch".into());
                }
                vertices.clear();
                for i in 0..actual {
                    let row = slice(block, 8 + i * 16, 16)?;
                    let joint = |offset| -> Result<u8> {
                        let value = u16_le(row, offset)?;
                        if value % 4 != 0 || value / 4 >= 33 {
                            return Err("Invalid WoH skin joint".into());
                        }
                        Ok((value / 4) as u8)
                    };
                    vertices.push(Vertex {
                        position: crate::short3(row, 0)?.map(|n| f32::from(n) / 16.),
                        normal: crate::short3(row, 8)?.map(|n| f32::from(n) / 4096.),
                        joints: [joint(6)?, if i < weighted { joint(14)? } else { 0 }],
                        weights: [1., 0.],
                        uv: [0.; 2],
                    });
                }
            }
            (0x7c, 0x8000) => {
                let block = slice(packet, at, count * 16)?;
                at += block.len();
                let actual = count.saturating_sub(1) / 2;
                if count & 1 == 0
                    || u32_le(block, 0)? != u32::MAX
                    || u32_le(block, 4)? as usize != actual
                {
                    return Err("Invalid WoH rigid batch".into());
                }
                weighted = 0;
                texture = u32_le(block, 12)? as usize;
                vertices.clear();
                for i in 0..actual {
                    let row = slice(block, 16 + i * 32, 32)?;
                    let joint = u32_le(row, 12)?;
                    if joint % 4 != 0 || joint / 4 >= 33 {
                        return Err("Invalid WoH rigid joint".into());
                    }
                    vertices.push(Vertex {
                        position: [float(row, 0)?, float(row, 4)?, float(row, 8)?],
                        normal: [float(row, 16)?, float(row, 20)?, float(row, 24)?],
                        joints: [(joint / 4) as u8, 0],
                        weights: [1., 0.],
                        uv: [0.; 2],
                    });
                }
            }
            (0x75, 0x8051) => {
                if count < weighted || count > vertices.len() {
                    return Err("Invalid WoH skin weights".into());
                }
                let block = slice(packet, at, count * 4)?;
                at += block.len();
                for (i, vertex) in vertices.iter_mut().take(weighted).enumerate() {
                    vertex.weights = [u16_le(block, i * 4)?, u16_le(block, i * 4 + 2)?]
                        .map(|w| f32::from(w) / 4096.);
                    let total: f32 = vertex.weights.iter().sum();
                    if total <= 0.0 || vertex.weights.iter().any(|&w| w > 1.0) {
                        return Err("Invalid WoH skin weights".into());
                    }
                    vertex.weights = vertex.weights.map(|w| w / total);
                }
            }
            (0x7d, 0x8079) => {
                let block = slice(packet, at, count * 8)?;
                at += block.len();
                let mut strip = Vec::new();
                let mut start = 0;
                let mut previous_restart = false;
                for i in 0..count {
                    let row = slice(block, i * 8, 8)?;
                    let index = usize::from(u16_le(row, 4)?);
                    if !index.is_multiple_of(2) && index > 0 {
                        let mut vertex = *vertices
                            .get((index - 1) / 2)
                            .ok_or("WoH strip vertex missing")?;
                        vertex.uv = [u16_le(row, 0)?, u16_le(row, 2)?].map(|v| f32::from(v) / 16.);
                        strip.push(vertex);
                    } else {
                        return Err("Invalid WoH strip index".into());
                    }
                    let restart = u16_le(row, 6)? & 0x8000 != 0;
                    if restart && !previous_restart {
                        start = i;
                    }
                    previous_restart = restart;
                    if i >= 2 && !restart {
                        let mut vertices = [strip[i - 2], strip[i - 1], strip[i]];
                        if (i - start) & 1 != 0 {
                            vertices.swap(0, 1);
                        }
                        triangles.push(Triangle { vertices, texture });
                    }
                }
            }
            _ => return Err(format!("Unsupported WoH character packet {command:08x}")),
        }
    }
    if triangles.len() != u32_le(data, 4)? as usize {
        return Err("WoH character triangle count differs from its header".into());
    }
    Ok(triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rigid_part() -> Vec<u8> {
        let mut data = vec![0; 32];
        data[..4].copy_from_slice(b"KMDp");
        data[4..8].copy_from_slice(&2u32.to_le_bytes());
        data[12..16].copy_from_slice(&16u32.to_le_bytes());
        data.extend(0x7c098000u32.to_le_bytes());
        for word in [u32::MAX, 4, 4, 2] {
            data.extend(word.to_le_bytes());
        }
        for [x, y] in [
            [-6.75f32, -166.5],
            [6.75, -166.5],
            [-6.75, -160.],
            [6.75, -160.],
        ] {
            for value in [x, y, -10.] {
                data.extend(value.to_le_bytes());
            }
            data.extend(44u32.to_le_bytes());
            for value in [0.0f32, 0., 1., 0.] {
                data.extend(value.to_le_bytes());
            }
        }
        data.extend(0x7d048079u32.to_le_bytes());
        for i in 0..4u16 {
            for value in [i * 16, 32, i * 2 + 1, if i < 2 { 0x8000 } else { 0 }] {
                data.extend(value.to_le_bytes());
            }
        }
        data.resize(data.len().next_multiple_of(16), 0);
        let size = ((data.len() - 32) / 16) as u16;
        data[16..18].copy_from_slice(&size.to_le_bytes());
        data
    }

    #[test]
    fn rigid_face_keeps_float_coordinates_bone_and_strip_winding() {
        let part = rigid_part();
        let faces = triangles(&part, 16).unwrap();
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0].texture, 2);
        let vertex = faces[0].vertices[0];
        assert_eq!(vertex.position, [-6.75, -166.5, -10.]);
        assert_eq!(vertex.normal, [0., 0., 1.]);
        assert_eq!(vertex.joints, [11, 0]);
        assert_eq!(vertex.weights, [1., 0.]);
        assert_eq!(
            faces[1].vertices.map(|v| v.uv),
            [[2., 2.], [1., 2.], [3., 2.]]
        );
    }

    #[test]
    fn rigid_parts_reject_incomplete_or_invalid_packets() {
        let part = rigid_part();
        for end in 0..part.len() {
            assert!(triangles(&part[..end], 16).is_err());
        }
        for (at, invalid) in [
            (4, 3),
            (40, 5),
            (52, f32::NAN.to_bits()),
            (64, 45),
            (64, 132),
        ] {
            let mut broken = part.clone();
            broken[at..at + 4].copy_from_slice(&invalid.to_le_bytes());
            assert!(
                triangles(&broken, 16).is_err(),
                "accepted invalid field {at}"
            );
        }
    }
}
