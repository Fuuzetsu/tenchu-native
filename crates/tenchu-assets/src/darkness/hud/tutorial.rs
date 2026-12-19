use super::*;

pub struct Tutorial {
    pub sizes: [u32; 6],
    pub backdrop: [SpriteLayout; 4],
    pub categories: [SpriteLayout; 9],
    pub lessons: [SpriteLayout; 36],
    pub frame: [SpriteLayout; 6],
    pub captions: [SpriteLayout; 27],
    pub diagram: SpriteLayout,
    pub viewport: SpriteLayout,
    pub diagrams: [u32; 27],
    pub counts: [u8; 4],
}

impl Tutorial {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        let mut sizes = [0; 6];
        for (i, size) in sizes.iter_mut().enumerate() {
            *size = u32_le(exe, data_offset(0x4f9090)? + 8 * i + 4)?;
        }
        let mut diagrams = [0; 27];
        for (i, di) in diagrams.iter_mut().enumerate() {
            *di = u32_le(exe, data_offset(0x4fa960)? + 4 * i)?;
        }
        let counts: [u8; 4] = slice(exe, data_offset(0x4fa9cc)?, 4)?.try_into().unwrap();
        if counts.iter().any(|c| !(1..=9).contains(c)) {
            return Err("Invalid RFD lesson count".into());
        }
        Ok(Self {
            sizes,
            diagrams,
            counts,
            backdrop: layouts(exe, 0x4f9cc0)?,
            categories: layouts(exe, 0x4f9d40)?,
            lessons: layouts(exe, 0x4f9e60)?,
            frame: layouts(exe, 0x4fa2e0)?,
            captions: layouts(exe, 0x4fa3a0)?,
            diagram: layouts::<1>(exe, 0x4fa700)?[0],
            viewport: layouts::<1>(exe, 0x4fa720)?[0],
        })
    }
}
