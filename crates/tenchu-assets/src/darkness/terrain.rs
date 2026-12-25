use super::collision::{Collision, Triangle};
use crate::{
    Result,
    terrain::{AreaMap, Grid, Node},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Terrain {
    pub source: std::sync::Arc<Collision>,
    pub bounds: [f32; 4],
    pub surfaces: BTreeMap<usize, Surface>,
    pub walls: Vec<Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surface {
    Ground,
    Plane(usize),
}

fn bounds(points: &[[f32; 3]]) -> [f32; 4] {
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for p in points {
        for (axis, coord) in [p[0], p[2]].into_iter().enumerate() {
            bounds[axis] = bounds[axis].min(coord);
            bounds[axis + 2] = bounds[axis + 2].max(coord);
        }
    }
    bounds
}

pub fn build(source: Collision, bounds: [f32; 4]) -> Result<AreaMap> {
    indexed(source, bounds, false)
}

/// Studio supplies triangles in centimetres with Gaisen attributes in
/// the low word. There is no height field underneath holes in the OBJ.
pub fn studio(triangles: Vec<Triangle>) -> Result<AreaMap> {
    let mut rect = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for t in &triangles {
        let part = bounds(&t.points);
        for i in 0..2 {
            rect[i] = rect[i].min(part[i]);
            rect[i + 2] = rect[i + 2].max(part[i + 2]);
        }
    }
    if !triangles
        .iter()
        .any(|t| t.attributes & 0x20000 != 0 && t.attributes & 2 == 0)
    {
        return Err("Collision OBJ needs a walkable floor".into());
    }
    indexed(
        Collision {
            triangles,
            grounds: Vec::new(),
            selector: Default::default(),
        },
        rect,
        true,
    )
}

fn indexed(source: Collision, bounds: [f32; 4], studio: bool) -> Result<AreaMap> {
    let bounds = bounds.map(|v| v.clamp(f32::from(i16::MIN), f32::from(i16::MAX - 1)));
    let mut origin = [bounds[0].floor() as i32, bounds[1].floor() as i32];
    let end = [bounds[2].ceil() as i32, bounds[3].ceil() as i32];
    let size = (0..2)
        .map(|axis| (end[axis] - origin[axis] + 1 + 63) / 64)
        .max()
        .unwrap()
        .max(512);
    let dimensions =
        std::array::from_fn(|i| ((end[i] - origin[i] + 1).max(1) as usize).div_ceil(size as usize));
    if dimensions.iter().any(|&n| n > 64) {
        return Err("Stage region exceeds the collision grid".into());
    }
    if studio {
        // Keep the final, padded grid cell inside the signed coordinate range.
        for i in 0..2 {
            origin[i] = origin[i].min(i32::from(i16::MAX) + 1 - dimensions[i] as i32 * size);
        }
    }
    let grid = Grid {
        origin: [
            i16::try_from(origin[0]).map_err(|_| "Stage region coordinate out of range")?,
            i16::try_from(origin[1]).map_err(|_| "Stage region coordinate out of range")?,
        ],
        dimensions,
        cell_size: size as i16,
    };
    let mut cells = vec![Vec::new(); dimensions[0] * dimensions[1]];
    let mut surfaces = vec![Vec::new(); cells.len()];
    let mut walls = vec![Vec::new(); cells.len()];
    let mut references = 0;
    for (index, triangle) in source.triangles.iter().enumerate() {
        let rect = self::bounds(&triangle.points);
        if rect[0] > bounds[2] || rect[2] < bounds[0] || rect[1] > bounds[3] || rect[3] < bounds[1]
        {
            continue;
        }
        let rect = [
            rect[0].max(bounds[0]).floor(),
            rect[1].max(bounds[1]).floor(),
            rect[2].min(bounds[2]).ceil(),
            rect[3].min(bounds[3]).ceil(),
        ];
        if rect
            .iter()
            .any(|v| *v < f32::from(i16::MIN) || *v >= f32::from(i16::MAX))
        {
            return Err("RFD collision exceeds native coordinate range".into());
        }
        let node = Node {
            y: triangle
                .points
                .iter()
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min)
                .floor() as i16,
            dy: (triangle
                .points
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
                - triangle
                    .points
                    .iter()
                    .map(|p| p[1])
                    .fold(f32::INFINITY, f32::min))
            .ceil() as i16,
            bounds: rect.map(|v| v as i16),
            attributes: if studio {
                triangle.attributes as u16
            } else if triangle.normal[1] < 0.0 {
                2
            } else if triangle.normal[1] < 0.999 {
                0x4081
            } else {
                0x81
            },
            division: u16::MAX,
        };
        let range = |axis: usize, edge: usize| {
            ((rect[axis + edge] as i32 - origin[axis]) / size).clamp(0, dimensions[axis] as i32 - 1)
                as usize
        };
        for z in range(1, 0)..=range(1, 2) {
            for x in range(0, 0)..=range(0, 2) {
                references += 1;
                if studio && references > 1_000_000 {
                    return Err(
                        "Collision OBJ spans too many cells. Simplify overlapping surfaces".into(),
                    );
                }
                let cell = z * dimensions[0] + x;
                if triangle.attributes & 0x840000 != 0 {
                    walls[cell].push(index);
                }
                if triangle.attributes & 0x20000 != 0 && triangle.normal[1] > 0.0001 {
                    cells[cell].push(node);
                    surfaces[cell].push(Surface::Plane(index));
                }
            }
        }
    }
    if !studio {
        for (i, nodes) in cells.iter_mut().enumerate() {
            let x = origin[0] + (i % dimensions[0]) as i32 * size;
            let z = origin[1] + (i / dimensions[0]) as i32 * size;
            let rect = [
                x,
                z,
                (x + size - 1).min(i32::from(i16::MAX - 1)),
                (z + size - 1).min(i32::from(i16::MAX - 1)),
            ];
            if rect
                .iter()
                .any(|&n| n < i32::from(i16::MIN) || n >= i32::from(i16::MAX))
            {
                return Err("Stage ground exceeds native coordinate range".into());
            }
            nodes.push(Node {
                y: 0,
                dy: 0,
                bounds: rect.map(|n| n as i16),
                attributes: 0x4081,
                division: u16::MAX,
            });
            surfaces[i].push(Surface::Ground);
        }
    }
    let mut map = AreaMap::from_grid(grid, cells)?;
    let mut lookup = BTreeMap::new();
    for (row, refs) in map.rows.iter().zip(surfaces) {
        for (i, surface) in refs.into_iter().enumerate() {
            lookup.insert(row.list + i * 16, surface);
        }
    }
    map.darkness = Some(Terrain {
        bounds,
        source: std::sync::Arc::new(source),
        surfaces: lookup,
        walls,
    });
    Ok(map)
}

impl Terrain {
    pub fn height(&self, offset: usize, x: i32, y: i32, z: i32) -> Option<f32> {
        if (x as f32) < self.bounds[0]
            || (x as f32) > self.bounds[2]
            || (z as f32) < self.bounds[1]
            || (z as f32) > self.bounds[3]
        {
            return None;
        }
        match *self.surfaces.get(&offset)? {
            Surface::Ground => {
                let index = self.source.selector.index([x as f32, y as f32, z as f32]);
                if let Some(ground) = self.source.grounds.get(index) {
                    let gx = (x as f32 - ground.origin[0]) / ground.cell_size;
                    let gz = -(z as f32 - ground.origin[1]) / ground.cell_size;
                    if gx < 0.0
                        || gz < 0.0
                        || gx >= ground.dimensions[0] as f32
                        || gz >= ground.dimensions[1] as f32
                    {
                        return None;
                    }
                    let (points, _) = ground.cell(gx as usize, gz as usize)?;
                    let a = points[0];
                    return Some(
                        a[1] + (points[1][1] - a[1]) * (x as f32 - a[0]) / ground.cell_size
                            - (points[2][1] - a[1]) * (z as f32 - a[2]) / ground.cell_size,
                    );
                }
                None
            }
            Surface::Plane(index) => self.source.triangles[index].height(x as f32, z as f32),
        }
    }

    pub fn blocked(&self, map: &AreaMap, from: [i32; 3], to: [i32; 3]) -> bool {
        let Some(grid) = &map.grid else {
            return false;
        };
        let a = from.map(|v| v as f32 / 10.0);
        let b = to.map(|v| v as f32 / 10.0);
        let range = |axis: usize, coordinate: usize| {
            let cell = |value: f32| {
                ((value.floor() as i32 - i32::from(grid.origin[axis]))
                    .div_euclid(i32::from(grid.cell_size)))
                .clamp(0, grid.dimensions[axis] as i32 - 1) as usize
            };
            cell(a[coordinate].min(b[coordinate]))..=cell(a[coordinate].max(b[coordinate]))
        };
        range(1, 2).any(|z| {
            range(0, 0).any(|x| {
                self.walls[z * grid.dimensions[0] + x]
                    .iter()
                    .any(|&i| self.source.triangles[i].intersects(a, b))
            })
        })
    }
}

impl Triangle {
    pub fn height(&self, x: f32, z: f32) -> Option<f32> {
        let [a, b, c] = self.points;
        let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        if area.abs() < 0.00001 {
            return None;
        }
        let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area;
        let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area;
        if u < -0.00001 || v < -0.00001 || u + v > 1.00001 {
            return None;
        }
        Some(a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]))
    }

    fn intersects(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let sub = |a: [f32; 3], b: [f32; 3]| std::array::from_fn::<_, 3, _>(|i| a[i] - b[i]);
        let cross = |a: [f32; 3], b: [f32; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let edge = sub(self.points[1], self.points[0]);
        let edge2 = sub(self.points[2], self.points[0]);
        let direction = sub(b, a);
        let p = cross(direction, edge2);
        let det = dot(edge, p);
        if det.abs() < 0.00001 {
            return false;
        }
        let offset = sub(a, self.points[0]);
        let u = dot(offset, p) / det;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let q = cross(offset, edge);
        let v = dot(direction, q) / det;
        let t = dot(edge2, q) / det;
        v >= 0.0 && u + v <= 1.0 && t > 0.0001 && t <= 1.0
    }
}
