//! One S4 file is in flight. Each group needs four calls, then one
//! final call loads the skeleton, attachments and all embedded textures.
use super::*;
use crate::graphics::Graphics;
use material::{Group, Material, label};
use pool::Pool;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Loader {
    offset: u32,
    group: u32,
    vertices: u32,
    source: u32,
    primary: u32,
    secondary: u32,
    indices: u32,
    index_buffer: u32,
    count: usize,
    materials: [Material; 30],
}

struct File<'a> {
    base: u32,
    size: u32,
    load: &'a mut Loader,
}

impl File<'_> {
    fn take(&mut self, bytes: u32) -> Result<u32> {
        let start = self.load.offset;
        self.load.offset = start
            .checked_add(bytes)
            .filter(|&end| end <= self.size)
            .ok_or("Truncated RFD character mesh")?;
        Ok(self.base + start)
    }

    fn count(&mut self, ram: &Memory<'_>, limit: u32) -> Result<u32> {
        let n = ram.read(self.take(4)?)?;
        if n > limit {
            return Err(format!(
                "Invalid RFD character section count {n} (maximum {limit})"
            ));
        }
        Ok(n)
    }

    fn geometry(
        &mut self,
        graphics: &mut Graphics,
        ram: &mut Memory<'_>,
        palette: Option<u16>,
    ) -> Result<()> {
        let load = &mut *self.load;
        let count = load.vertices;
        let stride = if palette.is_some() { 20 } else { 32 };
        let buffer = graphics.buffer(ram, count * stride)?;
        let span = ram.bytes(load.source, (count * 52) as usize)?.into_owned();
        ram.fill(buffer + 24, (count * stride) as usize, |bytes| {
            for (src, dst) in span
                .chunks_exact(52)
                .zip(bytes.chunks_exact_mut(stride as usize))
            {
                if let Some(base) = palette {
                    let joints: [u16; 4] = bytemuck::pod_read_unaligned(&src[44..]);
                    let registers = joints.map(|n| base.wrapping_add(n.wrapping_mul(3)));
                    dst[..8].copy_from_slice(bytes_of(&registers));
                    dst[8..].copy_from_slice(&src[32..44]);
                } else {
                    dst.copy_from_slice(&src[..32]);
                }
            }
            Ok(())
        })?;
        if palette.is_none() {
            load.primary = buffer;
        } else {
            load.secondary = buffer;
        }
        Ok(())
    }

    fn step(
        &mut self,
        ram: &mut Memory<'_>,
        graphics: &mut Graphics,
        rig: &mut Rig,
        pool: Pool,
        mesh: u32,
    ) -> Result<u32> {
        let [phase, group, vertex] = ram.read::<[u8; 3]>(mesh + 0x61)?;
        if phase == 0 {
            *self.load = Loader::default();
            let count = self.count(ram, 5)?;
            if count == 0 {
                return Err("Empty RFD character mesh".into());
            }
            ram.write(mesh + 0x67, &[count as u8])?;
            let groups = pool.groups(ram)?;
            ram.write(mesh + 0x88, bytes_of(&groups))?;
            ram.write(mesh + 0x61, &[1])?;
        }
        if phase == 2 {
            self.finish(ram, graphics, rig, pool, mesh)?;
            ram.write(mesh + 0x61, &[0; 3])?;
            ram.write(mesh + 0x5f, &[1])?;
            return Ok(1);
        }
        match (group, vertex) {
            (0, 0) => {
                let count = self.count(ram, self.size / 52)?;
                self.load.vertices = count;
                self.load.source = self.take(count * 52)?;
                self.geometry(graphics, ram, None)?;
                ram.write(mesh + 0x63, &[2])?;
            }
            (0, 2) => {
                let base = ram.read::<i8>(mesh + 0x32b)? as u16;
                self.geometry(graphics, ram, Some(base))?;
                ram.write(mesh + 0x63, &[3])?;
            }
            (0, 3) => {
                let indices = self.count(ram, self.size / 2)?;
                let source = self.take(indices * 2)?;
                self.load.indices = indices;
                self.load.index_buffer = graphics.upload_buffer(ram, source, indices * 2)?;
                let n = self.count(ram, 30)? as usize;
                let bytes = n * size_of::<Material>();
                let materials = ram.bytes(self.take(bytes as u32)?, bytes)?;
                bytemuck::cast_slice_mut(&mut self.load.materials[..n]).copy_from_slice(&materials);
                self.load.count = n;
                ram.write(mesh + 0x62, &[1, 0])?;
            }
            (1, 0) => {
                let groups = ram.read::<u32>(mesh + 0x88)?;
                self.load.bind(
                    ram,
                    graphics,
                    groups + self.load.group * material::GROUP_SIZE,
                )?;
                self.load.group += 1;
                let done = self.load.group >= u32::from(ram.read::<u8>(mesh + 0x67)?);
                ram.write(mesh + 0x61, &[if done { 2 } else { 1 }, 0])?;
            }
            _ => return Err("Invalid RFD vertex loading phase".into()),
        }
        Ok(0)
    }

    fn finish(
        &mut self,
        ram: &mut Memory<'_>,
        graphics: &mut Graphics,
        rig: &mut Rig,
        pool: Pool,
        mesh: u32,
    ) -> Result<()> {
        let bones = self.count(ram, 35)?;
        let skeleton = pool.skeleton(ram)?;
        ram.write(mesh + 0x1890, &[bones as u8])?;
        ram.write(mesh + 0x938, bytes_of(&skeleton))?;
        rig.load(ram, mesh, self.take(272 * bones)?)?;

        let count = self.count(ram, 30)?;
        ram.write(mesh + 0x94, &[count as u8])?;
        for i in 0..count {
            let part = pool.attachment(ram)?;
            ram.write(mesh + 0x98 + 4 * i, bytes_of(&part))?;
            cloth::load(ram, part, self.take(cloth::ATTACHMENT_BYTES)?)?;
        }

        self.take(4)?;
        let count = self.count(ram, 32)?;
        ram.write(mesh + 0x2f8, &[count as u8])?;
        let mut files = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let size = ram.read::<u32>(self.take(4)?)?;
            let name = ram.read::<[u8; 32]>(self.take(32)?)?;
            files.push((name, size));
        }
        for (i, (_, slot)) in files.iter_mut().enumerate() {
            let bytes = *slot;
            *slot = graphics.upload(ram, self.take(bytes)?, bytes, None)?;
            ram.write(mesh + 0x278 + 4 * i as u32, bytes_of(slot))?;
        }
        let folders = ram.read::<[[u8; 16]; 3]>(mesh + 0x2f9)?;
        let mut path = Vec::with_capacity(64);
        for (_, addr) in material::groups(ram, mesh)? {
            let mut group: Group = ram.read(addr)?;
            for (i, mat) in group.materials[..group.count as usize].iter().enumerate() {
                for (textures, folder) in group.textures.iter_mut().zip(&folders) {
                    path.clear();
                    if folder[0] != 0 {
                        path.extend_from_slice(label(folder));
                        path.push(b'\\');
                    }
                    path.extend_from_slice(label(&mat.texture));
                    path.extend_from_slice(b".dds");
                    if let Some((_, tex)) = files
                        .iter()
                        .find(|(name, _)| label(name).eq_ignore_ascii_case(&path))
                    {
                        textures[i] = *tex;
                    }
                }
            }
            ram.write(addr, bytes_of(&group))?;
        }
        Ok(())
    }
}

impl Loader {
    fn bind(&mut self, ram: &mut Memory<'_>, graphics: &mut Graphics, addr: u32) -> Result<()> {
        let mut group = Group {
            indices: self.indices as i32,
            vertices: self.vertices as i32,
            count: self.count as i32,
            primary: self.primary,
            secondary: self.secondary,
            index_buffer: self.index_buffer,
            textures: ram.read(addr + std::mem::offset_of!(Group, textures) as u32)?,
            ..Group::zeroed()
        };
        if self.materials[0].split != 0 {
            let mut sum = 0i32;
            for m in &mut self.materials[..self.count] {
                m.option = 1;
                sum = sum
                    .checked_add(m.vertices)
                    .ok_or("Invalid RFD split mesh size")?;
            }
            if sum <= 0 || sum > group.vertices {
                return Err("Invalid RFD vertices per key".into());
            }
            let keys = group.vertices / sum;
            let mask = self.materials[0].keys;
            group.buffers = (32 - mask.leading_zeros()) as i32;
            if keys > 30 || group.buffers > 30 {
                return Err("Too many RFD animation keys".into());
            }
            group.vertices /= keys;
            let bytes = group.vertices as u32 * 32;
            for i in 0..keys as u32 {
                group.keys[i as usize] =
                    graphics.upload_buffer(ram, self.primary + 24 + i * bytes, bytes)?;
            }
            // Expand compact keys back into slots selected by the first material.
            let packed = group.keys;
            let mut src = packed.into_iter();
            for i in 0..group.buffers {
                group.keys[i as usize] = if mask & (1 << i) != 0 {
                    src.next().unwrap_or(0)
                } else {
                    0
                };
            }
        }
        // Unused entries keep the preceding group's values. They participate
        // in the variant mask, even when only one material will be drawn.
        group.materials = self.materials;
        for m in &mut group.materials {
            group.variants |= 1u32.wrapping_shl(m.variant as u32);
            if m.hidden != 0 || m.matches(b"Cloth") {
                m.option = 0;
            }
        }
        ram.write(addr, bytes_of(&group))
    }

    pub(crate) fn step(
        &mut self,
        ram: &mut Memory<'_>,
        graphics: &mut Graphics,
        rig: &mut Rig,
        [mesh, base, size, pool]: [u32; 4],
    ) -> Result<u32> {
        base.checked_add(size)
            .ok_or("Invalid RFD character file range")?;
        File {
            base,
            size,
            load: self,
        }
        .step(ram, graphics, rig, Pool(pool), mesh)
    }
}
