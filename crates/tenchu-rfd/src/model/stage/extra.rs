use super::*;
use crate::{extra::Prepared, host::Host};
use tenchu_assets::ReadAt;

pub(crate) fn install<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    mesh: u32,
    device: u32,
    map: &Prepared,
    surfaces: &[&crate::extra::Surface],
) -> Result<()> {
    if surfaces.len() > crate::extra::FACES_PER_MESH {
        return Err("Extra-stage area exceeds native mesh capacity".into());
    }
    ram.write(mesh, bytes_of(&device))?;
    ram.write(mesh + 0x18c, b"NONE\0")?;
    for (group, faces) in surfaces.chunks(20_000).enumerate() {
        let mut faces = faces.to_vec();
        // Drawing can group by material; collision retains source ordering.
        faces.sort_by(|a, b| a.texture.cmp(&b.texture));
        let mut vertices = Vec::<u8>::new();
        let mut indices = Vec::<u16>::new();
        let mut parts = Vec::<Part>::new();
        let mut keys = Vec::<&str>::new();
        for face in faces {
            let new_part = parts.last().is_none_or(|p| {
                keys.last().copied() != Some(face.texture.as_str()) || p.vertices >= 30_000
            });
            if new_part {
                let mut name = [0; 32];
                let native = map
                    .texture(&face.texture)
                    .map_or(face.texture.as_str(), |t| t.name());
                name[..native.len()].copy_from_slice(native.as_bytes());
                keys.push(&face.texture);
                parts.push(Part {
                    first: indices.len() as i32,
                    start_vertex: (vertices.len() / 24) as i32,
                    texture: parts.len() as i32,
                    name,
                    cutout: i32::from(map.texture(&face.texture).is_some_and(|t| t.cutout)),
                    low: [f32::INFINITY; 3],
                    high: [f32::NEG_INFINITY; 3],
                    ..Part::zeroed()
                });
            }
            let part = parts.last_mut().unwrap();
            let first = (vertices.len() / 24) as u16;
            if part.indices != 0 {
                indices.push(*indices.last().unwrap());
                indices.push(first);
                // Reset the strip winding for each independently authored face.
                if !(indices.len() - part.first as usize).is_multiple_of(2) {
                    indices.push(first);
                }
            }
            for (i, point) in face.points.iter().enumerate() {
                // Collision and actor state use positive-down Y; native BGM
                // vertex buffers and the rendering camera use positive-up Y.
                let point = [point[0], -point[1], point[2]];
                vertices.extend_from_slice(bytemuck::bytes_of(&point));
                vertices.extend_from_slice(&face.colors[i].to_le_bytes());
                vertices.extend_from_slice(bytemuck::bytes_of(&face.uv[i]));
                for (axis, &value) in point.iter().enumerate() {
                    part.low[axis] = part.low[axis].min(value);
                    part.high[axis] = part.high[axis].max(value);
                }
                indices.push(first + i as u16);
            }
            part.indices = indices.len() as i32 - part.first;
            part.vertices += 3;
        }
        if parts.len() > STRIDE as usize {
            return Err("Too many extra-stage materials".into());
        }
        let vertex_buffer = host.graphics.buffer(ram, vertices.len() as u32)?;
        ram.write(vertex_buffer + 24, &vertices)?;
        let index_buffer = host.graphics.buffer(ram, (indices.len() * 2) as u32)?;
        ram.write(index_buffer + 24, bytemuck::cast_slice(&indices))?;
        let offset = group as u32 * 4;
        for (at, value) in [
            (0x1c8, vertex_buffer),
            (0x1e0, index_buffer),
            (0x2524, (vertices.len() / 24) as u32),
            (0x253c, indices.len() as u32),
            (0x2554, parts.len() as u32),
            (0x25808, parts.len() as u32),
        ] {
            ram.write(mesh + at + offset, bytes_of(&value))?;
        }
        for (i, part) in parts.iter().enumerate() {
            let index = group as u32 * STRIDE + i as u32;
            ram.write(
                mesh + PARTS + index * size_of::<Part>() as u32,
                bytes_of(part),
            )?;
            let path = map
                .texture(keys[i])
                .map_or_else(|| format!("{}.dds", keys[i]), |t| t.path.clone());
            let texture = host.files.texture(&path);
            if map.texture(keys[i]).is_some() && texture == 0 {
                return Err(format!("Extra-stage texture was not loaded: {path}"));
            }
            ram.write(mesh + TEXTURES + index * 4, bytes_of(&texture))?;
            if texture != 0 {
                let format = ram.read::<u32>(texture + 16)?;
                ram.write(mesh + TEXTURES + CAPACITY * 4 + index, &[format as u8])?;
            }
        }
        ram.write(mesh + 0x2520, bytes_of(&(group as u32)))?;
        ram.write(mesh + 0x1bc, bytes_of(&(group as u32 + 1)))?;
    }
    ram.write(mesh + 4, bytes_of(&1u32))
}
