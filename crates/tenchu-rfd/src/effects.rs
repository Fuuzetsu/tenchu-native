//! World-space cards for the shared, depth-sorted effect queue.
mod arc;
pub(crate) mod arm;
pub(crate) mod arrow;
pub(crate) mod aura;
pub(crate) mod blade;
pub(crate) mod blast;
pub(crate) mod breath;
mod bridge;
pub(crate) mod burning;
pub(crate) mod character;
pub(crate) mod charge;
pub(crate) mod cocoon;
pub(crate) mod contact;
pub(crate) mod cord;
pub(crate) mod cut;
pub(crate) mod damage;
pub(crate) mod dust;
pub(crate) mod enchant;
pub(crate) mod explosion;
pub(crate) mod eyes;
pub(crate) mod fire;
pub(crate) mod fireworks;
pub(crate) mod flare;
pub(crate) mod frost;
pub(crate) mod fuse;
pub(crate) mod gatotu;
pub(crate) mod guard;
pub(crate) mod gun;
pub(crate) mod hadou;
pub(crate) mod heart;
pub(crate) mod impact;
pub(crate) mod joint;
pub(crate) mod kagura;
pub(crate) mod lava;
pub(crate) mod life;
pub(crate) mod lights;
pub(crate) mod motes;
pub(crate) mod night;
pub(crate) mod ofuda;
pub(crate) mod oni;
pub(crate) mod poem;
pub(crate) mod portraits;
pub(crate) mod puppet;
pub(crate) mod ribbon;
pub(crate) mod ripple;
pub(crate) mod rites;
pub(crate) mod screen;
pub(crate) mod seals;
pub(crate) mod skill;
pub(crate) mod smoke;
pub(crate) mod sphere;
pub(crate) mod spirit;
pub(crate) mod splash;
pub(crate) mod spray;
pub(crate) mod storm;
pub(crate) mod story;
pub(crate) mod strike;
pub(crate) mod sword;
pub(crate) mod trail;
pub(crate) mod transitions;
pub(crate) mod vanish;
pub(crate) mod windows;
pub(crate) mod wrath;
pub(crate) mod xray;
pub(crate) mod tag {
    include!(concat!(env!("OUT_DIR"), "/effects.rs"));
}
pub(crate) use bridge::Frame;

use crate::{
    math::{Matrix, inverse, rotation_x, rotation_z, transform},
    random::Random,
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

fn directed(v: [f32; 4], speed: f32) -> [f32; 4] {
    (crate::terrain::normalize(Vec3::from_slice(&v)) * speed)
        .extend(v[3])
        .to_array()
}

fn scatter(rng: &mut Random, width: f32) -> [f32; 4] {
    [
        (rng.unit() - 0.5) * width,
        (rng.unit() - 0.5) * width,
        (rng.unit() - 0.5) * width,
        0.,
    ]
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Point {
    pub position: [f32; 3],
    pub color: u32,
    pub uv: [f32; 2],
}

#[derive(Clone, Copy)]
pub(crate) enum Material {
    Add(u32),
    Alpha(u32),
    Subtract(u32),
    Overlay(bool),
    Capture,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Vertex {
    pub x: f32,
    pub y: f32,
    pub u: f32,
    pub v: f32,
}

impl Vertex {
    fn spinning(angle: f32, size: f32, tile: u8, top: f32, flip: bool) -> [Self; 4] {
        let rx = angle.cos() * size;
        let ry = angle.sin() * size;
        let left = f32::from(tile) * 32. + 0.5;
        std::array::from_fn(|i| {
            let (x, y) = [(-rx, ry), (ry, rx), (-ry, -rx), (rx, -ry)][i];
            Vertex {
                x,
                y: if flip { -y } else { y },
                u: (left + [0., 31.][i % 2]) / 256.,
                v: (top + [0., 31.][i / 2]) / 256.,
            }
        })
    }

    pub(crate) fn diamond(r: f32, [u, v, right, bottom]: [f32; 4]) -> [Self; 4] {
        let vertices = [(-r, 0.), (0., -r), (0., r), (r, 0.)];
        std::array::from_fn(|i| Self {
            x: vertices[i].0,
            y: vertices[i].1,
            u: [u, right][i / 2],
            v: [v, bottom][i % 2],
        })
    }

    pub(crate) fn square(size: f32, [u, v, right, bottom]: [f32; 4]) -> [Self; 4] {
        std::array::from_fn(|i| Self {
            x: [-size, size][i % 2],
            y: [-size, size][i / 2],
            u: [u, right][i % 2],
            v: [v, bottom][i / 2],
        })
    }
}

pub(crate) fn rotate(p: Vec3, m: Matrix) -> Vec3 {
    Vec3::from_slice(&transform(&m, p.extend(1.).to_array()))
}

pub(crate) fn align(p: Vec3, center: Vec3, n: Vec3) -> Vec3 {
    let mut delta = p - center;
    let [x, y, z] = (n * 10000.).as_ivec3().to_array();
    if x == 0 || y != 0 || z != 0 {
        delta = rotate(delta, rotation_x(n.z.atan2(n.y)));
    }
    if z == 0 || x != 0 || y != 0 {
        delta = rotate(delta, rotation_z(-n.x.atan2(n.y)));
    }
    delta + center
}

pub(crate) struct View {
    camera: Matrix,
    projection: Matrix,
    world: Matrix,
    pub offsets: Vec<u32>,
    pub words: Vec<u32>,
    pub length: u32,
    pub count: u32,
    pub split: bool,
    pub half: usize,
    pub capture: [f32; 2],
    pub online: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Capture {
    Screen,
    Mirror,
    Shimmer,
}
impl View {
    pub fn new(camera: Matrix, projection: Matrix) -> Self {
        Self {
            camera,
            projection,
            world: inverse(&camera).unwrap_or_default(),
            offsets: Vec::new(),
            words: Vec::new(),
            length: 0,
            count: 0,
            split: false,
            half: 0,
            capture: [0.; 2],
            online: false,
        }
    }

    pub(crate) fn inverse_camera(&self) -> Matrix {
        self.world
    }

    pub(crate) fn test_point(&self, point: [f32; 4]) -> (f32, bool) {
        let position = transform(&self.camera, point);
        (position[2], self.reject(position))
    }

    fn reject(&self, center: [f32; 4]) -> bool {
        let [mut x, mut y, mut z, w] = transform(&self.projection, center);
        if w != 0. {
            let reciprocal = 1. / w;
            x *= reciprocal;
            y *= reciprocal;
            z *= reciprocal;
        }
        if x <= -1.1 || x >= 1.1 || y <= -1.1 || y >= 1.1 || z <= 0. || z >= 1. {
            return true;
        }
        let (max_count, max_length) = if self.split {
            (0x333, 0xcccc)
        } else {
            (0x733, 0x1cccc)
        };
        self.count + self.offsets.len() as u32 >= max_count
            || self.length + self.words.len() as u32 >= max_length
    }

    fn place(&mut self, p: Vec3) {
        self.world[3] = [p.x, -p.y, p.z, 1.];
    }

    pub fn diamond(&mut self, p: Vec3, size: f32, color: u32, rng: &mut Random) {
        let corners = [[-size, 0.], [0., -size], [0., size], [size, 0.]];
        self.capture_card(p, corners, color, rng, Capture::Screen);
    }

    fn capture_card(
        &mut self,
        p: Vec3,
        corners: [[f32; 2]; 4],
        color: u32,
        rng: &mut Random,
        capture: Capture,
    ) {
        let full = capture != Capture::Screen;
        self.place(p);
        let [width, height] = self.capture;
        let half = if self.online || full {
            0.
        } else {
            self.half as f32
        };
        let divisor = if self.split && !self.online && !full {
            2.
        } else {
            1.
        };
        // Each sample consumes two draws even when the centre will be rejected.
        let vertices = corners.map(|[x, y]| {
            let world = transform(&self.world, [x, y, 0., 1.]);
            let view = transform(&self.camera, world);
            let [mut u, mut v, _, w] = transform(&self.projection, view);
            if w != 0. {
                u /= w;
                v /= w;
            }
            u = width / 4. * u + width / 4. + half * (width / 2.);
            v = -(height / 2.) * v + height / 2.;
            u = ((rng.unit() - 0.5) * 10. + u) * 2. / divisor;
            let v = (rng.unit() - 0.5) * 10. + v;
            Vertex {
                x,
                y,
                u: if capture == Capture::Shimmer {
                    u
                } else {
                    u.clamp(0., width)
                },
                v: if capture == Capture::Shimmer {
                    v
                } else {
                    v.clamp(0., height)
                },
            }
        });
        self.billboard(p, vertices, color, Material::Capture);
    }

    pub fn billboard(
        &mut self,
        p: Vec3,
        vertices: [Vertex; 4],
        color: u32,
        material: Material,
    ) -> bool {
        self.project_card(p, vertices, color, material, false, &mut [0., 0., 0., 1.])
    }

    pub(crate) fn offset_billboard(
        &mut self,
        p: Vec3,
        vertices: [Vertex; 4],
        color: u32,
        material: Material,
    ) {
        let [a, b, c, d] = vertices;
        let x = (a.x + b.x + c.x + d.x) * 0.25;
        let y = (a.y + b.y + c.y + d.y) * 0.25;
        self.project_card(p, vertices, color, material, false, &mut [x, y, 0., 1.]);
    }

    pub(crate) fn horizontal(
        &mut self,
        p: Vec3,
        vertices: [Vertex; 4],
        color: u32,
        material: Material,
    ) {
        self.project_card(p, vertices, color, material, true, &mut [0., 0., 0., 1.]);
    }

    pub(crate) fn project_card(
        &mut self,
        p: Vec3,
        vertices: [Vertex; 4],
        color: u32,
        material: Material,
        horizontal: bool,
        point: &mut [f32; 4],
    ) -> bool {
        let mut world = if horizontal {
            glam::Mat4::IDENTITY.to_cols_array_2d()
        } else {
            self.world
        };
        world[3] = [p.x, -p.y, p.z, 1.];
        *point = transform(&self.camera, transform(&world, *point));
        if self.reject(*point) {
            return false;
        }
        let points = vertices.map(|v| Point {
            position: if horizontal {
                [v.x, 0., v.y]
            } else {
                [v.x, v.y, 0.]
            },
            color,
            uv: [v.u, v.v],
        });
        self.enqueue(point[2], material, world, points);
        true
    }

    pub(crate) fn quad_depth(&self, points: [Vec3; 4]) -> Option<f32> {
        self.quad_depth4(points.map(|p| p.extend(1.).to_array()))
    }

    pub(crate) fn quad_depth4(&self, points: [[f32; 4]; 4]) -> Option<f32> {
        let mut clipped = true;
        let mut depth = 0.;
        for p in points {
            let (z, outside) = self.test_point(p);
            clipped &= outside;
            depth = z;
        }
        (!clipped).then_some(depth)
    }

    pub(crate) fn centered_quad(
        &mut self,
        corners: [Vec3; 4],
        uv: [[f32; 2]; 4],
        color: u32,
        material: Material,
    ) {
        let center = corners.iter().copied().sum::<Vec3>() * 0.25;
        let (depth, outside) = self.test_point(center.extend(1.).to_array());
        if !outside {
            self.world_quad(depth, material, corners, uv, [color; 4]);
        }
    }

    pub(crate) fn world_quad(
        &mut self,
        depth: f32,
        material: Material,
        positions: [Vec3; 4],
        uv: [[f32; 2]; 4],
        color: [u32; 4],
    ) {
        let points = std::array::from_fn(|i| Point {
            position: positions[i].to_array(),
            color: color[i],
            uv: uv[i],
        });
        self.enqueue(
            depth,
            material,
            glam::Mat4::IDENTITY.to_cols_array_2d(),
            points,
        );
    }

    pub fn facing(&self, p: Vec3) -> Matrix {
        let mut world = self.world;
        world[3][..3].copy_from_slice(&[p.x, -p.y, p.z]);
        world
    }

    pub fn fan(
        &mut self,
        depth: f32,
        texture: u32,
        world: Matrix,
        center: Point,
        [a, b, c, d]: [Point; 4],
    ) {
        let start = self.header(depth, tag::FAN_ADD, Some(texture), world);
        self.words
            .extend_from_slice(bytemuck::cast_slice(&[center, a, b, d, c, a]));
        self.words.push(6);
        self.words[start] = (self.words.len() - start) as u32;
    }

    pub fn enqueue(&mut self, depth: f32, material: Material, world: Matrix, points: [Point; 4]) {
        let (callback, texture) = match material {
            Material::Add(t) => (tag::QUAD_ADD, Some(t)),
            Material::Alpha(t) => (tag::QUAD, Some(t)),
            Material::Overlay(subtract) => (
                if subtract {
                    tag::OVERLAY_SUB
                } else {
                    tag::OVERLAY_ADD
                },
                Some(2),
            ),
            Material::Subtract(t) => (tag::QUAD_SUB, Some(t)),
            Material::Capture => (tag::CAPTURE_QUAD, None),
        };

        let start = self.header(depth, callback, texture, world);
        self.words.extend_from_slice(bytemuck::cast_slice(&points));
        self.words[start] = (self.words.len() - start) as u32;
    }

    pub(crate) fn trail(&mut self, path: &[Vec3], count: u32) {
        self.fading_trail(path, count, 0);
    }

    fn fading_trail(&mut self, path: &[Vec3], count: u32, step: u32) {
        let start = self.header(0., tag::TRAIL, Some(0), crate::math::IDENTITY);
        for (i, p) in path.iter().enumerate() {
            let u = if i % 2 == 0 { 73. } else { 49. };
            let point = Point {
                position: [p.x, -p.y, p.z],
                color: u32::MAX - ((i as u32 * step) << 24),
                uv: [u / 256., 123. / 256.],
            };
            self.words
                .extend_from_slice(bytemuck::cast_slice(std::slice::from_ref(&point)));
        }
        self.words.push(count);
        self.words[start] = (self.words.len() - start) as u32;
    }

    fn begin(&mut self, callback: u32, depth: f32) -> usize {
        let start = self.words.len();
        self.offsets.push(self.length + start as u32);
        self.words.extend([0, callback, depth.to_bits()]);
        start
    }

    fn solid_header(&mut self, callback: u32, depth: f32) -> usize {
        let start = self.begin(callback, depth);
        self.words.extend([0x42, 16]);
        self.words.extend(
            crate::math::IDENTITY
                .into_iter()
                .flatten()
                .map(f32::to_bits),
        );
        start
    }

    pub(crate) fn shard_shadow(&mut self, p: Vec3) {
        let vertices = std::array::from_fn(|i| Vertex {
            x: [50., 0., 0., -50.][i],
            y: [0., 50., -50., 0.][i],
            u: [224.5, 255.5][i % 2] / 256.,
            v: [64.5, 95.5][i / 2] / 256.,
        });
        self.horizontal(p, vertices, 0x20000000, Material::Alpha(6));
    }

    pub(crate) fn prop_dust(&mut self, p: Vec3, alpha: u8) {
        // Culling reads a separate uninitialized vector. Retain the
        // zero-initialized center observed in the portable build.
        let (depth, rejected) = self.test_point([0.; 4]);
        if rejected {
            return;
        }
        let start = self.solid_header(tag::POINTS, depth);
        self.words.extend([
            p.x.to_bits(),
            (0. - p.y).to_bits(),
            p.z.to_bits(),
            u32::from(alpha) << 24 | 0x808080,
            1,
        ]);
        self.words[start] = (self.words.len() - start) as u32;
    }

    pub fn points(&mut self, points: impl Iterator<Item = (Vec3, u32)>) {
        let start = self.solid_header(tag::POINTS_ADD, 0.);
        let mut count = 0;
        for (p, color) in points {
            if self.test_point([p.x, -p.y, p.z, 1.]).1 {
                continue;
            }
            self.words
                .extend([p.x.to_bits(), (-p.y).to_bits(), p.z.to_bits(), color]);
            count += 1;
        }
        self.words.push(count);
        self.words[start] = (self.words.len() - start) as u32;
    }

    fn header(&mut self, depth: f32, callback: u32, texture: Option<u32>, world: Matrix) -> usize {
        let start = self.begin(callback, depth);
        self.words.extend(texture);
        self.words.extend([0x142, 24]);
        self.words
            .extend(world.iter().flatten().map(|v| v.to_bits()));
        start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_capture_samples_still_consume_their_eight_draws() {
        let identity = glam::Mat4::IDENTITY.to_cols_array_2d();
        let mut view = View::new(identity, identity);
        view.capture = [640., 480.];
        let mut rng = Random(1);
        view.diamond(Vec3::Z, 1., 0xffffffff, &mut rng);
        assert_eq!(rng.0, 0x72ae7869);
        assert!(view.offsets.is_empty());
    }

    #[test]
    fn shard_shadow_is_a_floor_aligned_diamond_in_the_first_texture_atlas() {
        let mut view = View::new(crate::math::IDENTITY, crate::math::IDENTITY);
        view.shard_shadow(Vec3::new(0.25, -0.75, 0.5));
        assert_eq!(view.offsets, [0]);
        assert_eq!(view.words[3], 6);
        assert_eq!(
            view.words[18..22],
            [0.25f32, 0.75, 0.5, 1.].map(f32::to_bits)
        );
        assert_eq!(
            view.words[22..28],
            [
                50f32.to_bits(),
                0,
                0,
                0x20000000,
                (224.5f32 / 256.).to_bits(),
                (64.5f32 / 256.).to_bits()
            ]
        );
        assert_eq!(view.words[35], 0);
        assert_eq!(view.words[36], (-50f32).to_bits());
    }

    #[test]
    fn split_limit_reserves_space_for_the_end_of_the_card() {
        let identity = glam::Mat4::IDENTITY.to_cols_array_2d();
        let mut view = View::new(identity, identity);
        view.length = 0xcccb;
        view.split = true;
        let draw = |view: &mut View| {
            view.billboard(Vec3::Z * 0.5, [Vertex::default(); 4], 0, Material::Add(6))
        };
        assert!(draw(&mut view));
        assert!(!draw(&mut view));
        assert_eq!(view.offsets, [0xcccb]);
        view.split = false;
        assert!(draw(&mut view));
        assert_eq!(view.offsets[1], 0xcccb + 46);
    }
}
