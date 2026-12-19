//! ConnectFile directories, retained model and sample buffers, and staged
//! extraction to the in-memory Z drive share the same FIFO as stage data.
use super::{Files, path, queue::Transfer};
use crate::{
    host::{Memory, op},
    pool::Pool,
};
use tenchu_assets::{
    ReadAt, Result,
    darkness::archive::{self, Member},
};

const DIRECTORY_READ: u32 = 0x81400;
pub(super) const CHUNK: u32 = 2 * 1024 * 1024;

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
pub(crate) enum Container {
    Geometry,
    Textures,
    Models,
    Legacy,
    Music,
    Voices,
}

impl Container {
    pub(super) fn path(self) -> &'static str {
        match self {
            Self::Geometry => "d:/media/g.con",
            Self::Textures => "d:/media/t.con",
            Self::Models => "d:/media/m.con",
            Self::Legacy => "d:/media/i.con",
            Self::Music => "d:/media/s.con",
            Self::Voices => "d:/media/e.con",
        }
    }
}

pub(super) struct Archive {
    storage: u32,
    pub files: Vec<Member>,
    pending: Option<Read>,
    extraction: Option<Extraction>,
}

#[derive(Clone, Copy)]
struct Read {
    id: u32,
    data: u32,
}

struct Extraction {
    offset: u32,
    total: u32,
    processed: u32,
    chunk: Read,
    writing: bool,
}

pub(super) fn normalize(name: &str) -> String {
    name.replace('\\', "/").to_ascii_lowercase()
}

impl Archive {
    pub fn find(&self, name: &str) -> Option<&Member> {
        // The game also accepts a shorter stored name, and stops at the
        // first suffix match even if a later member would match exactly.
        self.files
            .iter()
            .find(|m| m.name.ends_with(name) || name.ends_with(&m.name))
    }
}

fn decode(ram: &mut Memory<'_>, data: u32, bytes: u32, total: u32) -> Result<()> {
    ram.edit(data, bytes & !3, |words| {
        archive::unmask(words, !total);
        Ok(())
    })
}

fn unpack(ram: &mut Memory<'_>, pool: &mut Pool, base: u32, entry: u32) -> Result<u32> {
    let [offset, packed, size, _] = ram.read::<[u32; 4]>(entry)?;
    let start = base.checked_add(offset).ok_or("Invalid RFD packed entry")?;
    let data = pool.buffer(ram, size)?;
    let input = ram.bytes(start, packed as usize)?.into_owned();
    ram.fill(data, size as usize, |out| {
        archive::unpack(&input, out).map(drop)
    })?;
    Ok(data)
}

impl<S: ReadAt> Files<S> {
    pub(super) fn open_archive(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        kind: Container,
    ) -> Result<()> {
        if let Some(old) = self.archives.remove(&kind) {
            pool.release(old.storage);
        }
        let name = kind.path();
        let length = self.length(name)?;
        let storage = pool.buffer(ram, DIRECTORY_READ)?;
        self.read_into(ram, name, 0, storage, DIRECTORY_READ)?;
        let size = archive::directory_size(&ram.bytes(storage, 32)?)?;
        let storage = pool.resize_buffer(ram, storage, size)?;
        if storage == 0 {
            return Err(format!("RFD resource pool full while indexing {name}"));
        }
        let files = ram.edit(storage, size, |header| archive::directory(header, length))?;
        self.archives.insert(
            kind,
            Archive {
                storage,
                files,
                pending: None,
                extraction: None,
            },
        );
        Ok(())
    }

    fn open_audio(&mut self, ram: &mut Memory<'_>, pool: &mut Pool) -> Result<()> {
        if !self.archives.contains_key(&Container::Music) {
            self.open_archive(ram, pool, Container::Music)?;
            self.open_archive(ram, pool, Container::Voices)?;
            self.clear_banks();
            while !self.extract(ram, pool, Container::Music, "ten3fx.bin", "z:/ten3fx.bin")? {}
        }
        Ok(())
    }

    fn begin_read(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        kind: Container,
        offset: u32,
        size: u32,
    ) -> Result<Read> {
        let data = pool.buffer(ram, size)?;
        let id = self.enqueue(
            ram,
            Transfer::allocated(kind.path().into(), offset, data, size),
        )?;
        Ok(Read { id, data })
    }

    pub(crate) fn poll_entry(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        kind: Container,
        name: &str,
    ) -> Result<Option<(u32, u32)>> {
        let index = self.archives.get(&kind).ok_or("RFD archive not open")?;
        if let Some(read) = index.pending {
            let size = self.poll(ram, read.id)?;
            if size > 0 {
                decode(ram, read.data, size, size)?;
                self.archives.get_mut(&kind).unwrap().pending = None;
                return Ok(Some((read.data, size)));
            }
        } else {
            let file = index
                .find(&normalize(name))
                .ok_or_else(|| format!("Missing {kind:?} entry {name}"))?;
            let read = self.begin_read(ram, pool, kind, file.offset, file.size)?;
            self.archives.get_mut(&kind).unwrap().pending = Some(read);
        }
        Ok(None)
    }

    fn stage_part(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        name: &str,
        output: u32,
    ) -> Result<u32> {
        let kind = Container::Geometry;
        let Some(file) = self.archives[&kind].find(&normalize(name)) else {
            return Ok(0);
        };
        let length = file.size;
        if let Some(read) = self.archives[&kind].pending {
            if self.poll(ram, read.id)? != 0 {
                decode(ram, read.data, length, length)?;
                self.archives.get_mut(&kind).unwrap().pending = None;
                return Ok(1);
            }
        } else {
            let read = self.begin_read(ram, pool, kind, file.offset, length)?;
            ram.write(output, &read.data.to_le_bytes())?;
            self.archives.get_mut(&kind).unwrap().pending = Some(read);
        }
        Ok(0)
    }

    pub(crate) fn legacy_file(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        name: &str,
    ) -> Result<(u32, u32)> {
        let kind = Container::Legacy;
        if !self.archives.contains_key(&kind) {
            self.open_archive(ram, pool, kind)?;
        }
        let file = self.archives[&kind]
            .find(&normalize(name))
            .ok_or_else(|| format!("Missing RFD legacy file {name}"))?;
        let size = file.size;
        let data = pool.buffer(ram, size)?;
        self.read_into(ram, kind.path(), file.offset, data, size)?;
        decode(ram, data, size, size)?;
        Ok((data, size))
    }

    pub(crate) fn extract(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        kind: Container,
        name: &str,
        destination: &str,
    ) -> Result<bool> {
        let index = self
            .archives
            .get_mut(&kind)
            .ok_or("RFD audio archive not open")?;
        let mut job = if let Some(job) = index.extraction.take() {
            job
        } else {
            let Some(file) = index.find(&normalize(name)) else {
                return Ok(true);
            };
            let (offset, total) = (file.offset, file.size);
            let chunk = self.begin_read(ram, pool, kind, offset, total.min(CHUNK))?;
            Extraction {
                offset,
                total,
                processed: 0,
                chunk,
                writing: false,
            }
        };

        // Only the first read is polled on the same call that queued it.
        let transferred = self.poll(ram, job.chunk.id)?;
        if transferred != 0 {
            if job.writing {
                pool.release(job.chunk.data);
                job.processed += transferred;
                if job.processed >= job.total {
                    return Ok(true);
                }
                job.chunk = self.begin_read(
                    ram,
                    pool,
                    kind,
                    job.offset + job.processed,
                    (job.total - job.processed).min(CHUNK),
                )?;
                job.writing = false;
            } else {
                decode(ram, job.chunk.data, transferred, job.total)?;
                job.chunk.id = self.enqueue(
                    ram,
                    Transfer::write(
                        path(destination)?,
                        job.processed,
                        job.chunk.data,
                        transferred,
                    ),
                )?;
                job.writing = true;
            }
        }
        self.archives.get_mut(&kind).unwrap().extraction = Some(job);
        Ok(false)
    }

    pub(crate) fn archive_command(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        command: u32,
        [a, b, c, _]: [u32; 4],
    ) -> Result<u32> {
        match command {
            op::OpenArchive => {
                let name = path(&ram.string(a)?)?;
                let kind = [Container::Geometry, Container::Models, Container::Textures]
                    .into_iter()
                    .find(|k| k.path() == name)
                    .ok_or_else(|| format!("Unknown RFD archive {name}"))?;
                self.open_archive(ram, pool, kind)?;
                Ok(1)
            }
            op::OpenAudioFiles => {
                self.open_audio(ram, pool)?;
                Ok(1)
            }
            op::UnpackEntry => unpack(ram, pool, a, b),
            op::ReadStagePart => self.stage_part(ram, pool, &ram.string(a)?, b),
            op::ReadModel => {
                let Some((data, size)) =
                    self.poll_entry(ram, pool, Container::Models, &ram.string(a)?)?
                else {
                    return Ok(0);
                };
                if b != 0 {
                    ram.write(b, &size.to_le_bytes())?;
                }
                Ok(data)
            }
            op::ReadLegacy => self
                .legacy_file(ram, pool, &ram.string(a)?)
                .map(|(data, _)| data),
            op::LoadTextures => self.load_textures(ram, pool, &ram.string(a)?, b != 0, c),
            op::ReleaseTextures => self.release_textures(ram, &ram.string(a)?, b),
            op::FindTexture => Ok(self
                .textures
                .find(&ram.string(a)?)
                .map_or(u32::MAX, |slot| slot as u32)),
            _ => unreachable!(),
        }
    }
}
