//! Optional substitutions indexed by position in the submitted frame.
//! Geometry stays in the original pass and uses its depth, fog and blending.
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub bgra: [u8; 4],
    pub uv: [f32; 2],
}

pub enum Surface {
    Flat,
    Fall {
        /// Empty keeps the original triangle strip.
        triangles: Vec<Vertex>,
        spray: Vec<Vertex>,
    },
}

#[derive(Default)]
pub struct Water {
    pub parameters: [f32; 4],
    pub time: f32,
    pub reflective: bool,
    pub surfaces: HashMap<usize, Surface>,
}
