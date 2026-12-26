//! The prologue's animated water. Positions accumulate a rounded step in
//! each row. The ripple, edge and lip meshes have different stagger rules.
mod bridge;
pub(crate) enum Layer {
    Fall,
    Channel,
    Flash,
}
mod particles;
use particles::{Smoke, Splash};

use crate::effects::{Point, View, flare::Flash, tag};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
enum Kind {
    Fall,
    River,
    Edge,
    Lip,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Rivers {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, Effect>,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Mesh(River),
    Smoke(Box<Smoke>),
    Splash(Box<Splash>),
    Sun,
    Flash(Flash),
}

#[derive(serde::Serialize, serde::Deserialize)]
struct River {
    kind: Kind,
    cut: i16,
    cells: Vec<[Point; 4]>,
    scroll: f32,
    fast: f32,
    intensity: u8,
    descending: bool,
    delay: u8,
}

impl Kind {
    fn dimensions(self) -> [usize; 2] {
        match self {
            Self::Fall => [18, 18],
            Self::River => [8, 22],
            Self::Edge => [8, 4],
            Self::Lip => [6, 1],
        }
    }

    fn mesh(self) -> Vec<[Point; 4]> {
        let [columns, rows] = self.dimensions();
        let (origin, y, mut z, dx, dz, stagger, width, height) = match self {
            Self::Fall => (5900., 14080., -6550., 3000. / 18., 3000. / 18., 30., 28, 28),
            Self::River => (8300., -70., -10830., 142.5, 2900. / 22., 15., 256, 162),
            Self::Edge => (8300., -65., -8030., 142.5, 150., 15., 256, 256),
            Self::Lip => (8300., -75., -7630., 116.666664, 200., 0., 85, 170),
        };
        let stride = columns + 1;
        let mut points = Vec::with_capacity(stride * (rows + 1));
        for row in 0..=rows {
            let mut x = origin;
            if row % 2 != 0 {
                x -= stagger;
            }
            for column in 0..=columns {
                let mut depth = z;
                if matches!(self, Self::Edge | Self::Lip) && column % 2 != 0 {
                    depth += 50.;
                }
                points.push([x, -y, depth]);
                x += dx;
            }
            z += dz;
        }
        let mut cells = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            let v = row * height % 256;
            let [top, bottom] = self.colors(row);
            for column in 0..columns {
                let i = row * stride + column;
                let u = column * width % 256;
                let vertex = |index, color, u: usize, v: usize| Point {
                    position: points[index],
                    color,
                    uv: [u as f32 / 256., v as f32 / 256.],
                };
                cells.push([
                    vertex(i, top, u, v),
                    vertex(i + 1, top, u + width, v),
                    vertex(i + stride + 1, bottom, u + width, v + height),
                    vertex(i + stride, bottom, u, v + height),
                ]);
            }
        }
        cells
    }

    fn colors(self, row: usize) -> [u32; 2] {
        let pair = match self {
            Self::Fall => [0x879bb9b9; 2],
            Self::River => [0x40808080, if row == 21 { 0x00808080 } else { 0x40808080 }],
            Self::Edge => {
                [row.saturating_sub(1), row].map(|value| 0xa0ffff | ((value as u32 * 41) << 24))
            }
            Self::Lip => [0x00d2f5ff, 0xffd2f5ff],
        };
        pair.map(|rgba| (rgba & 0xff00ff00) | ((rgba & 255) << 16) | ((rgba >> 16) & 255))
    }
}

impl River {
    fn new(kind: Kind, cut: i16) -> Self {
        Self {
            kind,
            cut,
            cells: kind.mesh(),
            scroll: 0.,
            fast: 0.,
            intensity: if kind == Kind::Fall { 128 } else { 89 },
            descending: false,
            delay: 0,
        }
    }

    fn tick(&mut self) {
        let (speed, high, low) = if self.kind == Kind::Fall {
            (0.0012, 127, 81)
        } else {
            (0.0128, 89, 65)
        };
        self.scroll += speed;
        if self.scroll > 1. {
            self.scroll -= 1.;
        }
        if self.kind == Kind::Lip {
            return;
        }
        self.fast += speed * 2.;
        if self.fast > 1. {
            self.fast -= 1.;
        }
        self.delay += 1;
        if self.delay > 2 {
            self.delay = 0;
            if self.descending {
                self.intensity -= 1;
                if self.intensity < low {
                    self.descending = false;
                }
            } else {
                self.intensity += 1;
                if self.intensity > high {
                    self.descending = true;
                }
            }
        }
    }

    fn draw(&self, view: &mut View) {
        let depth = view.river_layer(&self.cells, self.scroll, 0.);
        if self.kind != Kind::Lip {
            view.river_layer(&self.cells, self.fast, depth);
        }
    }
}

impl View {
    fn river_layer(&mut self, cells: &[[Point; 4]], scroll: f32, depth: f32) -> f32 {
        let start = self.words.len();
        self.offsets.push(self.length + start as u32);
        self.words
            .extend([0, tag::TRANSFORMED_QUADS, depth.to_bits(), 236, 0x142, 24]);
        let identity = glam::Mat4::IDENTITY.to_cols_array_2d();
        let mut texture = identity;
        texture[2][1] = -scroll;
        for matrix in [identity, texture] {
            self.words
                .extend(matrix.into_iter().flatten().map(f32::to_bits));
        }

        let mut last = depth;
        let mut count = 0;
        for quad in cells {
            let mut clipped = true;
            for point in quad {
                let [x, y, z] = point.position;
                let (key, rejected) = self.test_point([x, y, z, 1.]);
                last = key;
                clipped &= rejected;
            }
            if !clipped {
                self.words.extend_from_slice(bytemuck::cast_slice(quad));
                count += 1;
            }
        }
        self.words.push(count);
        self.words[start] = (self.words.len() - start) as u32;
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_cells_still_supply_the_second_layer_depth() {
        let identity = glam::Mat4::IDENTITY.to_cols_array_2d();
        let mut view = View::new(identity, identity);
        let edge = River::new(Kind::Edge, 0);
        edge.draw(&mut view);
        let second = view.offsets[1] as usize;
        assert_eq!(view.words[second - 1], 0);
        assert_eq!(view.words[2], 0);
        // The last corner is the staggered column to the left of the edge.
        assert_eq!(f32::from_bits(view.words[second + 2]), -7380.);
    }

    #[test]
    fn first_reversal_overshoots_the_high_intensity() {
        let mut fall = River::new(Kind::Fall, 0);
        for _ in 0..3 {
            fall.tick();
        }
        assert_eq!(fall.intensity, 129);
        for _ in 0..147 {
            fall.tick();
        }
        assert_eq!(fall.intensity, 80);
        assert!(!fall.descending);
    }
}
