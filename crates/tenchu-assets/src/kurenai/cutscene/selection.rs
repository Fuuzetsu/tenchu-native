//! CSelEpisodeTbl, indexed by the first entry with the requested unlock number.
use super::{Assets, ReadAt, Result, i16_le, u32_le};
use crate::kurenai::{BackgroundBlock, Stage};

pub struct Selection {
    pub episode: u8,
    pub scene: usize,
    pub next: Option<usize>,
    pub areas: u32,
    blocks: usize,
}

impl Selection {
    fn read(row: &[u8]) -> Result<Self> {
        let next = i16_le(row, 20)?;
        Ok(Self {
            episode: i16_le(row, 18)?
                .try_into()
                .map_err(|_| "Invalid Kurenai gallery episode")?,
            scene: i16_le(row, 16)?
                .try_into()
                .map_err(|_| "Invalid Kurenai gallery scene")?,
            next: (next >= 0).then_some(next as usize),
            areas: u32_le(row, 28)?,
            blocks: u32_le(row, 24)? as usize,
        })
    }
}

impl<S: ReadAt> Assets<S> {
    fn gallery_entry(&self, matches: impl Fn(u8, usize, i16) -> bool) -> Result<Selection> {
        for row in self.object(0x34d7d0, 32)? {
            if i16_le(row, 16)? < 0 {
                break;
            }
            let entry = Selection::read(row)?;
            if matches(entry.episode, entry.scene, i16_le(row, 22)?) {
                return Ok(entry);
            }
        }
        Err("Unknown Kurenai gallery entry".into())
    }

    pub fn playhouse(&self, unlock: u8) -> Result<Selection> {
        self.gallery_entry(|_, _, id| id == i16::from(unlock))
    }

    pub fn playhouse_scene(&self, episode: u8, scene: usize) -> Result<Selection> {
        self.gallery_entry(|ep, cut, _| episode == ep && scene == cut)
    }

    pub fn playhouse_blocks(
        &self,
        stage: &Stage,
        selection: &Selection,
    ) -> Result<Vec<BackgroundBlock>> {
        if stage.episode != selection.episode {
            return Err("Kurenai gallery stage mismatch".into());
        }
        let entry = self.disc.find(&stage.background)?;
        let header = self.disc.file(&entry).read(0, 2048)?;
        self.load_blocks(&header, entry.size, selection.blocks)
    }
}
