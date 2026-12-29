use super::{Art, Assets, Hero, ReadAt, Result, Sprite, i16_le, u32_le};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GalleryPage {
    #[default]
    Menu,
    Pictures,
    Movies,
    Cutscenes,
    Ability {
        hero: Hero,
        id: u8,
    },
}

pub struct GalleryGraphics {
    pub menu: [Sprite; 25],
    pub comments: [Sprite; 8],
    pub ranking: [Sprite; 52],
    pub ability: [Sprite; 34],
    pub costume: [Sprite; 21],
    pub gallery: [Sprite; 11],
    pub digits: [[i16; 2]; 13],
    pub thumbnails: Vec<usize>,
    pub pictures: Vec<usize>,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn gallery_graphics(
        &self,
        art: &mut Art,
        page: GalleryPage,
    ) -> Result<GalleryGraphics> {
        let path = "ARC/EXTRA.BIN";
        art.read(self, path, 0x2b89c0)?;
        let entry = self.disc.find(path)?;
        let file = self.disc.file(&entry);
        let mut pages = |table, count| -> Result<Vec<usize>> {
            let mut pages = Vec::with_capacity(count);
            for row in self.table(table, count * 16)?.chunks_exact(16) {
                pages.push(art.pages.len());
                art.read_page(&file, row, u32_le(row, 8)?)?;
            }
            Ok(pages)
        };
        let mut thumbnails = Vec::new();
        let mut pictures = Vec::new();
        match page {
            GalleryPage::Pictures => {
                thumbnails = pages(0x2b8b00, 20)?;
                pictures = pages(0x2b8d10, 20)?;
            }
            GalleryPage::Movies => thumbnails = pages(0x2b92c0, 32)?,
            GalleryPage::Cutscenes => thumbnails = pages(0x2b8f20, 41)?,
            GalleryPage::Ability { hero, id } => {
                if !(2..=14).contains(&id) {
                    return Err("Invalid Kurenai gallery ability".into());
                }
                for key in [1, id] {
                    let table = 0x2b7c90 + key as usize * 8 + hero as usize * 4;
                    art.read(self, "ARC/RESULTS.BIN", self.pointer(table)?)?;
                }
            }
            GalleryPage::Menu => (),
        }
        let mut digits = [[0; 2]; 13];
        for (dst, row) in digits
            .iter_mut()
            .zip(self.table(0x36d350, 52)?.chunks_exact(4))
        {
            *dst = [i16_le(row, 0)?, i16_le(row, 2)?];
        }
        Ok(GalleryGraphics {
            menu: self.menu_sprites(0x36cf50)?,
            comments: self.menu_sprites(0x36d080)?,
            ranking: self.menu_sprites(0x36d0e0)?,
            ability: self.menu_sprites(0x36d390)?,
            costume: self.menu_sprites(0x36d530)?,
            gallery: self.menu_sprites(0x36d630)?,
            digits,
            thumbnails,
            pictures,
        })
    }
}
