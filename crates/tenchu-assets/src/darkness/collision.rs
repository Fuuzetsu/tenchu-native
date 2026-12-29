use super::float;
use crate::{ReadAt, Result, disc::Disc, slice, u16_le, u32_le};

mod ground;
pub use ground::{Area, map_index};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Triangle {
    pub points: [[f32; 3]; 3],
    pub normal: [f32; 3],
    pub attributes: u32,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ground {
    pub origin: [f32; 2],
    pub dimensions: [usize; 2],
    pub cell_size: f32,
    pub heights: Vec<f32>,
    pub materials: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Collision {
    pub triangles: Vec<Triangle>,
    pub grounds: Vec<Ground>,
    pub selector: ground::Selector,
}

pub(crate) fn point(data: &[u8], at: usize) -> Result<[f32; 3]> {
    Ok([float(data, at)?, float(data, at + 4)?, float(data, at + 8)?])
}

#[derive(Clone, Copy, Debug)]
pub struct StageData {
    pub offset: u32,
    pub size: u32,
    // Faces supply three bits. Actor and effect queries index the same
    // row with a full byte, including the adjacent executable data.
    materials: [u8; 256],
    steps: [[u16; 10]; 8],
}

impl StageData {
    pub fn footstep(&self, surface: u8, step: u32) -> Result<u16> {
        self.steps
            .get(usize::from(surface))
            .and_then(|row| row.get(step as usize))
            .copied()
            .ok_or_else(|| format!("Invalid RFD footstep {step} on surface {surface}"))
    }

    pub fn material(&self, surface: u8) -> u8 {
        self.materials[usize::from(surface)]
    }
}

/// BOH spans, surface translation and step sounds from the retail Xbox executable.
pub fn stage_data(executable: &[u8], id: u8) -> Result<StageData> {
    if id >= 31 {
        return Err("Invalid RFD stage".into());
    }
    let word = |address| {
        u32_le(
            executable,
            super::data_offset(address)? + usize::from(id) * 4,
        )
    };
    let offset = word(0x4a9030)?;
    let size = word(0x4a90b0)?;
    let materials = super::data_offset(word(0x4a6168)?)?;
    let sounds = super::data_offset(word(0x4a6080)?)?;
    let mut steps = [[0; 10]; 8];
    for (i, sound) in steps.iter_mut().flatten().enumerate() {
        *sound = u16_le(executable, sounds + i * 2)?;
    }
    Ok(StageData {
        steps,
        offset,
        size,
        materials: slice(executable, materials, 256)?.try_into().unwrap(),
    })
}

pub fn load(disc: &Disc<impl ReadAt>, id: u8) -> Result<Collision> {
    load_layout(disc, id, 0)
}

pub fn load_layout(disc: &Disc<impl ReadAt>, id: u8, layout: usize) -> Result<Collision> {
    if !matches!(id, 0..=18 | 26) && !(disc.is_xbox() && matches!(id, 29 | 30)) {
        return Err("Invalid stage".into());
    }
    let executable = super::executable(disc)?;
    let (at, size, archive) = if disc.is_xbox() {
        let stage = stage_data(&executable, id)?;
        (
            stage.offset as usize,
            stage.size as usize,
            "MEDIA/K2/STG/BOH.BIN",
        )
    } else {
        let column = usize::from(id) * 4;
        (
            u32_le(&executable, 0x3b20f0 - 0x0fff80 + column)? as usize,
            u32_le(&executable, 0x3b2160 - 0x0fff80 + column)? as usize,
            "STG/BOH.BIN",
        )
    };
    if size == 0 || size > 8 * 1024 * 1024 {
        return Err("Missing stage collision".into());
    }
    let entry = disc.find(archive)?;
    if at
        .checked_add(size)
        .is_none_or(|end| end > entry.size as usize)
    {
        return Err("Stage collision exceeds its archive".into());
    }
    let triangles = objects(&disc.file(&entry).read(at as u64, size)?)?;
    let path = if disc.is_xbox() {
        let map = if id == 16 { 0 } else { id };
        format!("MEDIA/K2/STG/BGH/ST{map:02}BGH.K2V")
    } else {
        let pointer = u32_le(
            super::address(&executable, 0x412d20 + usize::from(id) * 4, 4)?,
            0,
        )? as usize;
        let path = super::address(&executable, pointer, 96)?;
        let path = path.split(|&v| v == 0).next().unwrap();
        let path = std::str::from_utf8(path).map_err(|_| "Invalid Wrath of Heaven ground path")?;
        path.trim_start_matches('\\')
            .trim_end_matches(";1")
            .replace('\\', "/")
    };
    let data = super::read(disc, &path, 32 * 1024 * 1024)?;
    let (grounds, selector) = ground::load(disc, &executable, id, layout, &data)?;
    Ok(Collision {
        triangles,
        grounds,
        selector,
    })
}

/// A BOH group contains an 80-byte header and a run of 80-byte faces.
/// Keep the directory order, including door groups used by the live game.
pub struct Group<'a> {
    pub offset: usize,
    pub flags: u8,
    pub header: &'a [u8],
    pub faces: &'a [u8],
}

pub fn groups(data: &[u8]) -> Result<Vec<Group<'_>>> {
    let count = usize::from(u16_le(data, 0)?);
    if count == 0 || count > 4096 {
        return Err("Invalid collision object count".into());
    }
    let table = u32_le(data, 4)? as usize;
    let offsets = slice(data, table, count * 4)?;
    let mut groups = Vec::with_capacity(count);
    for row in offsets.chunks_exact(4) {
        let at = u32_le(row, 0)? as usize;
        let header = slice(data, at, 0x50)?;
        let count = usize::from(u16_le(header, 0)?);
        groups.push(Group {
            offset: at,
            flags: header[2],
            header,
            faces: slice(data, at + 0x50, count * 0x50)?,
        });
    }
    Ok(groups)
}

pub fn objects(data: &[u8]) -> Result<Vec<Triangle>> {
    let mut triangles = Vec::new();
    for group in groups(data)? {
        // Door panels are animated actors in the source game. The scenery
        // sandbox has no door controller, so leave their openings traversable.
        if group.flags & 0x50 != 0 {
            continue;
        }
        for face in group.faces.chunks_exact(0x50) {
            let points = [point(face, 0)?, point(face, 16)?, point(face, 32)?];
            let a: [f32; 3] = std::array::from_fn(|i| points[1][i] - points[0][i]);
            let b: [f32; 3] = std::array::from_fn(|i| points[2][i] - points[0][i]);
            if [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
            .iter()
            .all(|n| n.abs() < 0.00001)
            {
                continue;
            }
            let triangle = Triangle {
                points,
                normal: point(face, 48)?,
                attributes: u32_le(face, 12)?,
            };
            if triangle.normal.iter().any(|v| v.abs() > 1.01) {
                return Err("Invalid collision plane".into());
            }
            triangles.push(triangle);
        }
    }
    Ok(triangles)
}

pub fn ground(data: &[u8]) -> Result<Ground> {
    if slice(data, 0, 4)? != b"THIT" || u16_le(data, 4)? != 1 {
        return Err("Invalid ground grid".into());
    }
    let dimensions = [u16_le(data, 6)?, u16_le(data, 8)?].map(usize::from);
    let cell_size = float(data, 24)?;
    if dimensions.iter().any(|&n| n == 0 || n > 2048) || !(1.0..=1024.0).contains(&cell_size) {
        return Err("Invalid ground dimensions".into());
    }
    let count = (dimensions[0] + 1) * (dimensions[1] + 1);
    let at = u32_le(data, 48)? as usize;
    slice(data, at, count * 4)?;
    let heights = (0..count)
        .map(|i| float(data, at + i * 4))
        .collect::<Result<_>>()?;
    let materials = slice(data, u32_le(data, 52)? as usize, count)?.to_vec();
    Ok(Ground {
        origin: [float(data, 28)?, float(data, 36)?],
        dimensions,
        cell_size,
        heights,
        materials,
    })
}

impl Ground {
    pub fn cell(&self, x: usize, z: usize) -> Option<([[f32; 3]; 4], u8)> {
        let [width, height] = self.dimensions;
        if x >= width || z >= height {
            return None;
        }
        let i = z * (width + 1) + x;
        let h = [
            self.heights[i],
            self.heights[i + 1],
            self.heights[i + width + 1],
        ];
        let max = h.into_iter().fold(f32::NEG_INFINITY, f32::max);
        if max == 1.0 {
            return None;
        }
        let min = h.into_iter().fold(f32::INFINITY, f32::min);
        let [a, b, c, d] = if max - min < 100.0 {
            [h[0], h[1], h[2], h[1] + h[2] - h[0]]
        } else {
            [max; 4]
        };
        let left = self.origin[0] + x as f32 * self.cell_size;
        let top = self.origin[1] - z as f32 * self.cell_size;
        Some((
            [
                [left, a, top],
                [left + self.cell_size, b, top],
                [left, c, top - self.cell_size],
                [left + self.cell_size, d, top - self.cell_size],
            ],
            self.materials[i],
        ))
    }
}
