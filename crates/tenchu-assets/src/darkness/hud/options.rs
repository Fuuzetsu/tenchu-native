use super::*;

pub struct Options {
    pub sizes: [u32; 6],
    pub backdrop: [SpriteLayout; 4],
    pub home: [SpriteLayout; 51],
    pub japanese: [SpriteLayout; 45],
    pub ranks: [SpriteLayout; 48],
    pub sound: [SpriteLayout; 48],
    pub controls: [SpriteLayout; 40],
    pub save: [SpriteLayout; 21],
    pub prompt: [SpriteLayout; 2],
    pub brightness: SpriteLayout,
    pub skills: [SpriteLayout; 39],
    pub panels: [SpriteLayout; 60],
    pub frame: SpriteLayout,
    pub pages: [OptionPage; 12],
    pub order: [[i8; 13]; 3],
}

#[derive(Default)]
pub struct OptionPage {
    pub outgoing: [[i16; 2]; 27],
    pub incoming: [[i16; 2]; 27],
    pub count: usize,
    pub duration: i16,
}

impl Options {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        let mut sizes = [0; 6];
        for (i, size) in sizes.iter_mut().enumerate() {
            *size = u32_le(exe, data_offset(0x4c70b0)? + 8 * i + 4)?;
        }
        let mut order = [[0; 13]; 3];
        for (slot, value) in order
            .iter_mut()
            .flatten()
            .zip(slice(exe, data_offset(0x4cad80)?, 39)?)
        {
            *slot = *value as i8;
        }
        let mut pages: [OptionPage; 12] = Default::default();
        // The Japanese pages change the main artwork, retaining the same
        // transitions. The destination page identifies the outgoing moves.
        for (i, page) in pages.iter_mut().enumerate() {
            let at = data_offset(0x4caa80)? + i * 32;
            page.count = u32_le(exe, at + 16)? as usize;
            page.duration = i16_le(exe, at + 28)?;
            if page.count > 27 {
                return Err("Invalid RFD option page size".into());
            }
            for (n, moves) in [&mut page.outgoing, &mut page.incoming]
                .into_iter()
                .enumerate()
            {
                let start = data_offset(u32_le(exe, at + 8 + n * 4)?)?;
                for (k, step) in moves.iter_mut().enumerate() {
                    *step = [i16_le(exe, start + 4 * k)?, i16_le(exe, start + 4 * k + 2)?];
                }
            }
        }
        Ok(Self {
            sizes,
            pages,
            order,
            backdrop: layouts(exe, 0x4c7bc0)?,
            home: layouts(exe, 0x4c7c40)?,
            japanese: layouts(exe, 0x4c82a0)?,
            ranks: layouts(exe, 0x4c8840)?,
            sound: layouts(exe, 0x4c8e40)?,
            controls: layouts(exe, 0x4c9440)?,
            save: layouts(exe, 0x4c9940)?,
            prompt: layouts(exe, 0x4c9be0)?,
            brightness: layouts::<1>(exe, 0x4c9c20)?[0],
            skills: layouts(exe, 0x4c9c40)?,
            panels: layouts(exe, 0x4ca120)?,
            frame: layouts::<1>(exe, 0x4ca8a0)?[0],
        })
    }

    pub fn layout(&self, page: usize, japanese: bool) -> &[SpriteLayout] {
        match page {
            0..=4 if japanese => &self.japanese,
            0..=4 => &self.home,
            5 => &self.ranks,
            6 => &self.sound,
            7 => &self.controls,
            8 | 10 => &self.save,
            9 => &self.skills,
            _ => &self.prompt,
        }
    }
}
