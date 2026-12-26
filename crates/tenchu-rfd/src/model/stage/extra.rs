use super::*;
use crate::{extra::Prepared, host::Host};
use tenchu_assets::ReadAt;

pub(crate) fn install<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    mesh: u32,
    device: u32,
    map: &Prepared,
) -> Result<()> {
    ram.write(mesh, bytes_of(&device))?;
    ram.write(mesh + 0x18c, b"NONE\0")?;
    let mut groups: Vec<Vec<&crate::extra::Surface>> = Vec::new();
    for face in map.surfaces.iter().filter(|s| s.visible) {
        if groups.last().is_none_or(|g| g.len() == 20_000) {
            groups.push(Vec::new());
        }
        groups.last_mut().unwrap().push(face);
    }
    for (group, mut faces) in groups.into_iter().enumerate() {
        // Drawing can group by material; collision retains source ordering.
        faces.sort_by(|a, b| a.texture.cmp(&b.texture));
        let mut vertices = Vec::<u8>::new();
        let mut indices = Vec::<u16>::new();
        let mut parts = Vec::<Part>::new();
        for face in faces {
            let new_part = parts
                .last()
                .is_none_or(|p| label(&p.name) != face.texture.as_bytes() || p.vertices >= 30_000);
            if new_part {
                let mut name = [0; 32];
                name[..face.texture.len()].copy_from_slice(face.texture.as_bytes());
                parts.push(Part {
                    first: indices.len() as i32,
                    start_vertex: (vertices.len() / 24) as i32,
                    texture: parts.len() as i32,
                    name,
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
            let texture = host.files.texture(&format!(
                "{}.dds",
                std::str::from_utf8(label(&part.name))
                    .map_err(|_| "Invalid extra-stage texture name")?
            ));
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
