use super::{Assets, Layout, Model, Residency, Stage};
use crate::{
    ReadAt, Result,
    darkness::{self, stages},
    pixels::Image,
    slice, u32_le,
};

pub struct Scenery {
    pub layout: Layout,
    pub chunks: Vec<Chunk>,
    pub textures: Vec<Image>,
    pub texture_names: Vec<String>,
    background: [u32; 32],
    cutscene: [u32; 32],
    areas: [u32; 32],
}

pub struct Chunk {
    pub file: u8,
    pub model: u8,
    pub block: u8,
    pub material: u16,
    pub flags: u32,
    /// GS ALPHA_1 blend equation.
    pub alpha: u8,
    pub pattern: [u32; 2],
    pub speed: f32,
    pub batches: Vec<Batch>,
}

/// One consecutive run of triangles with matching texture and GS PRIM.ABE.
pub struct Batch {
    pub texture: Option<usize>,
    pub translucent: bool,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    /// GS modulation uses 0x80 as unity. RGB may be greater than 1.
    pub color: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visibility {
    pub background: u32,
    pub areas: u32,
}

impl From<stages::Vertex> for Vertex {
    fn from(vertex: stages::Vertex) -> Self {
        let [r, g, b] = vertex.color.map(|v| f32::from(v) / 128.);
        Self {
            position: vertex.position,
            uv: vertex.uv,
            color: [r, g, b, 1.],
        }
    }
}

impl Batch {
    fn triangle(&mut self, vertices: [stages::Vertex; 3]) {
        // A strip carries two vertices forward, with alternating winding.
        let previous = self.indices.len().saturating_sub(3)..self.indices.len();
        for vertex in vertices.map(Vertex::from) {
            let index = self.indices[previous.clone()]
                .iter()
                .copied()
                .find(|&i| self.vertices[i as usize] == vertex)
                .unwrap_or_else(|| {
                    let index = self.vertices.len() as u32;
                    self.vertices.push(vertex);
                    index
                });
            self.indices.push(index);
        }
    }
}

impl Chunk {
    pub fn late(&self) -> bool {
        (1..=15).contains(&self.material)
    }

    fn new(model: Model, triangles: Vec<stages::Triangle>, base: usize) -> Self {
        let mut batches: Vec<Batch> = Vec::new();
        for triangle in triangles {
            let texture = Some(base + triangle.texture);
            let translucent = triangle.translucent;
            if batches
                .last()
                .is_none_or(|b| b.texture != texture || b.translucent != translucent)
            {
                batches.push(Batch {
                    texture,
                    translucent,
                    vertices: Vec::new(),
                    indices: Vec::new(),
                });
            }
            batches.last_mut().unwrap().triangle(triangle.vertices);
        }
        Self {
            file: model.file,
            model: model.model,
            block: model.block,
            material: model.material,
            flags: model.flags,
            alpha: match model.material {
                2 | 5 | 9 | 13 => 0x48,
                6 | 10 | 14 => 0x49,
                7 | 11 | 15 => 0x42,
                _ => 0x44,
            },
            pattern: model.pattern,
            speed: model.speed,
            batches,
        }
    }
}

impl Scenery {
    pub fn initial(&self) -> Residency {
        self.layout.initial()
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

    pub fn visible(
        &self,
        resident: &Residency,
        stage: &Stage,
        player: [f32; 3],
        status: u32,
    ) -> impl Iterator<Item = usize> {
        self.visible_in_cut(resident, stage, player, status, 0, 0)
    }

    /// Preserve modelListAdd order within groups 0 and 7.
    pub fn visible_in_cut(
        &self,
        resident: &Residency,
        stage: &Stage,
        player: [f32; 3],
        status: u32,
        judgment: i16,
        cut: usize,
    ) -> impl Iterator<Item = usize> {
        let mask = self
            .visibility(stage, player, status, judgment, cut)
            .background;
        [false, true].into_iter().flat_map(move |late| {
            resident
                .models
                .iter()
                .enumerate()
                .filter_map(move |(i, model)| {
                    let slot = model.as_ref()?;
                    let index = usize::from(slot.index);
                    let chunk = self.chunks.get(index)?;
                    (mask & (1 << i) != 0
                        && chunk.late() == late
                        && chunk.file == slot.file
                        && chunk.model as usize == i
                        && chunk.block == slot.block)
                        .then_some(index)
                })
        })
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn scenery(&self, stage: &Stage) -> Result<Scenery> {
        let layout = self.scenery_layout(stage)?;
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
        let bytes = darkness::read(&self.disc, &stage.background, 32 * 1024 * 1024)?;
        let mut chunks = Vec::with_capacity(layout.models.len());
        let mut textures = Vec::new();
        let mut texture_names = Vec::new();
        let mut pixels = 0;
        for &model in &layout.models {
            let data = slice(&bytes, model.offset as usize, model.bytes as usize)?;
            // Bound the total expanded allocation even for overlapping pixel offsets.
            let table = u32_le(data, 0x28)? as usize;
            let count = u32_le(data, 0x24)? as usize;
            if count > 128 {
                return Err("Invalid Kurenai SMP texture count".into());
            }
            for header in slice(data, table, count * 0x480)?.chunks_exact(0x480) {
                let [w, h] = [header[0x43e], header[0x43f]];
                if w > 8 || h > 8 {
                    return Err("Invalid Kurenai SMP texture dimensions".into());
                }
                pixels += 1 << (w + h);
                if pixels > 16 * 1024 * 1024 {
                    return Err("Excessive Kurenai SMP texture memory".into());
                }
            }
            let area = stages::area(data).map_err(|e| {
                format!(
                    "{} file {}, model {}: {e}",
                    stage.background, model.file, model.model
                )
            })?;
            chunks.push(Chunk::new(model, area.triangles, textures.len()));
            textures.extend(area.textures);
            texture_names.extend(area.texture_names);
        }
        Ok(Scenery {
            layout,
            chunks,
            textures,
            texture_names,
            background: masks(36)?,
            cutscene: masks(40)?,
            areas: masks(44)?,
        })
    }
}
