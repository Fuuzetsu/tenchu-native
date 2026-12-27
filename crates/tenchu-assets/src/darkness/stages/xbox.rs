use super::{Area, Layer, Region, Stage, Triangle, Vertex, float, texture};
use crate::{ReadAt, Result, darkness::archive::Archive, disc::Disc, slice, text, u16_le, u32_le};

// Xbox-exclusive stages use contiguous background segments in G.CON,
// with one texture directory per area in T.CON.
pub(super) fn regions(id: u8) -> Option<Vec<Region>> {
    let count = match id {
        29 => 2,
        30 => 1,
        _ => return None,
    };
    Some(
        (0..count)
            .map(|variant| Region {
                variant,
                layers: vec![Layer {
                    area: variant as usize,
                    kind: 0,
                }],
            })
            .collect(),
    )
}

pub(super) fn load(
    disc: &Disc<impl ReadAt>,
    id: u8,
    mut regions: Vec<Region>,
    selected: Option<usize>,
) -> Result<Stage> {
    if let Some(index) = selected {
        regions = vec![regions.get(index).ok_or("Missing RFD area")?.clone()];
    }
    let backgrounds = Backgrounds::open(disc)?;
    let mut areas = Vec::new();
    for region in &mut regions {
        let group = if id == 29 {
            format!("st29_a{:02}", region.variant)
        } else {
            "st30".to_owned()
        };
        let mut area = Area {
            offset: 0,
            triangles: Vec::new(),
            textures: Vec::new(),
            texture_names: Vec::new(),
        };
        let prefix = format!("st{id}/{group}");
        let first = backgrounds.group(disc, &prefix, 0)?;
        let last = u32_le(&first, 32)?;
        if !(1..=8).contains(&last) {
            return Err("Invalid RFD background segment count".into());
        }
        let mut add = |data: &[u8]| {
            segment(data, &mut area, |key| {
                backgrounds.texture(disc, &format!("{group}.con/{key}.dds"))
            })
        };
        add(&first[36..])?;
        for i in 1..=last {
            add(&backgrounds.group(disc, &prefix, i)?)?;
        }
        region.layers[0].area = areas.len();
        areas.push(area);
    }
    Ok(Stage { id, regions, areas })
}

/// Read-only access to the Xbox scenery archives, independent of the game's
/// eight live room slots and its pending disc requests.
pub struct Backgrounds {
    models: Archive,
    textures: Archive,
}

impl Backgrounds {
    pub fn open(disc: &Disc<impl ReadAt>) -> Result<Self> {
        Ok(Self {
            models: Archive::open(disc, "MEDIA/G.CON")?,
            textures: Archive::open(disc, "MEDIA/T.CON")?,
        })
    }

    pub fn group(&self, disc: &Disc<impl ReadAt>, path: &str, index: u32) -> Result<Vec<u8>> {
        self.models.read(disc, &format!("{path}_{index:02}.bgm"))
    }

    pub fn texture(&self, disc: &Disc<impl ReadAt>, path: &str) -> Result<texture::Image> {
        texture::dds(&self.textures.read(disc, path)?).map_err(|e| format!("{path}: {e}"))
    }

    pub fn has_texture(&self, path: &str) -> bool {
        self.textures.files.iter().any(|file| file.name == path)
    }
}

pub struct BackgroundGroup<'a> {
    pub vertices: &'a [u8],
    pub indices: &'a [u8],
    pub parts: &'a [u8],
}

impl<'a> BackgroundGroup<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let count = u32_le(data, 0)? as usize;
        if !(3..=65535).contains(&count) {
            return Err("Invalid RFD background vertex count".into());
        }
        let points = slice(data, 4, count * 24)?;
        let at = 4 + points.len();
        let count = u32_le(data, at)? as usize;
        if !(3..=65535).contains(&count) {
            return Err("Invalid RFD background strip".into());
        }
        let indices = slice(data, at + 4, count * 2)?;
        let at = at + 4 + indices.len();
        let batches = u32_le(data, at)? as usize;
        if !(1..=512).contains(&batches) {
            return Err("Invalid RFD background batches".into());
        }
        Ok(Self {
            vertices: points,
            indices,
            parts: slice(data, at + 4, batches * 80)?,
        })
    }
}

fn segment(
    data: &[u8],
    area: &mut Area,
    load: impl Fn(&str) -> Result<texture::Image>,
) -> Result<()> {
    let group = BackgroundGroup::parse(data)?;
    let points = group.vertices;
    let indices = group.indices;
    let count = indices.len() / 2;
    let vertex = |index: u16| -> Result<Vertex> {
        let b = slice(points, usize::from(index) * 24, 24)?;
        Ok(Vertex {
            position: [float(b, 0)?, -float(b, 4)?, float(b, 8)?],
            uv: [float(b, 16)?, float(b, 20)?],
            color: [b[14], b[13], b[12]].map(|v| v.div_ceil(2)),
        })
    };
    for batch in group.parts.chunks_exact(80) {
        let name = text(&batch[20..52])?.to_ascii_lowercase();
        let start = u32_le(batch, 0)? as usize;
        let len = u32_le(batch, 4)? as usize;
        if start.checked_add(len).is_none_or(|end| end > count) {
            return Err("RFD background strip out of range".into());
        }
        if len < 3
            || matches!(
                name.as_str(),
                "yajirusi" | "yazirusi" | "yazirushi" | "uemizu"
            )
        {
            continue;
        }
        let texture = if let Some(i) = area.texture_names.iter().position(|v| v == &name) {
            i
        } else {
            let index = area.textures.len();
            area.textures.push(load(&name)?);
            area.texture_names.push(name);
            index
        };
        for i in 0..len - 2 {
            let pos = (start + i) * 2;
            let mut ids = [
                u16_le(indices, pos)?,
                u16_le(indices, pos + 2)?,
                u16_le(indices, pos + 4)?,
            ];
            if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                continue;
            }
            if i % 2 == 1 {
                ids.swap(0, 1);
            }
            let [a, b, c] = ids.map(vertex);
            area.triangles.push(Triangle {
                texture,
                vertices: [a?, b?, c?],
                translucent: batch[52] != 0,
            });
        }
    }
    Ok(())
}
