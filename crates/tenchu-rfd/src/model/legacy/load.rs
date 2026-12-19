//! Packed prop meshes have separate index and vertex buffers. Copies
//! borrow the source buffers and retain their own pool slot.
use super::*;
use crate::files::Files;
use std::mem::offset_of;
use tenchu_assets::ReadAt;

const SIZE: u32 = size_of::<Model>() as u32;
const FILE_COUNT: u32 = 543;
const SLOT: u32 = offset_of!(Model, slot) as u32;

#[derive(serde::Serialize, serde::Deserialize)]
struct Entry {
    name: String,
    source: u32,
    references: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Cache {
    meshes: Vec<Entry>,
    stage_count: u32,
}

fn section(data: &[u8], at: &mut usize, stride: usize) -> Result<(usize, i32)> {
    let count = u32::from_le_bytes(
        data.get(*at..*at + 4)
            .ok_or("Missing RFD mesh count")?
            .try_into()
            .unwrap(),
    );
    let start = *at + 4;
    *at = (count as usize)
        .checked_mul(stride)
        .and_then(|bytes| start.checked_add(bytes))
        .filter(|&end| end <= data.len())
        .ok_or("Truncated RFD mesh section")?;
    Ok((start, count as i32))
}

impl Model {
    fn parse<S: ReadAt>(
        &mut self,
        files: &Files<S>,
        ram: &Memory<'_>,
        base: u32,
        size: u32,
    ) -> Result<[u32; 4]> {
        let normals = match self.mode {
            0 | 2 => true,
            1 => false,
            _ => return Err("Invalid RFD legacy mesh mode".into()),
        };
        (self.stride, self.format) = if normals { (32, 0x112) } else { (24, 0x142) };
        let data = ram.bytes(base, size as usize)?;
        let mut at = 0;
        let (v, vertices) = section(&data, &mut at, self.stride as usize)?;
        let (i, indices) = section(&data, &mut at, 2)?;
        let stride = if normals { 120 } else { 56 };
        let (materials, count) = section(&data, &mut at, stride)?;
        if count > 16 {
            return Err("Too many RFD prop materials".into());
        }
        self.vertex_count = vertices;
        self.index_count = indices;
        self.count = count;
        for (j, record) in data[materials..at].chunks_exact(stride).enumerate() {
            let material = &mut self.materials[j];
            let bytes = bytemuck::bytes_of_mut(material);
            bytes[..52].copy_from_slice(&record[..52]);
            if normals {
                bytes[56..].copy_from_slice(&record[52..]);
                material.diffuse[..3].fill(0.5);
                material.ambient[..3].fill(0.25);
            } else {
                bytes[52..56].copy_from_slice(&record[52..56]);
            }
            let n = material
                .name
                .iter()
                .position(|&b| b == 0)
                .unwrap_or(material.name.len());
            let name = std::str::from_utf8(&material.name[..n])
                .map_err(|_| "Invalid RFD prop texture name")?;
            self.textures[j] = files.texture(&format!("{name}.dds"));
        }
        self.texture_count = count;
        self.owns_buffers = 1;
        Ok([
            base + v as u32,
            base + i as u32,
            vertices as u32 * self.stride,
            indices as u32 * 2,
        ])
    }
}

impl Cache {
    fn find(&mut self, name: &str) -> Option<&mut Entry> {
        self.meshes
            .iter_mut()
            .find(|entry| cache::matches(&entry.name, name))
    }

    fn close(
        &mut self,
        ram: &mut Memory<'_>,
        model: u32,
        force: bool,
        graphics: &mut Graphics,
    ) -> Result<u32> {
        let mut mesh: Model = ram.read(model)?;
        for (i, entry) in self.meshes.iter_mut().enumerate() {
            let vertices = ram.read::<u32>(entry.source + offset_of!(Model, vertices) as u32)?;
            if vertices != mesh.vertices {
                continue;
            }
            if force || mesh.owns_buffers != 0 || entry.references == 1 {
                if mesh.owns_buffers != 0 {
                    graphics.release(ram, mesh.vertices)?;
                    graphics.release(ram, mesh.indices)?;
                    mesh.vertices = 0;
                    mesh.indices = 0;
                }
                mesh.owns_buffers = 0;
                ram.write(model, bytes_of(&mesh))?;
                self.meshes.remove(i);
            } else {
                entry.references -= 1;
            }
            break;
        }
        Ok(1)
    }
}

pub(in crate::model) fn open<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [address, device, path, mode]: [u32; 4],
) -> Result<u32> {
    let mut mesh: Model = ram.read(address)?;
    mesh.device = device;
    mesh.mode = mode as i32;
    let name = ram.string(path)?;
    if !name.is_empty() {
        if let Some(entry) = host.props.find(&name) {
            let slot = mesh.slot;
            mesh = ram.read(entry.source)?;
            mesh.shared = 1;
            mesh.owns_buffers = 0;
            mesh.slot = slot;
            entry.references += 1;
        } else {
            if host.props.meshes.len() >= 200 {
                return Err("RFD prop cache full".into());
            }
            let (file, size) = host.files.legacy_file(ram, &mut host.pool, &name)?;
            let [v, i, vbytes, ibytes] = mesh
                .parse(&host.files, ram, file, size)
                .map_err(|error| format!("{name} · {error}"))?;
            mesh.vertices = host.graphics.upload_buffer(ram, v, vbytes)?;
            mesh.indices = host.graphics.upload_buffer(ram, i, ibytes)?;
            host.pool.release(file);
            host.props.meshes.push(Entry {
                name,
                source: address,
                references: 1,
            });
        }
        mesh.path = path;
    }
    ram.write(address, bytes_of(&mesh))?;
    Ok(1)
}

pub(in crate::model) fn release_stage<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    base: u32,
) -> Result<()> {
    let n = std::mem::take(&mut host.props.stage_count);
    for i in 0..n {
        host.props
            .close(ram, base + i * SIZE, true, &mut host.graphics)?;
    }
    Ok(())
}

pub(in crate::model) fn prop<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    stage: u32,
    base: u32,
    [device, lists, paths, normals]: [u32; 4],
) -> Result<bool> {
    if stage >= 35 {
        return Err("Invalid RFD stage prop list".into());
    }
    let list = ram.read::<u32>(lists + stage * 4)?;
    if list == 0 {
        return Ok(false);
    }
    let n = host.props.stage_count;
    let id = ram.read::<u32>(list + 4 * n)?;
    if id == u32::MAX {
        return Ok(false);
    }
    if id >= FILE_COUNT || n >= 90 {
        return Err("Invalid RFD stage prop".into());
    }
    let path = ram.read::<u32>(paths + id * 4)?;
    let normals = ram.read::<[u32; 7]>(normals)?;
    let mode = u32::from(!normals.contains(&id));
    let address = base + n * SIZE;
    open(host, ram, [address, device, path, mode])?;
    ram.write(address + SLOT, bytes_of(&-1i32))?;
    host.props.stage_count += 1;
    Ok(true)
}

pub(in crate::model) fn acquire(ram: &mut Memory<'_>, pool: u32) -> Result<u32> {
    for i in 0..100 {
        let address = pool + i * SIZE;
        if ram.read::<u32>(address + SLOT)? == 0 {
            ram.write(address + SLOT, bytes_of(&(i + 1)))?;
            return Ok(address);
        }
    }
    Err("RFD prop instance pool exhausted".into())
}

pub(in crate::model) fn release<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    address: u32,
) -> Result<()> {
    host.props.close(ram, address, false, &mut host.graphics)?;
    ram.write(address, bytes_of(&Model::zeroed()))
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, _, _] = args;
    match service {
        op::OpenLegacy => open(host, ram, args),
        op::CloseLegacy => host.props.close(ram, a, b != 0, &mut host.graphics),
        op::LegacyIndex => {
            for i in 0..FILE_COUNT {
                if ram.read::<u32>(b + 4 * i)? == a {
                    return Ok(i);
                }
            }
            Ok(u32::MAX)
        }
        _ => unreachable!(),
    }
}

#[test]
fn section_rejects_truncated_and_overflowing_meshes() {
    let mut file = [0; 28];
    file[..4].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(section(&file, &mut 0, 24).unwrap(), (4, 1));
    assert!(section(&file, &mut 0, 32).is_err());
    assert!(section(&file[..3], &mut 0, 24).is_err());
    file[..4].fill(255);
    assert!(section(&file, &mut 0, 120).is_err());
}
