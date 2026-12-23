//! The free marker belongs to the first record in each slot. Slots can
//! retain data beyond that record after a release.
use super::*;

pub(super) const MODEL: u32 = 0x18f0;
const MODELS: u32 = 128;
const SKELETONS: u32 = MODELS * MODEL;
const BONES: u32 = 35 * 224;
const CHARACTERS: u32 = 40;
const GROUPS: u32 = SKELETONS + CHARACTERS * BONES;
const BATCH: u32 = 5 * material::GROUP_SIZE;
const ATTACHMENTS: u32 = GROUPS + CHARACTERS * BATCH;
const CLOTHS: u32 = 256;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Pool(pub u32);

impl Pool {
    pub fn skeleton(self, ram: &Memory<'_>) -> Result<u32> {
        for i in 0..CHARACTERS {
            let addr = self.0 + SKELETONS + i * BONES;
            if ram.read::<u8>(addr)? == 0 {
                return Ok(addr);
            }
        }
        Err("RFD skeleton pool exhausted".into())
    }

    pub fn groups(self, ram: &Memory<'_>) -> Result<u32> {
        for i in 0..CHARACTERS {
            let addr = self.0 + GROUPS + i * BATCH;
            if ram.read::<i32>(addr + 4)? == 0 {
                return Ok(addr);
            }
        }
        Err("RFD model group pool exhausted".into())
    }

    pub fn attachment(self, ram: &Memory<'_>) -> Result<u32> {
        for i in 0..CLOTHS {
            let addr = self.0 + ATTACHMENTS + i * 0x32c0;
            if ram.read::<i32>(addr + 0x3200)? == 0 {
                return Ok(addr);
            }
        }
        Err("RFD cloth pool exhausted".into())
    }
}

fn clear(ram: &mut Memory<'_>, addr: u32, bytes: usize) -> Result<()> {
    ram.fill(addr, bytes, |out| {
        out.fill(0);
        Ok(())
    })
}

impl Pool {
    pub fn acquire(self, ram: &mut Memory<'_>) -> Result<u32> {
        for i in 0..MODELS {
            let mesh = self.0 + i * MODEL;
            if ram.read::<u32>(mesh)? == 0 && ram.read::<u32>(mesh + 0x930)? == 0 {
                ram.write(mesh + 0x54, &[i as u8])?;
                return Ok(mesh);
            }
        }
        Ok(0)
    }

    pub fn copy(self, ram: &mut Memory<'_>, out: u32, source: u32) -> Result<()> {
        for offset in [0x67, 0x1890, 0x32a, 0x94] {
            let value = ram.read::<u8>(source + offset)?;
            ram.write(out + offset, &[value])?;
        }
        for offset in [0x88, 0x938] {
            let value = ram.read::<u32>(source + offset)?;
            ram.write(out + offset, bytes_of(&value))?;
        }
        let count = attachment_count(ram, out)?;
        for i in 0..count {
            let new = self.attachment(ram)?;
            ram.write(out + 0x98 + 4 * i, bytes_of(&new))?;
            let old = ram.read::<u32>(source + 0x98 + 4 * i)?;
            let bytes = ram.bytes(old, 0x32c0)?.into_owned();
            ram.write(new, &bytes)?;
        }
        Ok(())
    }
}

fn attachment_count(ram: &Memory<'_>, mesh: u32) -> Result<u32> {
    let count = ram.read::<u8>(mesh + 0x94)?;
    if count > 30 {
        return Err("Invalid RFD model attachment count".into());
    }
    Ok(u32::from(count))
}

pub(super) fn release_parts(ram: &mut Memory<'_>, mesh: u32) -> Result<()> {
    for i in 0..attachment_count(ram, mesh)? {
        let addr = ram.read(mesh + 0x98 + 4 * i)?;
        clear(ram, addr, 0x32c0)?;
    }
    Ok(())
}

pub(super) fn release(ram: &mut Memory<'_>, mesh: u32) -> Result<()> {
    if mesh != 0 {
        release_parts(ram, mesh)?;
        clear(ram, mesh, MODEL as usize)?;
    }
    Ok(())
}

pub(super) fn release_buffers(
    ram: &mut Memory<'_>,
    graphics: &mut crate::graphics::Graphics,
    mesh: u32,
) -> Result<()> {
    let textures = ram.read::<u8>(mesh + 0x2f8)?;
    if textures > 32 {
        return Err("Invalid RFD texture count".into());
    }
    for i in 0..u32::from(textures) {
        let addr = mesh + 0x278 + 4 * i;
        graphics.release(ram, ram.read(addr)?)?;
        ram.write(addr, &[0; 4])?;
    }
    for (_, addr) in material::groups(ram, mesh)? {
        let mut g: material::Group = ram.read(addr)?;
        if !(0..=30).contains(&g.buffers) {
            return Err("Invalid RFD key buffer count".into());
        }
        for slot in [&mut g.primary, &mut g.index_buffer, &mut g.secondary]
            .into_iter()
            .chain(&mut g.keys[..g.buffers as usize])
        {
            graphics.release(ram, *slot)?;
            *slot = 0;
        }
        ram.write(addr, bytes_of(&g))?;
    }
    for (offset, count) in [(0x938, 224), (0x88, material::GROUP_SIZE)] {
        let addr = ram.read(mesh + offset)?;
        if addr != 0 {
            clear(ram, addr, count as usize)?;
        }
        ram.write(mesh + offset, &[0; 4])?;
    }
    release_parts(ram, mesh)?;
    ram.write(mesh + 0x94, &[0])?;
    ram.write(mesh + 0x67, &[0])
}

pub(super) const PROPS: u32 = ATTACHMENTS + CLOTHS * 0x32c0;

impl Pool {
    pub(super) fn props(self) -> u32 {
        self.0 + PROPS
    }
}
impl cache::Cache {
    pub(crate) fn reserve(&mut self, ram: &mut Memory<'_>, start: u32, limit: u32) -> Result<u32> {
        // Keep the fixed model tables in the address space shared with
        // animation tasks. The remaining aligned space backs allocations.
        let size = (PROPS + 100 * legacy::STRIDE).next_multiple_of(16);
        let end = start
            .checked_add(size)
            .filter(|&end| end <= limit)
            .ok_or("RFD model tables exceed memory")?;
        clear(ram, start, size as usize)?;
        self.pool = Pool(start);
        Ok(end)
    }
}
