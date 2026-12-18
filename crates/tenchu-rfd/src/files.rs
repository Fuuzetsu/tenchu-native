use crate::host::{Memory, op};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use tenchu_assets::{
    ReadAt, Result, darkness,
    disc::{Disc, Entry},
};

const SAVE: &str = "u:/player&option/saved game.dat";
const EXECUTABLE: &str = "e7a2909056a56f38f857d9abb23724a10ae377b7dc39de3522ecac9e8915faef";
const CACHE_LIMIT: usize = 1024 * 1024 * 1024;

pub struct Files<S> {
    disc: Disc<S>,
    entries: HashMap<String, Entry>,
    cache: HashMap<String, Vec<u8>>,
    pub save_changed: bool,
}

pub fn path(value: &str) -> Result<String> {
    let name = value.replace('\\', "/").to_ascii_lowercase();
    if !matches!(name.as_bytes(), [b'd' | b'u' | b'z', b':', b'/', ..])
        || name.split('/').any(|part| matches!(part, "." | ".."))
    {
        return Err(format!("Invalid RFD media path {value:?}"));
    }
    Ok(name)
}

pub fn verify(disc: &Disc<impl ReadAt>) -> Result<()> {
    if !disc.is_xbox() || format!("{:x}", Sha256::digest(darkness::executable(disc)?)) != EXECUTABLE
    {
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
    Ok(())
}

pub fn valid_save(data: &[u8]) -> bool {
    data.len() == 32 + 0x434 && data[..32] == Sha256::digest(&data[32..])[..]
}

impl<S: ReadAt> Files<S> {
    pub fn open(disc: Disc<S>, save: Option<Vec<u8>>) -> Result<Self> {
        verify(&disc)?;
        let mut files = Self {
            disc,
            entries: HashMap::new(),
            cache: HashMap::new(),
            save_changed: false,
        };
        if let Some(data) = save {
            files.cache.insert(SAVE.into(), data);
        }
        Ok(files)
    }

    pub fn save(&self) -> Option<&[u8]> {
        self.cache.get(SAVE).map(Vec::as_slice)
    }
    pub fn cached(&self, name: &str) -> Result<&[u8]> {
        self.cache
            .get(name)
            .map(Vec::as_slice)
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
        if op == op::Digest {
            let digest = Sha256::digest(ram.bytes(a, b as usize)?);
            ram.write(c, &digest)?;
            return Ok(0);
        }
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
        if !name.starts_with("z:/") && name != SAVE {
            return Err(format!("RFD write denied for {name}"));
        }
        self.save_changed |= name == SAVE;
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
                if size
                    > if name == SAVE {
                        4096
                    } else {
                        128 * 1024 * 1024
                    }
                    || self.cache.values().map(Vec::len).sum::<usize>() + size > CACHE_LIMIT
                {
                    return Err(format!("Excessive RFD file size {name}"));
                }
                let file = self.cache.entry(name).or_default();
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
