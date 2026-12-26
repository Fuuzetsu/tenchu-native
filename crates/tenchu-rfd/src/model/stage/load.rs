//! The stage archive streams one group at a time. Vertex uploads are
//! split across game ticks even when the host already has all the bytes.
use super::*;
use crate::{files::Container, host::Host};
use tenchu_assets::ReadAt;

#[derive(Default, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Start,
    Textures,
    Read,
    Header,
    Vertices,
    Indices,
    Parts,
    Bind,
    Release,
    Finish,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Loader {
    phase: Phase,
    group: u32,
    path: String,
    file: u32,
    data: u32,
    remaining: u32,
    uploaded: u32,
    #[cfg(feature = "gpu")]
    pub(super) foliage: foliage::Foliage,
}

impl Loader {
    fn take(&mut self, bytes: u32) -> Result<u32> {
        let start = self.data;
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or("Truncated RFD stage mesh")?;
        self.data = start
            .checked_add(bytes)
            .ok_or("Invalid RFD stage mesh address")?;
        Ok(start)
    }

    fn count(&mut self, ram: &Memory<'_>, stride: u32) -> Result<u32> {
        let count = ram.read::<u32>(self.take(4)?)?;
        if count > self.remaining / stride {
            return Err("Truncated RFD stage section".into());
        }
        Ok(count)
    }

    fn step<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        [mesh, device, name, root]: [u32; 4],
    ) -> Result<u32> {
        let offset = 4 * self.group;
        match self.phase {
            Phase::Start | Phase::Textures => {
                if matches!(self.phase, Phase::Start) {
                    if ram.read::<u32>(mesh + 4)? != 0 {
                        return Ok(1);
                    }
                    let mut path = ram.string(root)?;
                    path.push_str(&ram.string(name)?);
                    if let Some(dot) = path.rfind('.') {
                        path.truncate(dot)
                    }
                    path.push_str(".con");
                    if path.len() >= 256 {
                        return Err("RFD stage texture path too long".into());
                    }
                    ram.write(mesh, bytes_of(&device))?;
                    ram.write(mesh + 0x8c, path.as_bytes())?;
                    ram.write(mesh + 0x8c + path.len() as u32, &[0])?;
                    self.path = path;
                    self.phase = Phase::Textures;
                }
                if host.load_group(ram, &self.path, false)? {
                    self.group = 0;
                    self.path.clear();
                    self.phase = Phase::Read;
                }
            }
            Phase::Read => {
                if self.path.is_empty() {
                    if self.group == 0 {
                        ram.write(mesh + 0x1bc, &[0; 4])?;
                    }
                    self.path = ram.string(root)?;
                    self.path.push_str(&ram.string(name)?);
                    if let Some(dot) = self.path.rfind('.') {
                        self.path
                            .replace_range(dot.., &format!("_0{}.bgm", self.group));
                    }
                }
                if let Some((file, size)) =
                    host.files
                        .poll_entry(ram, &mut host.pool, Container::Geometry, &self.path)?
                {
                    self.file = file;
                    self.data = file;
                    self.remaining = size;
                    self.phase = Phase::Header;
                }
            }
            Phase::Header => {
                if self.group == 0 {
                    let name = ram.read::<[u8; 32]>(self.take(32)?)?;
                    let last = ram.read::<u32>(self.take(4)?)?;
                    if last >= 6 {
                        return Err("Invalid RFD stage group count".into());
                    }
                    ram.write(mesh + 0x18c, &name)?;
                    ram.write(mesh + 0x2520, bytes_of(&last))?;
                }
                self.uploaded = 0;
                self.phase = Phase::Vertices;
            }
            Phase::Vertices => {
                if self.uploaded == 0 {
                    let count = self.count(ram, 24)?;
                    let buffer = host.graphics.buffer(ram, count * 24)?;
                    ram.write(mesh + 0x2524 + offset, bytes_of(&count))?;
                    ram.write(mesh + 0x1c8 + offset, bytes_of(&buffer))?;
                }
                let buffer = ram.read::<u32>(mesh + 0x1c8 + offset)?;
                let total = ram.read::<u32>(mesh + 0x2524 + offset)?;
                let n = (total - self.uploaded).min(8192);
                let start = self.take(n * 24)?;
                let vertices = ram.bytes(start, n as usize * 24)?.into_owned();
                ram.write(buffer + 24 + self.uploaded * 24, &vertices)?;
                self.uploaded += n;
                ram.write(mesh + 0x1b8, bytes_of(&self.uploaded))?;
                if self.uploaded == total {
                    self.phase = Phase::Indices
                }
            }
            Phase::Indices => {
                let count = self.count(ram, 2)?;
                let buffer = host
                    .graphics
                    .upload_buffer(ram, self.take(count * 2)?, count * 2)?;
                ram.write(mesh + 0x253c + offset, bytes_of(&count))?;
                ram.write(mesh + 0x1e0 + offset, bytes_of(&buffer))?;
                self.phase = Phase::Parts;
            }
            Phase::Parts => {
                let size = size_of::<Part>() as u32;
                let count = self.count(ram, size)?;
                let base = self.group * STRIDE;
                if count > CAPACITY - base {
                    return Err("Too many RFD stage parts".into());
                }
                let bytes = count * size;
                let parts = ram.bytes(self.take(bytes)?, bytes as usize)?.into_owned();
                ram.write(mesh + 0x25808 + offset, bytes_of(&count))?;
                ram.write(mesh + PARTS + base * size, &parts)?;
                self.phase = Phase::Bind;
            }
            Phase::Bind => {
                let count = ram.read::<u32>(mesh + 0x25808 + offset)?;
                let animated = ram.read::<[u8; 32]>(mesh + 0x18c)?;
                let animated = label(&animated);
                let mut texture = 0;
                for j in 0..count {
                    let i = self.group * STRIDE + j;
                    let part: Part = ram.read(mesh + PARTS + i * size_of::<Part>() as u32)?;
                    let name = match label(&part.name) {
                        b"0kusa_anim" | b"zsusuki" | b"yajirusi" => {
                            (animated != b"NONE").then_some(animated)
                        }
                        name => Some(name),
                    };
                    if let Some(name) = name {
                        let name = std::str::from_utf8(name)
                            .map_err(|_| "Invalid RFD stage texture name")?;
                        texture = host.files.texture(&format!("{name}.dds"));
                    }
                    ram.write(mesh + TEXTURES + i * 4, bytes_of(&texture))?;
                    if texture != 0 {
                        #[cfg(feature = "gpu")]
                        self.foliage.collect(
                            ram,
                            mesh,
                            offset,
                            &part,
                            Device::texture(ram, texture)?,
                        )?;
                        let format = ram.read::<u32>(texture + 16)?;
                        ram.write(mesh + TEXTURES + CAPACITY * 4 + i, &[format as u8])?;
                    }
                }
                ram.write(mesh + 0x2554 + offset, bytes_of(&count))?;
                self.group += 1;
                ram.write(mesh + 0x1bc, bytes_of(&self.group))?;
                self.phase = Phase::Release;
            }
            Phase::Release => {
                host.pool.release(self.file);
                self.path.clear();
                self.phase = if self.group > ram.read::<u32>(mesh + 0x2520)? {
                    Phase::Finish
                } else {
                    Phase::Read
                };
            }
            Phase::Finish => {
                ram.write(mesh + 4, bytes_of(&1u32))?;
                self.phase = Phase::Start;
                return Ok(1);
            }
        }
        Ok(0)
    }
}

pub(crate) fn open<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    args: [u32; 4],
) -> Result<u32> {
    let mut loader = std::mem::take(&mut host.scenery);
    let result = loader.step(host, ram, args);
    host.scenery = loader;
    result
}

pub(crate) fn close<S: ReadAt>(host: &mut Host<S>, ram: &mut Memory<'_>, mesh: u32) -> Result<u32> {
    if ram.read::<u32>(mesh + 4)? == 0 {
        return Ok(1);
    }
    #[cfg(feature = "gpu")]
    host.scenery.foliage.release(mesh);
    let group = ram.string(mesh + 0x8c)?;
    if !group.is_empty() {
        host.release_group(ram, &group)?;
    }
    let last = ram.read::<u32>(mesh + 0x2520)?;
    if last >= 6 {
        return Err("Invalid RFD stage group count".into());
    }
    for i in 0..=last {
        for a in [mesh + 0x1c8 + i * 4, mesh + 0x1e0 + i * 4] {
            host.graphics.release(ram, ram.read(a)?)?;
            ram.write(a, &[0; 4])?;
        }
    }
    ram.write(mesh + 4, &[0; 4])?;
    Ok(1)
}

#[test]
fn truncated_stage_buffer_cannot_extend_into_the_next_file() {
    let mut loader = Loader {
        data: 1024,
        remaining: 20,
        ..Loader::default()
    };
    assert!(loader.take(24).is_err());
    assert_eq!(loader.take(20), Ok(1024));
    assert!(loader.take(1).is_err());
}
