//! Kurenai SMP files hold several independent models per load. The stage
//! controller checks a model slot by bank before deciding to replace it.
use super::{Assets, Stage};
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};
use std::ops::Range;

mod gtex;
mod mesh;

pub use gtex::SceneTexture;
pub use mesh::{Batch, Chunk, Scenery, Vertex, Visibility};

const SLOTS: usize = 24;
const HEADER: usize = 72 + SLOTS * 8;

#[derive(Clone, Debug, Default)]
pub struct Layout {
    files: [Range<usize>; SLOTS],
    models: Vec<Model>,
    initial: Residency,
}

#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub file: u8,
    pub model: u8,
    pub block: u8,
    pub material: u16,
    pub flags: u32,
    pub pattern: [u32; 2],
    pub speed: f32,
    pub offset: u32,
    pub bytes: u32,
    index: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Slot {
    index: u16,
    file: u8,
    block: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Residency {
    models: [Option<Slot>; SLOTS],
}

impl Layout {
    pub fn initial(&self) -> Residency {
        self.initial
    }

    pub fn entries(&self, file: u8) -> &[Model] {
        self.files
            .get(usize::from(file))
            .map_or(&[], |range| &self.models[range.clone()])
    }

    pub fn contains(&self, file: u8) -> bool {
        !self.entries(file).is_empty()
    }
}

impl Residency {
    pub fn block(&self, model: u8) -> Option<u16> {
        self.models
            .get(usize::from(model))?
            .map(|s| u16::from(s.block))
    }

    pub fn file(&self, model: u8) -> Option<u8> {
        self.models.get(usize::from(model))?.map(|s| s.file)
    }

    pub fn evict(&mut self, mask: u32) {
        for (index, slot) in self.models.iter_mut().enumerate() {
            if mask & (1 << index) != 0 {
                *slot = None;
            }
        }
    }

    /// Install one directory entry, preserving writes to repeated model slots.
    pub fn install(&mut self, entry: &Model) {
        if let Some(slot) = self.models.get_mut(usize::from(entry.model)) {
            *slot = Some(Slot {
                index: entry.index,
                file: entry.file,
                block: entry.block,
            });
        }
    }

    /// Complete one BackMdlCtrlProc request synchronously. A resident
    /// bank/block pair skips even the optional eviction list.
    pub fn load(
        &mut self,
        layout: &Layout,
        bank: u8,
        file: u8,
        block: u16,
        evictions: u32,
    ) -> bool {
        if bank >= 8 || !layout.contains(file) || self.block(bank) == Some(block) {
            return false;
        }
        self.evict(evictions | (1 << bank));
        for entry in layout.entries(file) {
            self.install(entry);
        }
        true
    }
}

impl<S: ReadAt> Assets<S> {
    /// Load only the model directories needed for simulation and save states.
    pub fn scenery_layout(&self, stage: &Stage) -> Result<Layout> {
        let entry = self.disc.find(&stage.background)?;
        let archive = self.disc.file(&entry);
        let header = archive.read(0, HEADER)?;
        if &header[..4] != b"TgBP" || u32_le(&header, 8)? != 1 {
            return Err(format!(
                "Invalid Kurenai SMP header in {}",
                stage.background
            ));
        }
        let mut layout = Layout::default();
        let mut previous = HEADER as u32;
        for (file, window) in header[72..].chunks_exact(8).enumerate() {
            let start = u32_le(window, 0)?;
            let bytes = u32_le(window, 4)?;
            if bytes == 0 {
                continue;
            }
            let end = start
                .checked_add(bytes)
                .ok_or("Kurenai SMP extent overflow")?;
            if start < previous || bytes < 64 || end > entry.size {
                return Err(format!("Invalid Kurenai SMP file {file}"));
            }
            previous = end;
            let directory =
                archive.read(u64::from(start), (bytes as usize).min((SLOTS + 1) * 32))?;
            let count = u32_le(&directory, 0)? as usize;
            if !(1..=SLOTS).contains(&count) || (count + 1) * 32 > directory.len() {
                return Err("Invalid Kurenai SMP model count".into());
            }
            let first = layout.models.len();
            for i in 1..=count {
                let at = i * 32;
                let offset = u32_le(&directory, at)?;
                let limit = if i == count {
                    bytes
                } else {
                    u32_le(&directory, at + 32)?
                };
                let model = directory[at + 4];
                if usize::from(model) >= SLOTS
                    || offset < (count + 1) as u32 * 32
                    || offset & 15 != 0
                    || limit > bytes
                    || limit <= offset
                {
                    return Err(format!("Invalid Kurenai SMP file {file}, model {i}"));
                }
                layout.models.push(Model {
                    file: file as u8,
                    model,
                    block: directory[at + 5],
                    material: u16_le(&directory, at + 6)?,
                    pattern: [u32_le(&directory, at + 8)?, u32_le(&directory, at + 12)?],
                    speed: float(&directory, at + 16)?,
                    flags: u32_le(&directory, at + 20)?,
                    offset: start + offset,
                    bytes: limit - offset,
                    index: layout.models.len() as u16,
                });
            }
            layout.files[file] = first..layout.models.len();
        }
        let mut initial = Residency::default();
        for request in &stage.initial {
            let (bank, file) = (request.bank, request.file);
            if !layout.contains(file) {
                return Err(format!("Missing Kurenai SMP initial file {file}"));
            }
            initial.load(&layout, bank, file, request.block, request.evictions);
        }
        layout.initial = initial;
        Ok(layout)
    }
}
