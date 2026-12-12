use crate::{
    ReadAt, Result,
    disc::{Disc, Entry},
    slice, text, u32_le,
};

pub(super) struct Archive {
    file: Entry,
    pub files: Vec<Member>,
}

pub(super) struct Member {
    pub name: String,
    pub offset: u32,
    pub size: u32,
}

impl Archive {
    pub fn open(disc: &Disc<impl ReadAt>, path: &str) -> Result<Self> {
        let file = disc.find(path)?;
        let src = disc.file(&file);
        let header = src.read(0, 32)?;
        if !matches!(
            &header[..24],
            b"ConnectFile Version 6.00" | b"ConnectFile Version 6.01"
        ) {
            return Err(format!("Invalid Return from Darkness archive {path}"));
        }
        let mask = 0x919190bc;
        let start = u32_le(&header, 24)? ^ mask;
        let count = (u32_le(&header, 28)? ^ mask) as usize;
        if !(1..=8192).contains(&count)
            || !(32 + 52 * count..=512 * 1024).contains(&(start as usize))
            || start > file.size
        {
            return Err(format!("Invalid archive directory {path}"));
        }
        let mut table = src.read(32, 52 * count)?;
        unmask(&mut table, mask);
        let mut files = Vec::with_capacity(count);
        let mut next = start;
        for i in 0..count {
            let size = u32_le(&table, i * 4)?;
            let offset = u32_le(&table, 4 * count + i * 4)?;
            let name = text(slice(&table, 8 * count + i * 44, 44)?)?
                .replace('\\', "/")
                .to_ascii_lowercase();
            if offset != next
                || size == 0
                || !size.is_multiple_of(2048)
                || size > 8 * 1024 * 1024
                || name.is_empty()
            {
                return Err(format!("Invalid {path} entry {i}"));
            }
            next = offset
                .checked_add(size)
                .filter(|&v| v <= file.size)
                .ok_or("RFD archive extent outside file")?;
            files.push(Member { name, offset, size });
        }
        if next != file.size {
            return Err(format!("Incomplete {path} directory"));
        }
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

pub(crate) fn unmask(bytes: &mut [u8], mask: u32) {
    for (i, v) in bytes.iter_mut().enumerate() {
        *v ^= mask.to_le_bytes()[i % 4];
    }
}
