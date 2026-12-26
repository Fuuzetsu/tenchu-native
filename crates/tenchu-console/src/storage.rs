use std::{
    cell::RefCell,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use tenchu_assets::{ReadAt, Result, check_span, disc::Disc, game::GameAssets};
use tenchu_core::progress::save::Save;

pub struct Track<F = File> {
    length: u64,
    reader: RefCell<Reader<F>>,
}

struct Reader<F> {
    file: F,
    base: u64,
    data: Vec<u8>,
}

impl Track {
    pub fn open(path: &Path) -> Result<Self> {
        let mut file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let length = file.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
        Ok(Self::buffered(file, length))
    }
}

pub trait Source {
    fn read_block(&mut self, offset: u64, dest: &mut [u8]) -> Result<()>;
}

impl Source for File {
    fn read_block(&mut self, offset: u64, dest: &mut [u8]) -> Result<()> {
        self.seek(SeekFrom::Start(offset))
            .and_then(|_| self.read_exact(dest))
            .map_err(|e| e.to_string())
    }
}

impl<F: Source> Track<F> {
    pub fn buffered(file: F, length: u64) -> Self {
        Self {
            length,
            reader: RefCell::new(Reader {
                file,
                base: length,
                data: vec![0; 64 * 1024],
            }),
        }
    }
}

impl<F: Source> ReadAt for Track<F> {
    fn byte_len(&self) -> u64 {
        self.length
    }

    fn read_exact_at(&self, mut offset: u64, mut dest: &mut [u8]) -> Result<()> {
        check_span(offset, dest.len() as u64, self.length)?;
        let Reader { file, base, data } = &mut *self.reader.borrow_mut();
        while !dest.is_empty() {
            if offset < *base || offset - *base >= data.len() as u64 {
                let count = (self.length - offset).min(data.len() as u64) as usize;
                *base = self.length;
                file.read_block(offset, &mut data[..count])?;
                *base = offset;
            }
            let start = (offset - *base) as usize;
            let n = dest.len().min(data.len() - start);
            dest[..n].copy_from_slice(&data[start..start + n]);
            dest = &mut dest[n..];
            offset += n as u64;
        }
        Ok(())
    }
}

pub trait Checkpoint: Default + PartialEq {
    fn capacity() -> usize;
    fn bytes(&self) -> Result<Vec<u8>>;
    fn parse(data: &[u8]) -> Result<Self>;
}

impl Checkpoint for Save {
    fn capacity() -> usize {
        Self::default().encode().len()
    }
    fn bytes(&self) -> Result<Vec<u8>> {
        Ok(self.encode())
    }
    fn parse(data: &[u8]) -> Result<Self> {
        Self::decode(data)
    }
}

impl Checkpoint for tenchu_core::tenchu2::progress::Progress {
    fn capacity() -> usize {
        16384
    }
    fn bytes(&self) -> Result<Vec<u8>> {
        self.encode()
    }
    fn parse(data: &[u8]) -> Result<Self> {
        Self::decode(data)
    }
}

// Some console filesystems cannot replace a file atomically. Keep one
// verified checkpoint intact even when recovering from an interrupted write.
pub trait Checkpoints<T: Checkpoint = Save> {
    // Zero means missing, a negative value indicates a read error.
    fn read_bytes(&self, backup: bool, bytes: &mut [u8]) -> i32;
    fn write_bytes(&self, backup: bool, bytes: &[u8]) -> bool;

    fn read(&self, backup: bool) -> Result<Option<T>> {
        let mut bytes = vec![0; T::capacity() + 1];
        match self.read_bytes(backup, &mut bytes) {
            0 => Ok(None),
            ..0 => Err("Cannot read progress".into()),
            n if n as usize > T::capacity() => Err("Progress file too large".into()),
            n => T::parse(&bytes[..n as usize]).map(Some),
        }
    }

    fn load(&self) -> Result<T> {
        match self.read(false) {
            Ok(Some(save)) => Ok(save),
            Ok(None) => Ok(self.read(true)?.unwrap_or_default()),
            Err(error) => self.read(true)?.ok_or(error),
        }
    }

    fn persist(&self, save: &T) -> Result<()> {
        let write = |backup, save: &T| {
            if !self.write_bytes(backup, &save.bytes()?)
                || self.read(backup)?.as_ref() != Some(save)
            {
                return Err("Cannot save progress. Check free space and write access.".to_string());
            }
            Ok(())
        };
        if let Ok(Some(previous)) = self.read(false) {
            write(true, &previous)?;
        }
        write(false, save)
    }
}

pub fn open(path: &Path) -> Result<GameAssets<Track>> {
    GameAssets::open(Disc::detect(Track::open(path)?)?)
}

pub fn read_save(dir: &Path) -> Result<Save> {
    for name in ["progress.sav", "progress.bak"] {
        match std::fs::read(dir.join(name)) {
            Ok(bytes) => return Save::decode(&bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(Save::default())
}

pub fn write_save(dir: &Path, save: &Save) -> Result<()> {
    let path = dir.join("progress.sav");
    let temp = dir.join("progress.tmp");
    let backup = dir.join("progress.bak");
    let write = || -> std::io::Result<()> {
        use std::io::Write;
        {
            let mut file = File::create(&temp)?;
            file.write_all(&save.encode())?;
            file.flush()?;
        }
        // Vita rename cannot replace an existing file. Keep the previous
        // checkpoint readable even if power is lost between the two moves.
        if path.try_exists()? {
            if backup.try_exists()? {
                std::fs::remove_file(&backup)?;
            }
            std::fs::rename(&path, &backup)?;
        }
        std::fs::rename(temp, path)
    };
    write().map_err(|e| format!("Could not save progress: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn interrupted_replacement_reloads_the_last_checkpoint() {
        let dir = std::env::temp_dir().join(format!("tenchu-progress-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let first = Save {
            seed: 97,
            ..Save::default()
        };
        let next = Save {
            seed: 42,
            ..Save::default()
        };
        write_save(&dir, &first).unwrap();
        write_save(&dir, &next).unwrap();
        assert_eq!(read_save(&dir).unwrap(), next);
        fs::rename(dir.join("progress.sav"), dir.join("progress.tmp")).unwrap();
        assert_eq!(read_save(&dir).unwrap(), first);
        write_save(&dir, &next).unwrap();
        assert_eq!(read_save(&dir).unwrap(), next);
        fs::remove_dir_all(dir).unwrap();
    }
}
