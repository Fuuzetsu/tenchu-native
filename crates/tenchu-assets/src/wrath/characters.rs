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
            let model = (1..=4)
                .map(|i| u32_le(body, i * 4))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .find(|&v| v != u32::MAX)
                .ok_or("Character has no body mesh")? as usize;
            let mut mesh = mesh(body.get(model..).ok_or("Invalid body offset")?)
                .map_err(|e| format!("WoH character {offset:x}: {e}"))?;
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
    Ok(Mesh {
        parents,
        inverse_bind,
        triangles,
    })
}
