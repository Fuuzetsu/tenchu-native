use super::{float, texture};
use crate::{ReadAt, Result, disc::Disc, slice, u32_le};

const SIGNATURE: &[u8] = b"Activision PS2 MDL V.00";

pub struct Stage {
    pub id: u8,
    pub areas: Vec<Area>,
}

pub struct Area {
    pub offset: usize,
    pub triangles: Vec<Triangle>,
    pub textures: Vec<texture::Image>,
    pub texture_names: Vec<String>,
}

pub struct Triangle {
    pub vertices: [Vertex; 3],
    pub texture: usize,
}

#[derive(Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub color: [u8; 3],
}

pub fn available(disc: &Disc<impl ReadAt>) -> Vec<u8> {
    (0..=26)
        .filter(|id| disc.find(&format!("STG/STG{id:02}.SMP")).is_ok())
        .collect()
}

pub fn load(disc: &Disc<impl ReadAt>, id: u8) -> Result<Stage> {
    super::executable(disc)?;
    let bytes = super::read(disc, &format!("STG/STG{id:02}.SMP"), 96 * 1024 * 1024)?;
    let offsets: Vec<_> = bytes
        .windows(SIGNATURE.len())
        .enumerate()
        .filter_map(|(i, data)| (i.is_multiple_of(16) && data == SIGNATURE).then_some(i))
        .collect();
    if offsets.is_empty() || offsets.len() > 64 {
        return Err("Invalid WoH stage model catalogue".into());
    }
    let areas = offsets
        .iter()
        .enumerate()
        .map(|(index, &offset)| {
            let end = offsets.get(index + 1).copied().unwrap_or(bytes.len());
            let mut area = area(&bytes[offset..end])
                .map_err(|e| format!("WoH stage {id}, area {index}: {e}"))?;
            area.offset = offset;
            Ok(area)
        })
        .collect::<Result<_>>()?;
    Ok(Stage { id, areas })
}

pub fn area(data: &[u8]) -> Result<Area> {
    if slice(data, 0, SIGNATURE.len())? != SIGNATURE {
        return Err("Invalid WoH stage model".into());
    }
    let count = u32_le(data, 0x24)? as usize;
    let start = u32_le(data, 0x28)? as usize;
    if count == 0 || count > 128 {
        return Err("Invalid WoH stage textures".into());
    }
    let mut textures = Vec::new();
    let mut texture_names = Vec::new();
    for i in 0..count {
        let at = start
            .checked_add(i * 0x480)
            .ok_or("WoH texture offset overflow")?;
        let bytes = data.get(at..).ok_or("Missing WoH stage texture")?;
        textures.push(texture::stage(bytes)?);
        texture_names.push(crate::text(slice(bytes, 0x400, 32)?)?);
    }
    let mut dma = u32_le(data, 0x20)? as usize;
    let mut triangles = Vec::new();
    let mut material = None;
    let mut coordinates = Vec::<[f32; 4]>::new();
    let mut colors = Vec::<[u8; 3]>::new();
    while dma < start {
        let tag = u32_le(data, dma)?;
        let size = (tag & 65535) as usize * 16;
        if size == 0 || !matches!(tag >> 28, 1 | 6) {
            return Err("Unsupported WoH stage DMA tag".into());
        }
        let packet = slice(data, dma + 16, size)?;
        let mut at = 0;
        while at < packet.len() {
            let command = u32_le(packet, at)?;
            at += 4;
            let op = (command >> 24) & 0x7f;
            let num = ((command >> 16) & 255) as usize;
            let num = if num == 0 { 256 } else { num };
            let imm = command & 65535;
            let size = match op {
                0 | 6 | 0x13 | 0x15 => 0,
                0x50 => imm as usize * 16,
                0x6c => num * 16,
                0x6a => num * 3,
                0x69 => num * 6,
                _ => return Err(format!("Unsupported WoH stage VIF packet {command:08x}")),
            };
            let block = slice(packet, at, size)?;
            at = (at + size + 3) & !3;
            match op {
                0x50 => {
                    material = Some(material.map_or(0, |i| i + 1));
                    if material >= Some(count) {
                        return Err("Stage refers to a missing texture".into());
                    }
                }
                0x6c => {
                    if imm != 0x8000 || num < 2 {
                        return Err("Invalid stage UV packet".into());
                    }
                    coordinates = (2..num)
                        .map(|i| {
                            Ok([
                                float(block, i * 16)?,
                                float(block, i * 16 + 4)?,
                                float(block, i * 16 + 8)?,
                                float(block, i * 16 + 12)?,
                            ])
                        })
                        .collect::<Result<_>>()?;
                }
                0x6a => {
                    if num != coordinates.len() {
                        return Err("Invalid stage color packet".into());
                    }
                    colors = block
                        .chunks_exact(3)
                        .map(|c| c.try_into().unwrap())
                        .collect();
                }
                0x69 => {
                    if num != coordinates.len() + 8 || colors.len() != coordinates.len() {
                        return Err("Invalid stage position packet".into());
                    }
                    let texture = material.ok_or("Stage geometry has no material")?;
                    let mut strip = Vec::new();
                    let mut start = 0;
                    let mut previous_restart = false;
                    for (i, uv) in coordinates.iter().enumerate() {
                        strip.push(Vertex {
                            position: crate::short3(block, i * 6)?.map(f32::from),
                            uv: [uv[0], uv[1]],
                            color: colors[i],
                        });
                        let restart = uv[3] != 0.0;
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
                _ => {}
            }
        }
        dma += 16 + size;
        if tag >> 28 == 6 {
            break;
        }
    }
    if triangles.len() != u32_le(data, 0x2c)? as usize || material != Some(count - 1) {
        return Err("Stage geometry differs from its source counts".into());
    }
    Ok(Area {
        offset: 0,
        triangles,
        textures,
        texture_names,
    })
}
