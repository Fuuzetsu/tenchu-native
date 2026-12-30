//! The SSP has distinct shade grids for character lighting and triangle
//! lists for camera color. The latter always use the height test.
use crate::{Result, darkness::float, slice, u32_le};

#[derive(Clone)]
struct Region {
    flags: u32,
    index: usize,
    min: f32,
    max: f32,
    points: [[f32; 3]; 4],
}

impl Region {
    fn parse(row: &[u8]) -> Result<Self> {
        let mut points = [[0.; 3]; 4];
        for (point, data) in points.iter_mut().zip(row[16..].chunks_exact(16)) {
            for (i, v) in point.iter_mut().enumerate() {
                // The overlapping shade reads include -1 directory sentinels.
                *v = f32::from_bits(u32_le(data, i * 4)?);
            }
        }
        Ok(Self {
            flags: u32_le(row, 0)?,
            index: u32_le(row, 4)? as usize,
            min: float(row, 8)?,
            max: float(row, 12)?,
            points,
        })
    }

    fn contains(&self, [x, y, z]: [f32; 3], color: bool) -> bool {
        if self.min > y || y > self.max {
            return false;
        }
        let [a, b, c, d] = self.points;
        if !color && self.flags & 4 != 0 {
            return a[0] <= x && x <= b[0] && a[2] >= z && z >= d[2];
        }
        // _ShadeGet normalizes an XZ cross product and keeps its Y sign.
        let side = |p: [f32; 3], q: [f32; 3]| {
            let cross = (z - p[2]) * (x - q[0]) - (x - p[0]) * (z - q[2]);
            if cross < 0. {
                -1
            } else if cross > 0. {
                1
            } else {
                0
            }
        };
        let middle = side(b, c);
        let [a, b, c] = if side(a, b) == middle && side(c, a) == middle {
            [a, b, c]
        } else if side(c, d) == middle && side(d, b) == middle {
            [b, c, d]
        } else {
            return false;
        };
        if !color && self.flags & 2 != 0 {
            return true;
        }
        let [ax, ay, az] = super::difference(a, c);
        let [bx, by, bz] = super::difference(b, c);
        let determinant = az * bx - ax * bz;
        if determinant == 0. {
            return false;
        }
        let surface = -(((x - c[0]) * (ay * bz - az * by) + (z - c[2]) * (ax * by - ay * bx))
            / determinant
            - c[1]);
        !(self.max < y || y < surface)
    }
}

#[derive(Default)]
pub(super) struct Shades {
    width: f32,
    depth: f32,
    spacing: f32,
    cells: Vec<u8>,
    groups: Vec<Vec<Region>>,
}

impl Shades {
    pub(super) fn read(data: &[u8]) -> Result<Self> {
        let count = u32_le(data, 4)? as usize;
        if count > 256 {
            return Err("Invalid Kurenai shade directory".into());
        }
        let grid = data
            .get(u32_le(data, 12)? as usize..)
            .ok_or("Invalid Kurenai shade grid")?;
        let width = float(grid, 0)?;
        let depth = float(grid, 8)?;
        let spacing = float(grid, 12)?;
        if spacing < 1.
            || !(1.0..=4096.0).contains(&(width / spacing))
            || !(1.0..=4096.0).contains(&(-depth / spacing))
        {
            return Err("Invalid Kurenai shade grid dimensions".into());
        }
        let cells = grid
            .get(32..)
            .ok_or("Missing Kurenai shade cells")?
            .to_vec();
        let mut groups = Vec::with_capacity(count);
        for i in 0..count {
            let offset = u32_le(data, 16 + i * 4)?;
            if offset == u32::MAX {
                groups.push(Vec::new());
                continue;
            }
            let group = data
                .get(offset as usize..)
                .ok_or("Invalid Kurenai shade group")?;
            // GetStgShadeMode reads the first region's flags as the count.
            // This can include the next group's header or the grid itself.
            let n = u32_le(group, 16)? as usize;
            if n > 64 {
                return Err("Invalid Kurenai shade count".into());
            }
            groups.push(
                slice(group, 16, n * 80)?
                    .chunks_exact(80)
                    .map(Region::parse)
                    .collect::<Result<_>>()?,
            );
        }
        Ok(Self {
            width,
            depth,
            spacing,
            cells,
            groups,
        })
    }

    pub(super) fn shaded(&self, point: [f32; 3]) -> bool {
        let [x, _, z] = point;
        if self.cells.is_empty() || !(0. <= x && x <= self.width && z <= 0. && self.depth <= z) {
            return false;
        }
        let row = (-z / self.spacing) as usize * (self.width / self.spacing) as usize;
        let Some(&block) = self.cells.get(row + (x / self.spacing) as usize) else {
            return false;
        };
        (block as i8) > 0
            && self
                .groups
                .get(usize::from(block))
                .is_some_and(|regions| regions.iter().any(|region| region.contains(point, false)))
    }
}

#[derive(Default)]
pub(super) struct Background {
    regions: Vec<Region>,
    palette: Vec<u8>,
}

impl Background {
    pub(super) fn read(data: &[u8], episode: usize) -> Result<Self> {
        let count = u32_le(data, 4)? as usize;
        if count > 1024 {
            return Err("Invalid Kurenai background color count".into());
        }
        let offsets = data
            .get(u32_le(data, 8)? as usize..)
            .ok_or("Missing Kurenai color table")?;
        let at = u32_le(offsets, episode * 4)?;
        let palette = if at == u32::MAX {
            Vec::new()
        } else {
            slice(data, at as usize, 32)?.to_vec()
        };
        let regions = slice(data, 16, count * 80)?
            .chunks_exact(80)
            .map(Region::parse)
            .collect::<Result<_>>()?;
        Ok(Self { regions, palette })
    }

    pub(super) fn color(&self, eye: [f32; 3]) -> u8 {
        self.regions
            .iter()
            .find(|region| region.contains(eye, true))
            .and_then(|region| self.palette.get(region.index))
            .copied()
            .unwrap_or_default()
    }
}
