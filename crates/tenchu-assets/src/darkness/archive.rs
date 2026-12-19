mod packed;
pub use packed::unpack;

use crate::{
    ReadAt, Result,
    disc::{Disc, Entry},
    slice, text, u32_le,
};

pub(super) struct Archive {
    file: Entry,
    pub files: Vec<Member>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Member {
    pub name: String,
    pub offset: u32,
    pub size: u32,
    pub dimensions: Option<[u16; 2]>,
}

pub fn directory_size(header: &[u8]) -> Result<u32> {
    if !matches!(
        slice(header, 0, 24)?,
        b"ConnectFile Version 6.00" | b"ConnectFile Version 6.01"
    ) {
        return Err("Invalid RFD ConnectFile signature".into());
    }
    let size = u32_le(header, 24)? ^ !u32_le(header, 0)?;
    if !(32..=512 * 1024).contains(&size) || !size.is_multiple_of(4) {
        return Err("Invalid RFD directory length".into());
    }
    Ok(size)
}

pub fn directory(header: &mut [u8], file_size: u32) -> Result<Vec<Member>> {
    let start = directory_size(header)?;
    let mask = !u32_le(header, 0)?;
    let has_dimensions = header[23] == b'1';
    let table = header
        .get_mut(24..start as usize)
        .ok_or("Truncated RFD directory")?;
    unmask(table, mask);
    let count = u32_le(table, 4)? as usize;
    let stride = if has_dimensions { 56 } else { 52 };
    if !(1..=8192).contains(&count) || table.len() < 8 + stride * count {
        return Err("Invalid RFD archive member count".into());
    }
    let table = &table[8..];
    let mut files = Vec::with_capacity(count);
    let mut next = start;
    for i in 0..count {
        let size = u32_le(table, i * 4)?;
        let offset = u32_le(table, 4 * count + i * 4)?;
        let name = text(slice(table, 8 * count + i * 44, 44)?)?
            .replace('\\', "/")
            .to_ascii_lowercase();
        if offset != next
            || size == 0
            || !size.is_multiple_of(2048)
            || size > 8 * 1024 * 1024
            || name.is_empty()
        {
            return Err(format!("Invalid RFD archive entry {i}"));
        }
        next = offset
            .checked_add(size)
            .filter(|&end| end <= file_size)
            .ok_or("RFD archive extent outside file")?;
        let dimensions = if has_dimensions {
            let packed = u32_le(table, 52 * count + i * 4)?;
            Some([(packed >> 16) as u16, packed as u16])
        } else {
            None
        };
        files.push(Member {
            name,
            offset,
            size,
            dimensions,
        });
    }
    if next != file_size {
        return Err("Incomplete RFD directory".into());
    }
    Ok(files)
}

impl Archive {
    pub fn open(disc: &Disc<impl ReadAt>, path: &str) -> Result<Self> {
        let file = disc.find(path)?;
        let src = disc.file(&file);
        let header = src.read(0, 32)?;
        let len = directory_size(&header)? as usize;
        let mut bytes = src.read(0, len)?;
        let files = directory(&mut bytes, file.size).map_err(|e| format!("{path}: {e}"))?;
        Ok(Self { file, files })
    }

    pub fn find(&self, name: &str) -> Result<&Member> {
        self.files
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| format!("Missing {} member {name}", self.file.name))
    }

    pub fn read(&self, disc: &Disc<impl ReadAt>, name: &str) -> Result<Vec<u8>> {
        let member = self.find(name)?;
        self.prefix(disc, member, member.size as usize)
    }

    pub fn prefix(&self, disc: &Disc<impl ReadAt>, m: &Member, len: usize) -> Result<Vec<u8>> {
        let mut bytes = disc
            .file(&self.file)
            .read(m.offset.into(), len.min(m.size as usize))?;
        unmask(&mut bytes, !m.size);
        Ok(bytes)
    }
}

pub fn unmask(bytes: &mut [u8], mask: u32) {
    let (words, tail) = bytes.as_chunks_mut::<4>();
    for word in words {
        *word = (u32::from_le_bytes(*word) ^ mask).to_le_bytes();
    }
    for (v, mask) in tail.iter_mut().zip(mask.to_le_bytes()) {
        *v ^= mask;
    }
}
