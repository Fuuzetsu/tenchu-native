//! Kurenai SMP files hold several independent models per load. The stage
//! controller checks a model slot by bank before deciding to replace it.
use super::{Assets, Stage};
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};
use std::ops::Range;

mod effects;
mod environment;
mod fog;
mod gtex;
mod landscape;
mod lighting;
mod mesh;
mod shade;
mod sky;

pub use effects::EffectGroup;
pub use environment::Environment;
pub use fog::Fog;
pub use gtex::SceneTexture;
pub use landscape::{Landscape, LandscapeQuad};
pub use lighting::{Darkness, Light, Material, ModelLighting};
pub use mesh::{AlphaTest, Batch, Chunk, Scenery, Vertex, Visibility};
pub use sky::Sky;

const SLOTS: usize = 24;
const HEADER: usize = 72 + SLOTS * 8;

#[derive(Clone, Debug, Default)]
pub struct Layout {
    files: [Range<usize>; SLOTS],
    models: Vec<Model>,
    initial: Residency,
    background: [u32; 32],
    cutscene: [u32; 32],
    areas: [u32; 32],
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
    /// Check each bank against the loaded SMP model directory.
    pub fn accepts(&self, resident: &Residency) -> bool {
        resident.models.iter().enumerate().all(|(i, slot)| {
            slot.is_none_or(|s| {
                self.models.get(usize::from(s.index)).is_some_and(|m| {
                    m.file == s.file && usize::from(m.model) == i && m.block == s.block
                })
            })
        })
    }

    pub fn visibility(
        &self,
        stage: &Stage,
        player: [f32; 3],
        status: u32,
        judgment: i16,
        cut: usize,
    ) -> Visibility {
        let block = stage
            .events
            .first()
            .map_or(0, |grid| usize::from(grid.lookup(player)));
        let mask = |table: &[u32; 32]| table.get(block).copied().unwrap_or_default();
        let areas = mask(&self.areas);
        if status & 0x30 != 0 {
            return Visibility {
                background: 0,
                areas,
            };
        }
        if status & 1 == 0 {
            return Visibility {
                background: mask(&self.background),
                areas,
            };
        }
        if matches!((stage.episode, judgment), (16, 5) | (17, 4)) {
            return if cut < 3 {
                Visibility {
                    background: 0x103,
                    areas: 0x1000,
                }
            } else {
                Visibility {
                    background: 0xc483c,
                    areas: 0xc00,
                }
            };
        }
        Visibility {
            background: mask(&self.cutscene),
            areas,
        }
    }

    /// Preserve modelListAdd order within groups 0 and 7. The same
    /// sequence drives model display, animated textures and water draws.
    pub fn visible_models(&self, resident: &Residency, mask: u32) -> impl Iterator<Item = &Model> {
        [false, true].into_iter().flat_map(move |late| {
            resident
                .models
                .iter()
                .enumerate()
                .filter_map(move |(i, slot)| {
                    let slot = slot.as_ref()?;
                    let model = self.models.get(usize::from(slot.index))?;
                    (mask & (1 << i) != 0
                        && (1..=15).contains(&model.material) == late
                        && model.file == slot.file
                        && usize::from(model.model) == i
                        && model.block == slot.block)
                        .then_some(model)
                })
        })
    }

    /// A background file can contain several primary blocks plus entries
    /// such as block 103 for their late draws. Match the logical blocks,
    /// then keep the complete directory in installation order.
    pub fn area_models(&self, areas: u32) -> impl Iterator<Item = &Model> {
        self.files
            .iter()
            .map(|range| &self.models[range.clone()])
            .filter(move |file| {
                file.iter()
                    .any(|m| m.block < 32 && areas & (1 << m.block) != 0)
            })
            .flatten()
    }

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
        let init = self.stage_init(stage.episode)?;
        let masks = |offset| -> Result<[u32; 32]> {
            let pointer = self.pointer(init + offset)?;
            let mut masks = [0; 32];
            if pointer != 0 {
                let bytes = self.table(pointer, 128)?;
                for (i, mask) in masks.iter_mut().enumerate() {
                    *mask = u32_le(bytes, i * 4)?;
                }
            }
            Ok(masks)
        };
        let mut layout = Layout {
            background: masks(36)?,
            cutscene: masks(40)?,
            areas: masks(44)?,
            ..Layout::default()
        };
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

fn difference(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn vector(data: &[u8], at: usize) -> Result<[f32; 3]> {
    Ok([float(data, at)?, float(data, at + 4)?, float(data, at + 8)?])
}
