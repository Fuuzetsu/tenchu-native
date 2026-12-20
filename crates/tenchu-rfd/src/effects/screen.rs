//! Screen coordinates are in the original 640 by 480 viewport.
use super::{View, tag};
use crate::math::{IDENTITY, transform};
use bytemuck::{Pod, Zeroable, cast_slice};
use glam::Vec3;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Tile {
    pub position: [f32; 4],
    pub color: u32,
    pub uv: [f32; 2],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct ColorVertex {
    pub position: [f32; 4],
    pub color: u32,
}

impl View {
    pub fn up(&self) -> f32 {
        self.world[2][1]
    }

    pub fn project(&self, p: Vec3) -> Vec3 {
        let camera = transform(&self.camera, p.extend(1.).to_array());
        let [mut x, mut y, z, w] = transform(&self.projection, camera);
        if w != 0. {
            x /= w;
            y /= w;
        }
        Vec3::new(x * 320. + 320., y * -240. + 240., z)
    }

    pub(super) fn screen_header(
        &mut self,
        callback: u32,
        depth: f32,
        texture: Option<u32>,
    ) -> usize {
        let start = self.begin(callback, depth);
        if let Some(texture) = texture {
            self.words.extend([texture, 0x144, 28]);
        } else {
            self.words.extend([0x44, 20]);
        }
        self.words
            .extend(IDENTITY.into_iter().flatten().map(f32::to_bits));
        start
    }

    pub(crate) fn water_fan(&mut self, vertices: &[Tile; 10]) {
        let start = self.screen_header(tag::FAN, 0., Some(47));
        self.words.extend_from_slice(cast_slice(vertices));
        self.words.push(10);
        self.words[start] = (self.words.len() - start) as u32;
    }

    pub fn screen_quad(&mut self, depth: i32, color: u32, additive: bool) {
        let z = 1. - depth as f32 / 16777215.;
        let start = self.screen_header(
            if additive {
                tag::ORTHO_COLOR_ADD
            } else {
                tag::ORTHO_COLOR
            },
            10000000.,
            None,
        );
        let quad = [[0., 0.], [640., 0.], [0., 480.], [640., 480.]].map(|[x, y]| ColorVertex {
            position: [x, y, z, 1.],
            color,
        });
        self.words.extend_from_slice(cast_slice(&quad));
        self.words[start] = (self.words.len() - start) as u32;
    }

    pub fn lines(&mut self, lines: &[[ColorVertex; 2]]) {
        let start = self.screen_header(tag::LINES_ADD, 0., None);
        self.words.extend_from_slice(cast_slice(lines));
        self.words.push(lines.len() as u32);
        self.words[start] = (self.words.len() - start) as u32;
    }

    pub(crate) fn ortho_texture(&mut self, tag: u32, texture: u32, tiles: [Tile; 4]) {
        let first = self.screen_header(tag, 0., Some(texture));
        self.words.extend_from_slice(cast_slice(&tiles));
        self.words[first] = (self.words.len() - first) as u32;
    }

    pub fn screen_texture(&mut self, depth: f32, texture: u32, quad: [Tile; 4]) {
        let start = self.screen_header(tag::QUAD_ADD, depth, Some(texture));
        self.words.extend_from_slice(cast_slice(&quad));
        self.words[start] = (self.words.len() - start) as u32;
    }
}
