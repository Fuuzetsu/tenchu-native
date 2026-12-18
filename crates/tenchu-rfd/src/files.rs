use crate::host::{Memory, op};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Arc};
use tenchu_assets::{
    ReadAt, Result, darkness,
    disc::{Disc, Entry},
};

const EXECUTABLE: &str = "e7a2909056a56f38f857d9abb23724a10ae377b7dc39de3522ecac9e8915faef";
const CACHE_LIMIT: usize = 1024 * 1024 * 1024;

pub struct Files<S> {
    disc: Disc<S>,
    stages: Vec<darkness::collision::StageData>,
    pub regions: darkness::areas::Regions,
    pub events: darkness::events::Events,
    pub rooms: Vec<darkness::lighting::rooms::Room>,
    pub lights: Vec<darkness::lighting::Stage>,
    music: Vec<String>,
    pub sounds: darkness::sounds::Catalog,
    pub places: darkness::sounds::places::Locations,
    pub patches: darkness::lighting::Patches,
    areas: Vec<Option<darkness::areas::Stage>>,
    entries: HashMap<String, Entry>,
    cache: HashMap<String, Arc<Vec<u8>>>,
}

pub fn path(value: &str) -> Result<String> {
    let name = value.replace('\\', "/").to_ascii_lowercase();
    if !matches!(name.as_bytes(), [b'd' | b'z', b':', b'/', ..])
        || name.split('/').any(|part| matches!(part, "." | ".."))
    {
        return Err(format!("Invalid RFD media path {value:?}"));
    }
    Ok(name)
}

pub fn verify(disc: &Disc<impl ReadAt>) -> Result<()> {
    verified_executable(disc).map(drop)
}

fn verified_executable(disc: &Disc<impl ReadAt>) -> Result<Vec<u8>> {
    if !disc.is_xbox() {
        return Err("Select a retail Return from Darkness Xbox game partition (41560026)".into());
    }
    let exe = darkness::executable(disc)?;
    if format!("{:x}", Sha256::digest(&exe)) != EXECUTABLE {
        return Err("Select a retail Return from Darkness Xbox game partition (41560026)".into());
    }
    for name in [
        "t.con",
        "g.con",
        "e.con",
        "s.con",
        "m.con",
        "i.con",
        "k2/arc/en_sdata.bin",
    ] {
        if disc.find(&format!("media/{name}"))?.directory {
            return Err(format!("Missing RFD media file {name}"));
        }
    }
    Ok(exe)
}

impl<S: ReadAt> Files<S> {
    pub fn open(disc: Disc<S>) -> Result<Self> {
        let exe = verified_executable(&disc)?;
        let stages = (0..31)
            .map(|id| darkness::collision::stage_data(&exe, id))
            .collect::<Result<_>>()?;
        Ok(Self {
            disc,
            stages,
            regions: darkness::areas::Regions::read(&exe)?,
            events: darkness::events::Events::read(&exe)?,
            rooms: darkness::lighting::rooms::Room::all(&exe)?,
            lights: darkness::lighting::Stage::all(&exe)?,
            sounds: darkness::sounds::Catalog::read(&exe)?,
            places: darkness::sounds::places::Locations::read(&exe)?,
            music: darkness::music::names(&exe)?
                .into_iter()
                .map(|name| format!("z:\\BGM\\{name}"))
                .collect(),
            patches: darkness::lighting::Patches::read(&exe)?,
            areas: (0..31)
                .map(|id| darkness::areas::Stage::read(&exe, id))
                .collect::<Result<_>>()?,
            entries: HashMap::new(),
            cache: HashMap::new(),
        })
    }
    pub fn areas(&self, id: u32) -> Result<&darkness::areas::Stage> {
        self.areas
            .get(id as usize)
            .and_then(Option::as_ref)
            .ok_or_else(|| format!("Missing RFD stage areas {id}"))
    }

    pub fn stage(&self, id: u32) -> Result<&darkness::collision::StageData> {
        self.stages
            .get(id as usize)
            .ok_or_else(|| format!("Invalid RFD stage {id}"))
    }

    pub fn music_path(&self, id: u16) -> &str {
        &self.music[usize::from(id)]
    }

    pub fn evict_music(&mut self, id: u16) -> Result<()> {
        let name = path(self.music_path(id))?;
        self.cache.remove(&name);
        Ok(())
    }

    pub fn clear_banks(&mut self) {
        self.cache.retain(|key, _| {
            !["z:/english/", "z:/english2/", "z:/japan/"]
                .iter()
                .any(|p| key.starts_with(p))
        });
    }

    pub fn cached(&self, name: &str) -> Result<&[u8]> {
        self.shared(name).map(|bytes| bytes.as_slice())
    }

    pub fn shared(&self, name: &str) -> Result<&Arc<Vec<u8>>> {
        self.cache
            .get(name)
            .ok_or_else(|| format!("Uncached RFD file {name}"))
    }
    fn entry(&mut self, name: &str) -> Result<Entry> {
        if let Some(entry) = self.entries.get(name) {
            return Ok(entry.clone());
        }
        let relative = name
            .strip_prefix("d:/")
            .ok_or("Expected an RFD disc path")?;
        let entry = self.disc.find(relative)?;
        if entry.directory {
            return Err(format!("Expected disc file {relative}"));
        }
        self.entries.insert(name.to_owned(), entry.clone());
        Ok(entry)
    }
    pub fn movie(&mut self, name: &str) -> Result<Vec<u8>> {
        let entry = self.entry(name)?;
        if !name.starts_with("d:/media/movie/")
            || !name.ends_with(".xmv")
            || entry.size > 128 * 1024 * 1024
        {
            return Err(format!("Invalid RFD movie {name}"));
        }
        self.disc.file(&entry).read(0, entry.size as usize)
    }

    pub fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        let name = path(&ram.string(a)?)?;
        let disc = name.starts_with("d:/");
        if op == op::FileSize {
            return if disc {
                Ok(self.entry(&name)?.size)
            } else {
                Ok(self.cache.get(&name).map_or(u32::MAX, |v| v.len() as u32))
            };
        }
        if op == op::Read {
            let start = b as usize;
            if disc {
                let entry = self.entry(&name)?;
                let len = entry.size.saturating_sub(b).min(d);
                if len > 0 {
                    ram.fill(c, len as usize, |out| {
                        self.disc.file(&entry).read_exact_at(b.into(), out)
                    })?;
                }
                return Ok(len);
            }
            let file = self.cached(&name)?;
            let source = file.get(start..).unwrap_or_default();
            let len = source.len().min(d as usize);
            ram.write(c, &source[..len])?;
            return Ok(len as u32);
        }
        if !name.starts_with("z:/") {
            return Err(format!("RFD write denied for {name}"));
        }
        match op {
            op::ClearCache => {
                let prefix = name.strip_suffix("*.*").ok_or("Invalid RFD cache search")?;
                self.cache.retain(|k, _| !k.starts_with(prefix));
            }
            op::Delete => {
                self.cache.remove(&name);
            }
            op::Resize | op::Write => {
                let size = if op == op::Resize {
                    b
                } else {
                    b.checked_add(d).ok_or("RFD file overflow")?
                } as usize;
                if size > 128 * 1024 * 1024
                    || self.cache.values().map(|v| v.len()).sum::<usize>() + size > CACHE_LIMIT
                {
                    return Err(format!("Excessive RFD file size {name}"));
                }
                let file = Arc::make_mut(self.cache.entry(name).or_default());
                if op == op::Resize || size > file.len() {
                    file.resize(size, 0);
                }
                if op == op::Write {
                    file[b as usize..size].copy_from_slice(&ram.bytes(c, d as usize)?);
                }
            }
            _ => return Err(format!("Unknown RFD file service {op}")),
        }
        Ok(1)
    }
}
