use super::{float, texture};
use crate::{ReadAt, Result, disc::Disc, slice, u32_le};

const SIGNATURE: &[u8] = b"Activision PS2 MDL V.00";

pub struct Stage {
    pub id: u8,
    pub areas: Vec<Area>,
    pub regions: Vec<Region>,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Area {
    pub offset: usize,
    pub triangles: Vec<Triangle>,
    pub textures: Vec<texture::Image>,
    pub texture_names: Vec<String>,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Triangle {
    pub vertices: [Vertex; 3],
    pub texture: usize,
    pub translucent: bool,
}

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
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
    load_selected(disc, id, None)
}

pub fn load_region(disc: &Disc<impl ReadAt>, id: u8, region: usize) -> Result<Stage> {
    load_selected(disc, id, Some(region))
}

pub fn catalogue(disc: &Disc<impl ReadAt>, id: u8) -> Result<Vec<Region>> {
    Ok(source(disc, id)?.regions)
}

struct Source {
    bytes: Vec<u8>,
    offsets: Vec<usize>,
    regions: Vec<Region>,
}

fn source(disc: &Disc<impl ReadAt>, id: u8) -> Result<Source> {
    if id > 26 {
        return Err("Invalid Wrath of Heaven stage".into());
    }
    let executable = super::executable(disc)?;
    let bytes = super::read(disc, &format!("STG/STG{id:02}.SMP"), 96 * 1024 * 1024)?;
    let offsets: Vec<_> = bytes
        .windows(SIGNATURE.len())
        .enumerate()
        .filter_map(|(i, data)| (i.is_multiple_of(16) && data == SIGNATURE).then_some(i))
        .collect();
    if offsets.is_empty() || offsets.len() > 64 {
        return Err("Invalid WoH stage model catalogue".into());
    }
    let regions = regions(&executable, &bytes, id, &offsets)?;
    Ok(Source {
        bytes,
        offsets,
        regions,
    })
}

fn load_selected(disc: &Disc<impl ReadAt>, id: u8, selected: Option<usize>) -> Result<Stage> {
    let Source {
        bytes,
        offsets,
        mut regions,
    } = source(disc, id)?;
    if let Some(index) = selected {
        regions = vec![
            regions
                .get(index)
                .ok_or("Missing Wrath of Heaven area")?
                .clone(),
        ];
    }
    let mut areas = Vec::new();
    let mut remap = vec![0; offsets.len()];
    for (index, &offset) in offsets.iter().enumerate() {
        if selected.is_some()
            && !regions
                .iter()
                .any(|r| r.layers.iter().any(|l| l.area == index))
        {
            continue;
        }
        let end = offsets.get(index + 1).copied().unwrap_or(bytes.len());
        let mut area =
            area(&bytes[offset..end]).map_err(|e| format!("WoH stage {id}, area {index}: {e}"))?;
        area.offset = offset;
        remap[index] = areas.len();
        areas.push(area);
    }
    for region in &mut regions {
        for layer in &mut region.layers {
            layer.area = remap[layer.area];
        }
    }
    Ok(Stage { id, areas, regions })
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
    let mut translucent = false;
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
                    // GIFtag PRIM starts at bit 47; ABE is bit 6 of PRIM.
                    translucent = u32_le(block, 20)? & (1 << 21) != 0;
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
                            if (i - start) & 1 == 0 {
                                vertices.swap(0, 1);
                            }
                            triangles.push(Triangle {
                                vertices,
                                texture,
                                translucent,
                            });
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

#[derive(Clone, Debug)]
pub struct Region {
    pub variant: u32,
    pub layers: Vec<Layer>,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub area: usize,
    pub kind: u16,
}

fn regions(executable: &[u8], data: &[u8], id: u8, models: &[usize]) -> Result<Vec<Region>> {
    let pointer = |at| u32_le(super::address(executable, at, 4)?, 0).map(|n| n as usize);
    let descriptor = pointer(0x412f20 + usize::from(id) * 4)?;
    let table = pointer(descriptor + 8)?;
    let mut end = descriptor;
    for hero in 0..3 {
        let allocation = pointer(descriptor + hero * 16 + 12)?;
        if allocation > table {
            end = end.min(allocation);
        }
    }
    let count = end
        .checked_sub(table)
        .filter(|n| n.is_multiple_of(16))
        .ok_or("Invalid WoH geometry table")?
        / 16;
    if count == 0 || count > 64 {
        return Err("Invalid WoH geometry table length".into());
    }
    let mut regions = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for index in 0..count {
        let row = super::address(executable, table + index * 16, 16)?;
        let (slot, offset, size, variant) = (
            u32_le(row, 0)?,
            u32_le(row, 4)? as usize,
            u32_le(row, 8)? as usize,
            u32_le(row, 12)?,
        );
        if slot > 15 || offset.checked_add(size).is_none_or(|end| end > data.len()) || variant > 99
        {
            break;
        }
        if size == 0 {
            continue;
        }
        if size < 16 {
            return Err("Invalid WoH geometry segment size".into());
        }
        let group = slice(data, offset, size)?;
        let count = u32_le(group, 0)? as usize;
        if count == 0 || count > 32 {
            break;
        }
        let mut layers = Vec::new();
        for i in 0..count {
            let at = offset + u32_le(group, 8 + i * 8)? as usize;
            let index = models
                .iter()
                .position(|&m| m == at)
                .ok_or("WoH region references a missing model")?;
            layers.push(Layer {
                area: index,
                kind: (u32_le(group, 12 + i * 8)? >> 16) as u16,
            });
        }
        if seen.insert(offset) {
            regions.push(Region { variant, layers });
        }
    }
    if regions.is_empty() {
        return Err("Missing WoH stage regions".into());
    }
    Ok(regions)
}
