//! A group is a prefix in T.CON. The draw queue resolves its slots by
//! basename, so groups referring to the same name share one live texture.
use super::{
    Container, Files,
    media::{Archive, CHUNK, normalize},
    queue::Transfer,
};
use crate::{
    graphics::Device,
    host::{Host, Memory},
    pool::Pool,
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{
    ReadAt, Result,
    darkness::{
        archive::{self, Member},
        texture,
    },
};

const SLOTS: usize = 512;
const TEXTURES: Container = Container::Textures;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Cache {
    names: Vec<String>,
    slots: Vec<Option<Slot>>,
    batch: Option<Batch>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Slot {
    name: String,
    references: u32,
    address: u32,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Batch {
    data: u32,
    first: usize,
    remaining: usize,
    count: usize,
    size: u32,
    phase: Phase,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Phase {
    Plan,
    Read,
    Poll(u32),
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Binding {
    slot: u32,
    id: u32,
    data: u32,
    size: u32,
    width: u32,
    height: u32,
}

fn leaf(name: &str) -> &str {
    name.rsplit('/').find(|s| !s.is_empty()).unwrap_or("")
}

impl Cache {
    pub fn new(exe: &[u8]) -> Result<Self> {
        Ok(Self {
            names: texture::slot_names(exe)?,
            slots: Vec::new(),
            batch: None,
        })
    }

    fn id(&self, name: &str) -> u32 {
        self.names.iter().position(|s| s == name).unwrap_or(0) as u32
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.slots.iter().position(|s| {
            s.as_ref()
                .is_some_and(|slot| slot.name.eq_ignore_ascii_case(name))
        })
    }

    fn retain(&mut self, name: &str) -> Result<(u32, bool)> {
        if let Some(index) = self.find(name) {
            self.slots[index].as_mut().unwrap().references += 1;
            return Ok((index as u32, false));
        }
        let index = self
            .slots
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.slots.len());
        if index == SLOTS {
            return Err("No free RFD texture slot".into());
        }
        if index == self.slots.len() {
            self.slots.push(None);
        }
        self.slots[index] = Some(Slot {
            name: name.into(),
            references: 1,
            address: 0,
        });
        Ok((index as u32, true))
    }

    fn release(&mut self, name: &str) -> Option<(u32, u32)> {
        let index = self.find(name)?;
        let slot = self.slots[index].as_mut()?;
        slot.references -= 1;
        if slot.references != 0 {
            return None;
        }
        let address = slot.address;
        self.slots[index] = None;
        Some((self.id(name), address))
    }

    fn register(&mut self, dir: &Archive, batch: &Batch, group: &str) -> Result<Vec<Binding>> {
        let members = &dir.files[batch.first..batch.first + batch.count];
        let mut bindings = Vec::with_capacity(batch.count);
        for file in members {
            let name = leaf(&file.name);
            let (slot, new) = self.retain(name)?;
            let [width, height] = dir
                .find(&format!("{group}/{name}"))
                .and_then(|m| m.dimensions)
                .ok_or_else(|| format!("Missing texture dimensions for {group}/{name}"))?;
            bindings.push(Binding {
                slot,
                id: self.id(name),
                data: if new {
                    batch.data + (file.offset - members[0].offset)
                } else {
                    0
                },
                size: file.size,
                width: u32::from(width),
                height: u32::from(height),
            });
        }
        Ok(bindings)
    }
}

impl Batch {
    fn begin(
        files: &[Member],
        group: &str,
        sync: bool,
        pool: &mut Pool,
        ram: &mut Memory<'_>,
    ) -> Result<Self> {
        let mut first = None;
        let mut remaining = 0;
        let mut sum = 0;
        for (i, file) in files
            .iter()
            .enumerate()
            .filter(|(_, m)| m.name.starts_with(group))
        {
            first.get_or_insert(i);
            remaining += 1;
            sum += file.size;
        }
        let size = if sync { sum } else { CHUNK };
        let data = if size == 0 {
            0
        } else {
            pool.buffer(ram, size)?
        };
        Ok(Self {
            first: first.unwrap_or(0),
            remaining,
            data,
            count: 0,
            size: 0,
            phase: Phase::Plan,
        })
    }

    fn plan(&mut self, files: &[Member], limit: u32) -> Result<()> {
        self.count = 0;
        self.size = 0;
        for file in &files[self.first..self.first + self.remaining] {
            if self.size + file.size > limit {
                break;
            }
            self.size += file.size;
            self.count += 1;
        }
        if self.count == 0 {
            return Err("RFD texture is larger than the batch buffer".into());
        }
        self.phase = Phase::Read;
        Ok(())
    }

    fn decode(&self, files: &[Member], ram: &mut Memory<'_>) -> Result<()> {
        ram.edit(self.data, self.size, |bytes| {
            let mut at = 0;
            for file in &files[self.first..self.first + self.count] {
                let end = at + file.size as usize;
                archive::unmask(&mut bytes[at..end], !file.size);
                at = end;
            }
            Ok(())
        })
    }
}

impl<S: ReadAt> Files<S> {
    pub(crate) fn texture(&self, name: &str) -> u32 {
        self.textures
            .find(name)
            .and_then(|i| self.textures.slots[i].as_ref())
            .map_or(0, |s| s.address)
    }

    fn release_textures(&mut self, path: &str) -> Vec<(u32, u32)> {
        let path = normalize(path);
        let group = leaf(&path);
        self.archives[&TEXTURES]
            .files
            .iter()
            .filter(|m| m.name.starts_with(group))
            .filter_map(|m| self.textures.release(leaf(&m.name)))
            .collect()
    }

    fn load_textures(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        path: &str,
        sync: bool,
    ) -> Result<Option<Vec<Binding>>> {
        let path = normalize(path);
        let group = leaf(&path);
        let files = &self.archives[&TEXTURES].files;
        let mut batch = if let Some(batch) = self.textures.batch.take() {
            batch
        } else {
            let batch = Batch::begin(files, group, sync, pool, ram)?;
            if !sync {
                self.textures.batch = Some(batch);
                return Ok(Some(Vec::new()));
            }
            batch
        };
        if batch.remaining == 0 {
            if batch.data != 0 {
                pool.release(batch.data);
            }
            return Ok(None);
        }
        let ready = match batch.phase {
            Phase::Plan => {
                batch.plan(files, if sync { u32::MAX } else { CHUNK })?;
                if sync {
                    let offset = files[batch.first].offset;
                    self.read_into(ram, TEXTURES.path(), offset, batch.data, batch.size)?;
                }
                sync
            }
            Phase::Read => {
                let offset = files[batch.first].offset;
                let request = self.enqueue(
                    ram,
                    Transfer::read(TEXTURES.path().into(), offset, batch.data, batch.size),
                )?;
                batch.phase = Phase::Poll(request);
                false
            }
            Phase::Poll(id) => self.poll(ram, id)? != 0,
        };
        let mut bindings = Vec::new();
        if ready {
            let dir = &self.archives[&TEXTURES];
            batch.decode(&dir.files, ram)?;
            bindings = self.textures.register(dir, &batch, group)?;
            batch.first += batch.count;
            batch.remaining -= batch.count;
            batch.phase = Phase::Plan;
        }
        self.textures.batch = Some(batch);
        Ok(Some(bindings))
    }
}

impl<S: ReadAt> Host<S> {
    /// Extra scenery can combine native areas whose basename textures differ.
    /// Keep these bindings outside the retail shared-name/overlay table.
    pub(crate) fn load_scoped_texture(&mut self, ram: &mut Memory<'_>, path: &str) -> Result<bool> {
        if self.files.textures.find(path).is_some() {
            self.files.textures.retain(path)?;
            return Ok(true);
        }
        let Some((data, size)) = self.files.poll_entry(ram, &mut self.pool, TEXTURES, path)? else {
            return Ok(false);
        };
        let result = self.graphics.upload(ram, data, size, Some(leaf(path)));
        self.pool.release(data);
        let address = result?;
        let (slot, _) = match self.files.textures.retain(path) {
            Ok(slot) => slot,
            Err(error) => {
                self.graphics.release(ram, address)?;
                return Err(error);
            }
        };
        self.files.textures.slots[slot as usize]
            .as_mut()
            .unwrap()
            .address = address;
        Ok(true)
    }

    pub(crate) fn release_scoped_texture(
        &mut self,
        ram: &mut Memory<'_>,
        path: &str,
    ) -> Result<()> {
        if let Some((_, address)) = self.files.textures.release(path) {
            self.graphics.release(ram, address)?;
        }
        Ok(())
    }

    pub(crate) fn load_group(
        &mut self,
        ram: &mut Memory<'_>,
        path: &str,
        sync: bool,
    ) -> Result<bool> {
        loop {
            let Some(bindings) = self.files.load_textures(ram, &mut self.pool, path, sync)? else {
                return Ok(true);
            };
            for b in bindings {
                let slot = self.files.textures.slots[b.slot as usize]
                    .as_mut()
                    .ok_or("Missing RFD texture slot")?;
                if b.data != 0 {
                    slot.address = self
                        .graphics
                        .upload(ram, b.data, b.size, Some(&slot.name))?;
                }
                let id = Device::texture(ram, slot.address)?;
                self.graphics
                    .queue
                    .register(b.id, id, [b.width, b.height])?;
            }
            if !sync {
                return Ok(false);
            }
        }
    }

    pub(crate) fn release_group(&mut self, ram: &mut Memory<'_>, path: &str) -> Result<()> {
        for (slot, address) in self.files.release_textures(path) {
            self.graphics.queue.register(slot, 0, [256, 256])?;
            self.graphics.release(ram, address)?;
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::host::op;
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;

    #[test]
    fn shared_texture_outlives_the_first_group_and_reuses_the_slot() -> Result<()> {
        let mut cache = Cache {
            slots: Vec::new(),
            names: vec!["".into(), "wall.dds".into()],
            batch: None,
        };
        let (slot, new) = cache.retain("wall.dds")?;
        assert!(new);
        cache.slots[slot as usize].as_mut().unwrap().address = 0x500;
        assert_eq!(cache.retain("WALL.dds")?, (slot, false));
        assert_eq!(cache.release("wall.dds"), None);
        assert_eq!(cache.release("wall.dds"), Some((1, 0x500)));
        assert_eq!(cache.retain("roof.dds")?, (slot, true));
        Ok(())
    }

    fn uploads(
        files: &mut Files<impl ReadAt>,
        pool: &mut Pool,
        ram: &mut Memory<'_>,
        group: &str,
        sync: bool,
    ) -> Result<Vec<[u8; 32]>> {
        let mut records = Vec::new();
        for _ in 0..512 {
            let Some(bindings) = files.load_textures(ram, pool, group, sync)? else {
                files.release_textures(group);
                assert!(files.textures.slots.iter().all(Option::is_none));
                return Ok(records);
            };
            for binding in bindings {
                let mut hash = Sha256::new();
                if binding.data != 0 {
                    let raw = ram.bytes(binding.data, binding.size as usize)?;
                    assert_eq!(&raw[..4], b"DDS ");
                    hash.update(raw);
                }
                hash.update(bytemuck::bytes_of(&Binding { data: 0, ..binding }));
                records.push(hash.finalize().into());
            }
        }
        Err(format!("Texture batch did not finish for {group}"))
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn multi_batch_groups_match_synchronous_uploads_and_release_all_slots() -> Result<()> {
        let mut files = crate::tests::files_from_disc()?;
        let mut pool = Pool::default();
        let mut storage = vec![0; 0x1004000];
        let mut ram = Memory(&mut storage);
        pool.request(&mut ram, op::InitPool, [0x4000, 0x1000000, 256, 8192])?;
        files.open_archive(&mut ram, &mut pool, TEXTURES)?;
        let mut groups = BTreeMap::new();
        for file in files.archives[&TEXTURES].files.iter() {
            let (group, _) = file.name.split_once('/').ok_or("Invalid texture group")?;
            *groups.entry(group.to_owned()).or_insert(0) += file.size;
        }
        let mut checked = 0;
        for (group, _) in groups.into_iter().filter(|(_, bytes)| *bytes > CHUNK) {
            let expected = uploads(&mut files, &mut pool, &mut ram, &group, true)?;
            let streamed = uploads(&mut files, &mut pool, &mut ram, &group, false)?;
            assert_eq!(expected.len(), streamed.len(), "{group}");
            for (a, b) in expected.iter().zip(&streamed) {
                assert_eq!(a, b, "{group}");
            }
            checked += 1;
        }
        assert_eq!(checked, 14);
        Ok(())
    }
}
