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
    pub strips: Vec<Strip>,
    pub textures: Vec<Image>,
    pub texture_names: Vec<String>,
}

/// One VU packet. Index offsets count each triangle once in the
/// original order of the SMP models and their material batches.
pub struct Strip {
    pub indices: std::ops::Range<u32>,
    pub bounds: [[f32; 3]; 2],
    reversed: u64,
}

impl Strip {
    fn read(start: u32, data: &[u8], reversed: &[bool]) -> Result<Self> {
        if !(1..=64).contains(&reversed.len()) {
            return Err("Invalid Kurenai background strip size".into());
        }
        let mut low = [i16::MAX; 3];
        let mut high = [i16::MIN; 3];
        for i in 0..8 {
            let p = crate::short3(data, 6 * i)?;
            for j in 0..3 {
                low[j] = low[j].min(p[j]);
                high[j] = high[j].max(p[j]);
            }
        }
        Ok(Self {
            indices: start..start + 3 * reversed.len() as u32,
            bounds: [low.map(f32::from), high.map(f32::from)],
            reversed: reversed
                .iter()
                .rev()
                .fold(0, |m, &bit| (m << 1) | u64::from(bit)),
        })
    }

    pub fn reversed(&self, index: u32) -> bool {
        self.reversed & (1 << ((index - self.indices.start) / 3)) != 0
    }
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
    /// Non-banked page that the background animation renders into.
    pub animated_texture: Option<usize>,
    pub batches: Vec<Batch>,
}

/// The stage sets GREATER for both Z and alpha. Failed alpha can
/// suppress all writes, keep color only, or keep RGB but preserve alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlphaTest {
    Greater(u8),
    FramebufferOnly,
    RgbOnly(u8),
}

impl AlphaTest {
    fn read(packet: &[u8]) -> Result<Self> {
        // A+D writes TEXFLUSH, TEX0_1, TEX1_1, MIPTBP1_1, MIPTBP2_1 and TEST_1.
        if packet.len() != 7 * 16
            || u32_le(packet, 0)? != 0x8006
            || u32_le(packet, 8)? != 14
            || u32_le(packet, 6 * 16 + 8)? != 0x47
        {
            return Err("Invalid Kurenai background register packet".into());
        }
        let test = u32_le(packet, 6 * 16)?;
        let reference = (test >> 4) as u8;
        match test & !0xff0 {
            0x7000d => Ok(Self::Greater(reference)),
            0x7100d if reference == 255 => Ok(Self::FramebufferOnly),
            0x7300d => Ok(Self::RgbOnly(reference)),
            _ => Err(format!("Unsupported Kurenai background TEST {test:x}")),
        }
    }
}

/// One consecutive run of triangles with matching texture and GS PRIM.ABE.
pub struct Batch {
    pub texture: Option<usize>,
    pub translucent: bool,
    pub test: AlphaTest,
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

    pub(crate) fn read_model(
        data: &[u8],
        textures: &mut Vec<Image>,
        pixels: &mut usize,
        mut strips: Option<&mut Vec<Strip>>,
    ) -> Result<(Vec<Self>, Vec<String>)> {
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
            *pixels += 1 << (w + h);
            if *pixels > 16 * 1024 * 1024 {
                return Err("Excessive Kurenai SMP texture memory".into());
            }
        }
        let mut tests = Vec::with_capacity(count);
        let area = stages::area_with_materials(
            data,
            |packet| {
                tests.push(AlphaTest::read(packet)?);
                Ok(())
            },
            |data, winding| {
                if let Some(strips) = strips.as_deref_mut() {
                    let start = strips.last().map_or(0, |s| s.indices.end);
                    strips.push(Strip::read(start, data, winding)?);
                }
                Ok(())
            },
        )?;
        if tests.len() != count {
            return Err("Missing Kurenai background register packet".into());
        }
        let base = textures.len();
        let triangles = area.triangles;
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
                    test: tests[triangle.texture],
                    vertices: Vec::new(),
                    indices: Vec::new(),
                });
            }
            batches.last_mut().unwrap().triangle(triangle.vertices);
        }
        textures.extend(area.textures);
        Ok((batches, area.texture_names))
    }
}

impl Chunk {
    pub fn late(&self) -> bool {
        (1..=15).contains(&self.material)
    }

    fn new(model: Model, batches: Vec<Batch>) -> Self {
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
            animated_texture: if (8..=15).contains(&model.material) {
                batches.first().and_then(|b| b.texture)
            } else {
                None
            },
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
        self.layout.visibility(stage, player, status, judgment, cut)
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
        self.visible_mask(resident, mask)
    }

    pub fn visible_mask(&self, resident: &Residency, mask: u32) -> impl Iterator<Item = usize> {
        self.layout
            .visible_models(resident, mask)
            .map(|model| usize::from(model.index))
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn scenery(&self, stage: &Stage) -> Result<Scenery> {
        let layout = self.scenery_layout(stage)?;
        let bytes = darkness::read(&self.disc, &stage.background, 32 * 1024 * 1024)?;
        let mut chunks = Vec::with_capacity(layout.models.len());
        let mut textures = Vec::new();
        let mut texture_names = Vec::new();
        let mut pixels = 0;
        let mut strips = Vec::new();
        for &model in &layout.models {
            let data = slice(&bytes, model.offset as usize, model.bytes as usize)?;
            let (batches, names) =
                Batch::read_model(data, &mut textures, &mut pixels, Some(&mut strips)).map_err(
                    |e| {
                        format!(
                            "{} file {}, model {}: {e}",
                            stage.background, model.file, model.model
                        )
                    },
                )?;
            chunks.push(Chunk::new(model, batches));
            texture_names.extend(names);
        }
        Ok(Scenery {
            layout,
            chunks,
            strips,
            textures,
            texture_names,
        })
    }
}
