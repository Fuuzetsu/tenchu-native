//! Scene texture directories for the Japanese title, selectors and results.
mod backdrop;
pub use backdrop::{Backdrop, Cast, Illumination};
mod definitions;
mod effects;
mod gallery;
pub use gallery::{GalleryGraphics, GalleryPage};
mod items;
pub use items::{ItemGraphics, ItemSprite};
mod players;
mod results;
mod round;
use super::{Assets, player::Hero, ui};
use crate::{ReadAt, Result, darkness::float, i16_le, pixels::Image, u16_le, u32_le};
pub use definitions::{Definition, MissionGraphics, OptionGraphics};
pub use effects::Flare;
pub use players::PlayerGraphics;
pub use results::{Label, ResultGraphics};
pub use round::RoundGraphics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Startup,
    Loading(u8),
    AutoSave,
    Title,
    Options,
    Players,
    Missions,
    Items,
    Practice,
    Survival,
    Gallery(GalleryPage),
    PracticeResult,
    SurvivalResult,
    Results { hero: Hero, rank: u8, costume: u8 },
    Abilities { hero: Hero, id: u8 },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sprite {
    pub uv: [i16; 2],
    pub size: [i16; 2],
    pub pos: [i16; 2],
}

impl Sprite {
    fn decode(row: &[u8]) -> Result<Self> {
        Ok(Self {
            uv: [i16_le(row, 0)?, i16_le(row, 2)?],
            size: [i16_le(row, 4)?, i16_le(row, 6)?],
            pos: [i16_le(row, 8)?, i16_le(row, 10)?],
        })
    }
}

pub struct Art {
    pub screen: Screen,
    pub pages: Vec<Image>,
    pub backdrops: Vec<Backdrop>,
    pub cast: Vec<Cast>,
    pub effects: Vec<super::effects::Recipe>,
    pub flares: Vec<Flare>,
    pub players: Option<Box<PlayerGraphics>>,
    pub options: Box<OptionGraphics>,
    pub items: Box<ItemGraphics>,
    pub results: Box<ResultGraphics>,
    pub round: Option<Box<RoundGraphics>>,
    pub gallery: Option<Box<GalleryGraphics>>,
    pub selector: Vec<Sprite>,
    pub missions: Box<MissionGraphics>,
    pub title: [Sprite; 13],
    pub glyphs: [Sprite; 5],
    pub scroll: [f32; 14],
    mapping: [Option<usize>; 64],
    extra: Vec<usize>,
}

impl Art {
    /// Physical images are retained across uploads to the same GS page.
    pub fn page(&self, page: usize) -> usize {
        self.mapping[page].expect("Kurenai menu page is not resident")
    }

    pub fn extra(&self, index: usize) -> usize {
        self.extra[index]
    }

    fn read_page(&mut self, file: &impl ReadAt, row: &[u8], mode: u32) -> Result<()> {
        let offset = u32_le(row, 0)?;
        let size = u32_le(row, 4)?;
        let bytes = file.read(u64::from(offset), size as usize)?;
        let index = self.pages.len();
        let page = u16_le(&bytes, 24)? as usize;
        if u32_le(row, 12)? as i32 == -2 {
            self.extra.push(index);
            if let Some(slot) = self.mapping.get_mut(page) {
                *slot = Some(index);
            }
        } else {
            *self
                .mapping
                .get_mut(page)
                .ok_or("Kurenai menu page out of range")? = Some(index);
        }
        self.pages.push(ui::texture(&bytes, mode)?);
        Ok(())
    }

    fn read(&mut self, assets: &Assets<impl ReadAt>, archive: &str, addr: usize) -> Result<()> {
        let entry = assets.disc.find(archive)?;
        let file = assets.disc.file(&entry);
        for row in assets.object(addr, 16)? {
            let mode = u32_le(row, 8)?;
            if mode == u32::MAX {
                return Ok(());
            }
            self.read_page(&file, row, mode)?;
        }
        Err("Unterminated Kurenai menu texture directory".into())
    }
}

impl<S: ReadAt> Assets<S> {
    pub(crate) fn menu_sprites<const N: usize>(&self, addr: usize) -> Result<[Sprite; N]> {
        let mut entries = [Sprite::default(); N];
        for (sprite, row) in entries
            .iter_mut()
            .zip(self.table(addr, N * 12)?.chunks_exact(12))
        {
            *sprite = Sprite::decode(row)?;
        }
        Ok(entries)
    }

    pub fn menu_art(&self, screen: Screen) -> Result<Art> {
        self.menu_art_with_costumes(screen, [0; 2])
    }

    /// Player Select uses each saved outfit converted to its player type.
    /// Results retain the active costume supplied in Screen::Results.
    pub fn menu_art_with_costumes(&self, screen: Screen, costumes: [u8; 2]) -> Result<Art> {
        let mut scroll = [0.; 14];
        let row = self.table(0x2c3670, 56)?;
        for (i, value) in scroll.iter_mut().enumerate() {
            *value = float(row, i * 4)?;
        }
        let mut art = Art {
            screen,
            pages: Vec::new(),
            backdrops: Vec::new(),
            cast: Vec::new(),
            effects: Vec::new(),
            flares: Vec::new(),
            players: None,
            options: Box::new(self.option_graphics()?),
            items: Box::new(self.item_graphics()?),
            results: Box::new(self.result_graphics()?),
            round: None,
            gallery: None,
            selector: Vec::new(),
            missions: Box::new(self.mission_graphics()?),
            title: self.menu_sprites(0x2c35d0)?,
            glyphs: self.menu_sprites(0x2c36b0)?,
            scroll,
            mapping: [None; 64],
            extra: Vec::new(),
        };
        const GRAPHICS: &str = "ARC/GTEX.BIN";
        const RESULTS: &str = "ARC/RESULTS.BIN";
        match screen {
            Screen::Title => art.read(self, GRAPHICS, 0x2b5ee0)?,
            Screen::Loading(episode) => {
                if episode >= 18 {
                    return Err(format!("No Kurenai loading art for episode {episode}"));
                }
                let file = self.disc.find(GRAPHICS)?;
                let table = self.table(0x2b5b80 + usize::from(episode) * 48, 32)?;
                for row in table.chunks_exact(16) {
                    art.read_page(&self.disc.file(&file), row, u32_le(row, 8)?)?;
                }
                if art.mapping[8].is_none() || art.mapping[12].is_none() {
                    return Err("Missing Kurenai loading background or runner".into());
                }
                art.selector = self.menu_sprites::<34>(0x351070)?.into();
            }
            Screen::Startup | Screen::AutoSave | Screen::Options => {
                if screen == Screen::Options {
                    art.read(self, "ARC/OPTION.BIN", 0x2b8940)?;
                }
                // Scene 10 also runs over the options. Its nine texture
                // sheets occupy the extra texture buffers.
                let mapping = art.mapping;
                art.read(self, "ARC/MEMCARDJ.BIN", 0x2b7d10)?;
                art.mapping = mapping;
                if art.extra.len() != 9 {
                    return Err("Missing Kurenai card message textures".into());
                }
            }
            Screen::Players => {
                art.players = Some(Box::new(self.player_graphics()?));
                art.read(self, GRAPHICS, 0x2b6db0)?;
                art.read(self, "ARC/PLSEL.BIN", 0x2b6df0)?;
            }
            Screen::Gallery(page) => {
                art.gallery = Some(Box::new(self.gallery_graphics(&mut art, page)?));
            }
            Screen::Practice | Screen::Survival => {
                let (textures, records, count) = if screen == Screen::Practice {
                    (0x2b84d0, 0x3d3ae0, 66)
                } else {
                    (0x2b8010, 0x37f110, 40)
                };
                art.read(self, "ARC/EXTRA.BIN", textures)?;
                art.selector = self
                    .table(records, count * 12)?
                    .chunks_exact(12)
                    .map(Sprite::decode)
                    .collect::<Result<_>>()?;
            }
            Screen::PracticeResult | Screen::SurvivalResult => {
                let practice = screen == Screen::PracticeResult;
                art.read(
                    self,
                    "ARC/EXTRA.BIN",
                    if practice { 0x2b84a0 } else { 0x2b7fe0 },
                )?;
                art.round = Some(Box::new(self.round_graphics(practice, art.extra(0))?));
            }
            Screen::Missions => art.read(self, "ARC/MISSSEL.BIN", 0x2b6e20)?,
            Screen::Items => {
                art.read(self, GRAPHICS, 0x2b5af0)?;
                art.read(self, "ARC/ISEL.BIN", 0x2b6f50)?;
            }
            Screen::Results {
                hero,
                rank,
                costume,
            } => {
                let h = hero as usize;
                art.read(self, GRAPHICS, 0x2b5af0)?;
                let resident = art.pages.len();
                match rank {
                    0 => art.read(self, RESULTS, 0x2b75a0 + h * 176)?,
                    4 => art.read(self, RESULTS, 0x2b7010 + h * 240)?,
                    1..=3 if costume < 5 => {
                        art.read(self, RESULTS, [0x2b71f0, 0x2b7380][h])?;
                        art.read(
                            self,
                            RESULTS,
                            self.pointer(0x2b7570 + (h * 5 + costume as usize) * 4)?,
                        )?;
                    }
                    _ => return Err("Invalid Kurenai result scene".into()),
                }
                art.results.scene_textures = art.pages.len() - resident;
            }
            Screen::Abilities { hero, id } if id < 15 => {
                // The common button sheet survives the switch out of the ranking scene.
                let file = self.disc.find(RESULTS)?;
                let row = self.table(0x2b71f0 + 4 * 16, 16)?;
                art.read_page(&self.disc.file(&file), row, u32_le(row, 8)?)?;
                // Extra pages from the initial scene remain resident as
                // individual explanations are loaded over it.
                let mut resident = art.pages.len();
                art.read(self, RESULTS, self.pointer(0x2b7c90 + hero as usize * 4)?)?;
                if id != 0 {
                    resident = art.pages.len();
                    art.read(
                        self,
                        RESULTS,
                        self.pointer(0x2b7c90 + id as usize * 8 + hero as usize * 4)?,
                    )?;
                }
                art.results.scene_textures = art.pages.len() - resident;
            }
            Screen::Abilities { .. } => return Err("Invalid Kurenai ability scene".into()),
        }
        self.menu_effects(&mut art)?;
        self.menu_models(&mut art, costumes)?;
        Ok(art)
    }
}
