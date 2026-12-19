//! M.CON serves both the model and motion caches. They share the
//! transfer queue, but a mesh keeps the input buffer only through its
//! final upload. A motion keeps its entire bank until the slot closes.
use super::*;
use crate::{
    files::Container,
    host::{Host, op},
};
use pool::Pool;
use tenchu_assets::ReadAt;

struct Entry {
    path: String,
    address: u32,
}

#[derive(Default)]
pub(crate) struct Cache {
    initialized: bool,
    meshes: Vec<Entry>,
    banks: Vec<Entry>,
    pending: Option<(u32, u32)>,
    loader: mesh::Loader,
}

// The comparison length comes from the requested name.
pub(super) fn matches(stored: &str, requested: &str) -> bool {
    stored
        .as_bytes()
        .get(..requested.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(requested.as_bytes()))
}

fn find(entries: &[Entry], name: &str) -> Option<u32> {
    entries
        .iter()
        .find(|e| matches(&e.path, name))
        .map(|e| e.address)
}

fn setup(ram: &mut Memory<'_>, mesh: u32, device: u32) -> Result<()> {
    ram.write(mesh, bytes_of(&device))?;
    ram.write(mesh + 0x32b, &[18])?;
    ram.write(mesh + 0x5a, &[1])?;
    ram.write(mesh + 0x1892, &[1])?;
    ram.write(mesh + 0x18c4, &[1, 1])?;
    ram.write(mesh + 0x18a0, bytes_of(&[0.5f32; 2]))?;
    ram.write(mesh + 0x64, &[1])?;
    ram.write(mesh + 0x10, bytes_of(&math::IDENTITY))
}

fn finish(ram: &mut Memory<'_>, mesh: u32, path: u32) -> Result<()> {
    ram.write(mesh + 0x8c, bytes_of(&path))?;
    let count = ram.read::<u8>(mesh + 0x1890)?;
    if count > 35 {
        return Err("Invalid RFD character bone count".into());
    }
    for i in 0..u32::from(count) {
        let pose = mesh + 0x940 + 112 * i;
        ram.write(pose + 94, bytes_of(&30000i16))?;
        ram.write(pose + 96, &[0, 1])?;
    }
    Ok(())
}

fn primary(ram: &Memory<'_>, mesh: u32) -> Result<u32> {
    let groups = ram.read::<u32>(mesh + 0x88)?;
    if groups == 0 {
        Ok(0)
    } else {
        ram.read(groups + 20)
    }
}

impl<S: ReadAt> Host<S> {
    fn open_mesh(
        &mut self,
        ram: &mut Memory<'_>,
        model: u32,
        name: u32,
        pool: Pool,
    ) -> Result<bool> {
        let path = ram.string(name)?;
        let cache = &mut self.models;
        if cache.pending.is_none() {
            if let Some(source) = find(&cache.meshes, &path) {
                pool.copy(ram, model, source)?;
                return Ok(true);
            }
            if cache.meshes.len() >= 100 {
                return Err("RFD mesh cache full".into());
            }
            cache.pending = self
                .files
                .poll_entry(ram, &mut self.pool, Container::Models, &path)?;
        }
        let Some((data, size)) = cache.pending else {
            return Ok(false);
        };
        if cache.loader.step(
            ram,
            &mut self.graphics,
            &mut self.files.rig,
            [model, data, size, pool.0],
        )? == 0
        {
            return Ok(false);
        }
        self.pool.release(data);
        cache.pending = None;
        cache.meshes.push(Entry {
            path,
            address: model,
        });
        Ok(true)
    }

    fn open_motion(&mut self, ram: &mut Memory<'_>, model: u32, name: u32) -> Result<bool> {
        let path = ram.string(name)?;
        let banks = &mut self.models.banks;
        let data = if let Some(data) = find(banks, &path) {
            data
        } else {
            if banks.len() >= 100 {
                return Err("RFD motion cache full".into());
            }
            let Some((data, _)) =
                self.files
                    .poll_entry(ram, &mut self.pool, Container::Models, &path)?
            else {
                return Ok(false);
            };
            banks.push(Entry {
                path,
                address: data,
            });
            data
        };
        ram.write(model + 0x930, bytes_of(&data))?;
        Ok(true)
    }

    // Slot teardown always passes the force flag, including shared entries.
    fn close_model(&mut self, ram: &mut Memory<'_>, model: u32) -> Result<()> {
        let buffer = primary(ram, model)?;
        if buffer != 0 {
            for (i, entry) in self.models.meshes.iter().enumerate() {
                if primary(ram, entry.address)? == buffer {
                    pool::release_buffers(ram, &mut self.graphics, model)?;
                    self.models.meshes.remove(i);
                    break;
                }
            }
        }
        let data = ram.read::<u32>(model + 0x930)?;
        if data != 0
            && let Some(i) = self
                .models
                .banks
                .iter()
                .position(|bank| bank.address == data)
        {
            self.pool.release(data);
            ram.write(model + 0x930, &[0; 4])?;
            self.models.banks.remove(i);
        }
        pool::release(ram, model)
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Scene {
    pub pool: u32,
    pub cloth: u32,
    pub device: u32,
}

impl<S: ReadAt> Host<S> {
    pub(super) fn open_character(
        &mut self,
        ram: &mut Memory<'_>,
        model: u32,
        path: u32,
        scene: Scene,
        motion: bool,
    ) -> Result<bool> {
        if !motion {
            setup(ram, model, scene.device)?;
        }
        if !self.models.initialized {
            self.files
                .open_archive(ram, &mut self.pool, Container::Models)?;
            cloth::initialize(ram, scene.cloth, scene.device)?;
            self.models.initialized = true;
        }
        if motion {
            return self.open_motion(ram, model, path);
        }
        if !self.open_mesh(ram, model, path, Pool(scene.pool))? {
            return Ok(false);
        }
        finish(ram, model, path)?;
        Ok(true)
    }

    pub(super) fn drop_character(
        &mut self,
        ram: &mut Memory<'_>,
        table: u32,
        id: u32,
    ) -> Result<()> {
        if id >= slots::COUNT {
            return Err("Invalid RFD model slot".into());
        }
        let entry = table + id * slots::SIZE;
        let model = ram.read(entry)?;
        if model != 0 {
            self.close_model(ram, model)?;
        }
        ram.write(entry, &[0; 16])
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match service {
        op::AcquireModel => return Pool(a).acquire(ram),
        op::ReleaseModel => pool::release(ram, a)?,
        op::ReleaseAttachments => pool::release_parts(ram, a)?,
        op::CopyMesh => Pool(c).copy(ram, a, b)?,
        op::OpenModel | op::OpenMotion => {
            return Ok(u32::from(host.open_character(
                ram,
                a,
                b,
                ram.read(c)?,
                service == op::OpenMotion,
            )?));
        }
        op::DropModel => host.drop_character(ram, a, b)?,
        _ => unreachable!(),
    }
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_short_request_reuses_the_first_longer_name() {
        let cache = [
            Entry {
                path: "pl00_00.msh".into(),
                address: 7,
            },
            Entry {
                path: "PL00".into(),
                address: 8,
            },
        ];
        assert_eq!(find(&cache, "PL00"), Some(7));
        assert_eq!(find(&cache, "pl00_00.msh2"), None);
    }
}
