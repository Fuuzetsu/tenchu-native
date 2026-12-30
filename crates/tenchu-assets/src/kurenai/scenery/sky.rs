//! The Japanese release uses two dome generators. Positions include the
//! fixed rotation and height, but remain relative to the current eye.
use super::{Assets, Batch, Vertex, difference};
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};
use std::ops::Range;

mod canopy;
mod rings;

type Color = [i32; 4];
type Point = [f32; 3];

pub struct Sky {
    /// Texture index is the GTEX slot used to build the cloud layer.
    pub mesh: Batch,
    pub alpha: u8,
    pub speed: [f32; 2],
    sin_cos: [f32; 2],
    height: f32,
    ranges: Option<[[f32; 3]; 2]>,
    faces: Vec<Face>,
}

struct Face {
    indices: Range<usize>,
    normal: Point,
    window: Option<[f32; 4]>,
}

struct Settings {
    repeat: [i32; 2],
    center: Color,
    edge: Color,
}

fn unit([x, y, z]: Point) -> Point {
    let length = (x * x + y * y + z * z).sqrt();
    let inverse = if length == 0. { 0. } else { 1. / length };
    [x * inverse, y * inverse, z * inverse]
}

fn normal(a: Point, b: Point, c: Point) -> Point {
    let [ax, ay, az] = difference(a, b);
    let [bx, by, bz] = difference(c, b);
    unit([ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx])
}

fn vertex(position: Point, u: i32, v: i32, color: Color) -> Vertex {
    Vertex {
        position,
        uv: [u as f32 / 256., v as f32 / 256.],
        color: color.map(|value| value as f32 / 128.),
    }
}

pub(super) fn blend(flags: u8) -> u8 {
    match flags & 0x30 {
        0x10 => 0x48,
        0x20 => 0x42,
        _ => 0x44,
    }
}

impl Sky {
    fn add(&mut self, points: &[Vertex], normal: Point, window: Option<[f32; 4]>) {
        let first = self.mesh.indices.len();
        let base = self.mesh.vertices.len() as u32;
        let [s, c] = self.sin_cos;
        for &point in points {
            let [x, y, z] = point.position;
            self.mesh.vertices.push(Vertex {
                position: [c * x + s * z, y + self.height, c * z - s * x],
                ..point
            });
        }
        self.mesh.indices.extend([base, base + 1, base + 2]);
        if points.len() == 4 {
            self.mesh.indices.extend([base + 2, base + 1, base + 3]);
        }
        self.faces.push(Face {
            indices: first..self.mesh.indices.len(),
            normal,
            window,
        });
    }

    /// The cave area test only applies to the two story visits.
    pub fn visible(&self, eye: [f32; 3]) -> bool {
        self.ranges.is_none_or(|ranges| {
            ranges.into_iter().any(|[x, radius, z]| {
                let dx = eye[0] - x;
                let dz = eye[2] - z;
                dx * dx + dz * dz < radius
            })
        })
    }

    /// Each strip has a single ClipAll decision after this facing test.
    pub fn faces(&self, direction: [f32; 3]) -> impl Iterator<Item = &[u32]> {
        let [s, c] = self.sin_cos;
        let [x, y, z] = direction;
        let [dx, dy, dz] = unit([c * x - s * z, y, s * x + c * z]);
        let (x, z) = (300. * dx, 300. * dz);
        self.faces.iter().filter_map(move |face| {
            let [nx, ny, nz] = face.normal;
            let facing = dx * nx + dy * ny + dz * nz;
            let visible = match face.window {
                Some([left, top, right, bottom]) => {
                    x + 300. >= left
                        && x - 300. <= right
                        && z + 300. >= top
                        && z - 300. <= bottom
                        && facing <= 0.24
                }
                None => facing >= 0.,
            };
            visible.then(|| &self.mesh.indices[face.indices.clone()])
        })
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn change_sky(
        &self,
        scene: &mut super::Environment,
        episode: u8,
        pattern: usize,
    ) -> Result<()> {
        scene.sky = self.sky(episode, pattern)?;
        scene.landscape = self.landscape(episode, pattern)?;
        Ok(())
    }

    pub(super) fn sky_pattern(
        &self,
        episode: u8,
        bases: [usize; 3],
        pattern: usize,
    ) -> Result<Option<usize>> {
        let (base, index) = match episode {
            0..=20 => (bases[0], episode),
            21..=31 => (bases[1], episode - 21),
            _ => (bases[2], episode - 32),
        };
        let &pattern = self
            .table(base + usize::from(index) * 4, 4)?
            .get(pattern)
            .ok_or("Invalid Kurenai sky pattern")?;
        Ok((pattern != u8::MAX).then_some(usize::from(pattern)))
    }

    pub(super) fn sky(&self, episode: u8, pattern: usize) -> Result<Option<Sky>> {
        let Some(index) = self.sky_pattern(episode, [0x352e00, 0x352e60, 0x352e90], pattern)?
        else {
            return Ok(None);
        };
        let row = self
            .object(0x352eb0, 40)?
            .nth(index)
            .ok_or("Invalid Kurenai sky index")?;
        let settings = Settings {
            repeat: [i32::from(u16_le(row, 0)?), i32::from(u16_le(row, 2)?)],
            center: u32_le(row, 12)?.to_le_bytes().map(i32::from),
            edge: u32_le(row, 16)?.to_le_bytes().map(i32::from),
        };
        let ranges = if matches!(episode, 5 | 6) {
            let data = self.table(0x353220, 32)?;
            Some([super::vector(data, 0)?, super::vector(data, 16)?])
        } else {
            None
        };
        let mut sky = Sky {
            mesh: Batch {
                texture: Some(0),
                test: super::AlphaTest::Greater(0),
                translucent: row[36] & 0x30 != 0,
                vertices: Vec::new(),
                indices: Vec::new(),
            },
            alpha: blend(row[36]),
            speed: [float(row, 20)?, float(row, 24)?],
            sin_cos: float(row, 4)?.sin_cos().into(),
            height: float(row, 8)?,
            ranges,
            faces: Vec::new(),
        };
        match row[36] & 0xc0 {
            0 => sky.canopy(&settings),
            0x40 => sky.rings(&settings),
            _ => return Err("Unsupported Kurenai dome shape".into()),
        }
        Ok(Some(sky))
    }
}
