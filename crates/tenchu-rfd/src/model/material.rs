//! S4 split-key groups share the first material's identity and bit mask.
use super::*;

pub(super) const GROUP_SIZE: u32 = 2792;
pub(super) const MATERIALS: u32 = 512;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Group {
    pub indices: i32,
    pub vertices: i32,
    pub count: i32,
    pub buffers: i32,
    pub variants: u32,
    pub primary: u32,
    pub secondary: u32,
    pub index_buffer: u32,
    pub keys: [u32; 30],
    pub textures: [[u32; 30]; 3],
    pub materials: [Material; 30],
}

#[derive(Default, Clone, Copy, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Material {
    pub first_index: u16,
    pub primitives: u16,
    pub first_vertex: u32,
    pub vertices: i32,
    reserved: u8,
    pub option: i8,
    pub split: i8,
    pub hidden: i8,
    pub cull: i8,
    reserved1: [u8; 3],
    pub variant: i8,
    reserved2: u8,
    pub strip: i8,
    pub(super) name: [u8; 16],
    pub texture: [u8; 32],
    reserved3: u8,
    pub keys: u32,
}

pub(super) fn label(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len())]
}

impl Material {
    pub(super) fn matches(&self, name: &[u8]) -> bool {
        label(&self.name) == name
    }

    fn supports(&self, key: i32) -> bool {
        self.keys & 1u32.wrapping_shl(key as u32) != 0
    }
}

pub(super) fn groups(
    ram: &Memory<'_>,
    mesh: u32,
) -> Result<impl Iterator<Item = (u32, u32)> + use<>> {
    let count = ram.read::<i8>(mesh + 0x67)?.max(0) as u32;
    let base = ram.read::<u32>(mesh + 0x88)?;
    if count > 30 {
        return Err("Invalid RFD model group count".into());
    }
    Ok((0..if base == 0 { 0 } else { count }).map(move |i| (i, base + i * GROUP_SIZE)))
}

pub(super) fn cloth_texture(ram: &Memory<'_>, mesh: u32) -> Result<u32> {
    let set = ram.read::<u8>(mesh + 0x329)?;
    let mut texture = 0;
    // Search stops at the first Cloth material in each group. Later
    // matching groups still override the previous texture.
    for (_, group) in groups(ram, mesh)? {
        let count = ram.read::<i32>(group + 8)?;
        if count > 30 {
            return Err("Invalid RFD material count".into());
        }
        for j in 0..count.max(0) as u32 {
            let at = group + MATERIALS + j * size_of::<Material>() as u32;
            if ram.read::<Material>(at)?.matches(b"Cloth") {
                if set >= 3 {
                    return Err("Invalid RFD model texture set".into());
                }
                texture = ram.read::<u32>(group + 152 + (u32::from(set) * 30 + j) * 4)?;
                break;
            }
        }
    }
    crate::Device::texture(ram, texture)
}

pub(super) fn has(
    ram: &Memory<'_>,
    mesh: u32,
    name: &[u8],
    variant: i32,
    key: i32,
) -> Result<bool> {
    for (_, group) in groups(ram, mesh)? {
        let material = ram.read::<Material>(group + MATERIALS)?;
        if (variant == -1 || variant == i32::from(material.variant))
            && material.matches(name)
            && (material.supports(key) || key == -1)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn blend(
    ram: &mut Memory<'_>,
    mesh: u32,
    name: &[u8],
    from: i32,
    to: i32,
    weight: f32,
) -> Result<()> {
    for (i, group) in groups(ram, mesh)? {
        let material = ram.read::<Material>(group + MATERIALS)?;
        if material.matches(name) && material.supports(from) && material.supports(to) {
            ram.write(
                mesh + 0x110 + i * 12,
                bytes_of(&[from as u32, to as u32, weight.to_bits()]),
            )?;
            break;
        }
    }
    Ok(())
}

pub(super) fn option(ram: &mut Memory<'_>, mesh: u32, name: &[u8], value: u8) -> Result<()> {
    for (_, group) in groups(ram, mesh)? {
        let count = ram.read::<i32>(group + 8)?;
        if count > 30 {
            return Err("Invalid RFD material count".into());
        }
        for j in 0..count {
            let at = group + MATERIALS + j as u32 * size_of::<Material>() as u32;
            if ram.read::<Material>(at)?.matches(name) {
                ram.write(at + 13, &[value])?;
            }
        }
    }
    Ok(())
}

#[test]
fn wildcard_lookup_and_wrapped_key_indices_are_different() {
    let mut material = Material::zeroed();
    material.keys = 0x80000002;
    assert!(material.supports(-1));
    assert!(material.supports(33));
    material.keys = 2;
    assert!(!material.supports(-1));
}
