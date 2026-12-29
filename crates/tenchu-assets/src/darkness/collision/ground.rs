use super::{Ground, ground};
use crate::{ReadAt, Result, darkness, disc::Disc, slice, u32_le};

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Selector {
    stage: u8,
    area: Option<Area>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Area {
    width: f32,
    layer_height: f32,
    min_z: f32,
    size: f32,
    layers: usize,
    origin: [f32; 2],
    offsets: Vec<usize>,
    data: Vec<u8>,
}

fn address(data: &[u8], xbox: bool, address: usize, size: usize) -> Result<&[u8]> {
    if !xbox {
        return darkness::address(data, address, size);
    }
    darkness::xbox_address(data, address, size)
}

pub(super) fn load(
    disc: &Disc<impl ReadAt>,
    executable: &[u8],
    stage: u8,
    layout: usize,
    data: &[u8],
) -> Result<(Vec<Ground>, Selector)> {
    // Retail stage 18 aliases stage 13. The sandbox also exposes the unused
    // standalone ST18 scenery and its single THIT grid on the Xbox disc.
    if stage == 18 && disc.is_xbox() {
        return Ok((vec![ground(data)?], Selector { stage, area: None }));
    }
    let xbox = disc.is_xbox();
    let at = |a, n| address(executable, xbox, a, n);
    let pointer = |a| u32_le(at(a, 4)?, 0).map(|v| v as usize);
    let (sets, counts, areas) = if xbox {
        (0x4c0a00, 0x4c0af8, 0x4c0960)
    } else {
        (0x412e20, 0x412f00, 0x412d90)
    };
    let set = at(sets + usize::from(stage) * 8, 8)?;
    let first = set[4 + layout.min(2)] as i8;
    let count = usize::from(at(counts + usize::from(stage), 1)?[0]);
    if first < 0 || !(1..=8).contains(&count) {
        return Err("Invalid stage ground selection".into());
    }
    let table = u32_le(set, 0)? as usize + first as usize * 12;
    let mut grounds = Vec::new();
    for row in at(table, count * 12)?.chunks_exact(12) {
        grounds.push(ground(slice(
            data,
            u32_le(row, 0)? as usize,
            u32_le(row, 4)? as usize,
        )?)?);
    }
    let area = if matches!(stage, 0 | 1) {
        let row = at(pointer(areas + usize::from(stage) * 4)? + 8, 8)?;
        let path = format!(
            "{}/STG{stage:02}.SMP",
            if xbox { "MEDIA/K2/STG" } else { "STG" }
        );
        let entry = disc.find(&path)?;
        let offset = u32_le(row, 0)?;
        let size = u32_le(row, 4)?;
        if size > 2 * 1024 * 1024 || offset.checked_add(size).is_none_or(|end| end > entry.size) {
            return Err("Invalid ground area block".into());
        }
        let data = disc.file(&entry).read(u64::from(offset), size as usize)?;
        Some(Area::parse(data)?)
    } else {
        None
    };
    Ok((grounds, Selector { stage, area }))
}

impl Area {
    pub fn parse(data: Vec<u8>) -> Result<Self> {
        Self::parse_grid(data, false)
    }

    pub(crate) fn parse_grid(data: Vec<u8>, allow_flat: bool) -> Result<Self> {
        let float = |at| darkness::float(&data, at);
        let width = float(0)?;
        let layer_height = float(4)?;
        let min_z = float(8)?;
        let size = float(12)?;
        let layers = float(16)?;
        if width <= 0.0
            || (layer_height <= 0.0 && !(allow_flat && layer_height == 0.0 && layers == 1.0))
            || min_z >= 0.0
            || size < 1.0
            || width / size > 2048.0
            || -min_z / size > 2048.0
            || !(1.0..=4.0).contains(&layers)
            || layers.fract() != 0.0
            || width % size != 0.0
            || min_z % size != 0.0
        {
            return Err("Invalid ground area grid".into());
        }
        let mut offsets = Vec::new();
        let count = (width / size) as usize * (-min_z / size) as usize;
        for i in 0..layers as usize {
            let offset = u32_le(&data, 32 + i * 4)? as usize;
            slice(&data, offset, count)?;
            offsets.push(offset);
        }
        Ok(Self {
            width,
            layer_height,
            min_z,
            size,
            layers: layers as usize,
            origin: [float(20)?, float(24)?],
            offsets,
            data,
        })
    }

    fn layer(&self, y: f32) -> usize {
        if self.layers == 1 {
            return 0;
        }
        ((-y.min(0.0) / self.layer_height) as usize).min(self.layers - 1)
    }

    /// Enumerate the rectangular runs of selected rooms across the floors.
    /// The first and last layers also cover heights outside the grid.
    pub fn regions(&self, select: impl Fn(i8) -> bool) -> Vec<darkness::events::Bounds> {
        (0..self.layers)
            .flat_map(|layer| self.layer_regions(layer, &select))
            .collect()
    }

    fn layer_regions(
        &self,
        layer: usize,
        select: &impl Fn(i8) -> bool,
    ) -> Vec<darkness::events::Bounds> {
        use darkness::events::Bounds;
        let top = if layer == 0 {
            f32::INFINITY
        } else {
            -(layer as f32) * self.layer_height
        };
        let bottom = if layer + 1 == self.layers {
            f32::NEG_INFINITY
        } else {
            -((layer + 1) as f32) * self.layer_height
        };
        let offset = self.offsets[layer];
        let columns = (self.width / self.size) as usize;
        let rows = (-self.min_z / self.size) as usize;
        let mut result: Vec<Bounds> = Vec::new();
        let mut previous = Vec::<(usize, usize, usize)>::new();
        let mut current = Vec::new();
        for (z, row) in self.data[offset..offset + columns * rows]
            .chunks_exact(columns)
            .enumerate()
        {
            let near = -self.origin[1] - z as f32 * self.size;
            let far = near - self.size;
            let mut x = 0;
            let mut prior = previous.iter().peekable();
            while x < columns {
                let first = x;
                if !select(row[x] as i8) {
                    x += 1;
                    continue;
                }
                x += 1;
                while x < columns && select(row[x] as i8) {
                    x += 1;
                }
                while prior.peek().is_some_and(|p| p.0 < first) {
                    prior.next();
                }
                let index = if let Some(&&(_, _, index)) =
                    prior.peek().filter(|p| p.0 == first && p.1 == x)
                {
                    result[index].low[2] = far;
                    index
                } else {
                    result.push(Bounds {
                        low: [self.origin[0] + first as f32 * self.size, bottom, far],
                        high: [self.origin[0] + x as f32 * self.size, top, near],
                    });
                    result.len() - 1
                };
                current.push((first, x, index));
            }
            std::mem::swap(&mut previous, &mut current);
            current.clear();
        }
        result
    }

    /// The raw area query uses -1 for a missing cell. Gameplay also
    /// has a second query which maps this sentinel to area zero.
    pub fn raw(&self, [x, y, z]: [f32; 3]) -> i8 {
        let layer = self.layer(y);
        let x = x - self.origin[0];
        let z = z + self.origin[1];
        if x < 0.0 || x > self.width || z > 0.0 || z < self.min_z {
            return -1;
        }
        let index = (x / self.size) as usize
            + (-z / self.size) as usize * (self.width / self.size) as usize;
        self.data
            .get(self.offsets[layer] + index)
            .copied()
            .unwrap_or(255) as i8
    }

    pub fn lookup(&self, point: [f32; 3]) -> u8 {
        match self.raw(point) {
            -1 => 0,
            area => area as u8,
        }
    }
}

impl Selector {
    pub fn index(&self, point: [f32; 3]) -> usize {
        map_index(self.stage, self.area.as_ref(), point)
    }
}

pub fn map_index(stage: u8, area: Option<&Area>, point: [f32; 3]) -> usize {
    let [x, _, z] = point;
    match stage {
        0 => match area.map_or(0, |a| a.lookup(point)) {
            2 | 5 => 1,
            3 | 4 => 2,
            _ => 0,
        },
        1 if x >= 20000.0 => 3,
        1 => match area.map_or(0, |a| a.lookup(point)) {
            2 if z >= -16100.0 => 1,
            3 => 1,
            4 => 2,
            _ => 0,
        },
        3 if x >= 10500.0 => 2,
        3 if z <= -7000.0 => 1,
        9 if x <= 4500.0 && z >= -6800.0 => 1,
        17 if x >= 10000.0 => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_layers_origin_and_missing_cells() {
        let mut data = vec![0; 60];
        for (i, value) in [300.0_f32, 100.0, -200.0, 100.0, 2.0, 10.0, 20.0, -1.0]
            .into_iter()
            .enumerate()
        {
            data[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        data[32..36].copy_from_slice(&48_u32.to_le_bytes());
        data[36..40].copy_from_slice(&54_u32.to_le_bytes());
        data[48..].copy_from_slice(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 255, 11]);
        let area = Area::parse(data.clone()).unwrap();
        assert_eq!(area.lookup([110.0, 25.0, -120.0]), 4);
        assert_eq!(area.lookup([110.0, -99.0, -120.0]), 4);
        assert_eq!(area.lookup([110.0, -100.0, -120.0]), 0);
        assert_eq!(area.lookup([210.0, -1000.0, -120.0]), 11);
        assert_eq!(area.lookup([9.0, 0.0, -120.0]), 0);
        // Source bounds are inclusive: the last column advances to the next row.
        assert_eq!(area.lookup([310.0, 0.0, -20.0]), 3);
        let runs = area.regions(|v| matches!(v, 6 | 9));
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].low, [10., f32::NEG_INFINITY, -220.]);
        assert_eq!(runs[0].high, [110., -100., -20.]);
        data[36..40].copy_from_slice(&55_u32.to_le_bytes());
        assert!(Area::parse(data).is_err());
    }
}
