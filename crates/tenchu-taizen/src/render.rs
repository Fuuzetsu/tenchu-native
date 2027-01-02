//! Display-list reader and portable rasterizer for the game's two drawing paths.
use crate::{Game, data, retail::field};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::collections::{BTreeMap, HashMap};
use tenchu_assets::pixels::{Image, image_id};

pub type Artwork = BTreeMap<String, Image>;

pub const WIDTH: usize = 480;
pub const HEIGHT: usize = 272;

#[derive(Default, Clone, Copy)]
struct Vertex {
    position: Vec4,
    uv: Vec2,
    color: Vec4,
    fog: f32,
}
impl Vertex {
    fn mix(self, b: Self, t: f32) -> Self {
        Self {
            position: self.position.lerp(b.position, t),
            uv: self.uv.lerp(b.uv, t),
            color: self.color.lerp(b.color, t),
            fog: self.fog + (b.fog - self.fog) * t,
        }
    }
}
fn read<const N: usize>(bytes: &[u8], offset: usize) -> [u8; N] {
    bytes
        .get(offset..offset + N)
        .and_then(|b| b.try_into().ok())
        .unwrap_or([0; N])
}
fn word(bytes: &[u8], p: usize) -> u32 {
    u32::from_le_bytes(read(bytes, p))
}
fn rgba(c: u32) -> Vec4 {
    Vec4::from_array(c.to_le_bytes().map(f32::from)) / 255.0
}
fn packed(c: Vec4) -> u32 {
    u32::from_le_bytes(c.to_array().map(|v| (v * 255. + 0.5) as u8))
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
struct Texture {
    base: usize,
    palette: usize,
    width: usize,
    height: usize,
    stride: usize,
    format: u32,
    swizzle: bool,
    clamp: u32,
}
impl Texture {
    fn sample(&self, bytes: &[u8], uv: Vec2, replacement: Option<&Image>) -> Vec4 {
        let coord = |x: f32, size: usize, clamp| {
            if clamp {
                x.floor().clamp(0., size as f32 - 1.) as usize
            } else {
                x.floor() as i32 as usize & (size - 1)
            }
        };
        let x = coord(uv.x, self.width, self.clamp & 1 != 0);
        let y = coord(uv.y, self.height, self.clamp & 256 != 0);
        if let Some(image) = replacement {
            let [w, h] = image.size.map(|i| i as usize);
            let u = x * w / self.width;
            let v = y * h / self.height;
            return rgba(word(&image.rgba, 4 * (v * w + u)));
        }
        let byte = |x: usize| match self.format {
            3 => x * 4,
            4 => x / 2,
            _ => x,
        };
        let col = byte(x);
        let row = byte(self.stride);
        let offset = self.base
            + if self.swizzle {
                (y / 8) * row * 8 + (col / 16) * 128 + (y % 8) * 16 + col % 16
            } else {
                y * row + col
            };
        if self.format == 3 {
            return rgba(word(bytes, offset));
        }
        let mut idx = bytes.get(offset).copied().unwrap_or_default() as usize;
        if self.format == 4 {
            idx = (idx >> (4 * (x & 1))) & 15;
        }
        rgba(word(bytes, self.palette + idx * 4))
    }
}
struct Raster<'a> {
    game: &'a Game,
    material: Option<&'a Image>,
    replacements: Option<&'a Artwork>,
    export: Option<Artwork>,
    selected: Option<&'a Image>,
    textures: HashMap<Texture, Option<&'a Image>>,
    mem: &'a [u8],
    image: Vec<u32>,
    depth: Vec<f32>,
    stencil: Vec<u8>,
    reg: [u32; 256],
    tex: Texture,
    matrices: [[f32; 16]; 11],
    base: u32,
    vertices: usize,
    indices: usize,
    light: Vec3,
    budget: usize,
}
impl Game {
    /// RGBA in the UMD's logical viewport. Rendering never advances tasks.
    pub fn render(&self) -> Vec<u8> {
        self.render_with(&Artwork::new())
    }
    pub fn render_with(&self, artwork: &Artwork) -> Vec<u8> {
        let mem = self.memory.borrow();
        let mut gpu = Raster::new(self, &mem);
        if !artwork.is_empty() {
            gpu.replacements = Some(artwork);
        }
        gpu.draw();
        gpu.image
            .into_iter()
            .flat_map(|v| (v | 0xff000000).to_le_bytes())
            .collect()
    }
    /// Extract the original textures actually used by this display list.
    /// The shared image identifier includes size and decoded RGBA pixels.
    pub fn artwork(&self) -> Artwork {
        let mem = self.memory.borrow();
        let mut gpu = Raster::new(self, &mem);
        gpu.export = Some(Artwork::new());
        gpu.draw();
        gpu.export.unwrap()
    }
}
impl Raster<'_> {
    fn draw(&mut self) {
        let gpu = self;
        let (near, far, color) = gpu.game.display.fog.get();
        if far > near {
            gpu.reg[0xcd] = far.to_bits() >> 8;
            gpu.reg[0xce] = (far - near).recip().to_bits() >> 8;
            gpu.reg[0xcf] = color;
        }
        gpu.light = gpu.game.display.light.get();
        gpu.list(data::frameCommands as usize, 0);
    }
}
impl<'a> Raster<'a> {
    fn new(game: &'a Game, mem: &'a [u8]) -> Self {
        let mut reg = [0; 256];
        reg[0x55] = 0xffffff;
        reg[0x58] = 255;
        reg[0x56] = 0xffffff;
        reg[0x5c] = 0xffffff;
        reg[0xde] = 5;
        reg[0x42] = 240f32.to_bits() >> 8;
        reg[0x43] = (-136f32).to_bits() >> 8;
        reg[0x45] = 2048f32.to_bits() >> 8;
        reg[0x46] = 2048f32.to_bits() >> 8;
        reg[0x4c] = (2048 - 240) * 16;
        reg[0x4d] = (2048 - 136) * 16;
        Self {
            game,
            material: None,
            replacements: None,
            export: None,
            selected: None,
            textures: HashMap::new(),
            mem,
            image: vec![0; WIDTH * HEIGHT],
            depth: vec![1.; WIDTH * HEIGHT],
            stencil: vec![0; WIDTH * HEIGHT],
            reg,
            tex: Texture::default(),
            matrices: [Mat4::IDENTITY.to_cols_array(); 11],
            base: 0,
            vertices: 0,
            indices: 0,
            light: Vec3::ZERO,
            budget: 1_000_000,
        }
    }
    fn list(&mut self, mut p: usize, level: usize) {
        if level >= 12 || p == 0 {
            return;
        }
        while self.budget > 0 && p + 4 <= self.mem.len() {
            self.budget -= 1;
            let command = word(self.mem, p);
            p += 4;
            let op = (command >> 24) as usize;
            let v = command & 0xffffff;
            self.reg[op] = v;
            let addr = (self.base | v) as usize;
            match op {
                1 => self.vertices = addr,
                2 => self.indices = addr,
                3 => {
                    let color = word(self.mem, p);
                    let values = word(self.mem, p + 4);
                    if v & 1 != 0 {
                        self.image.fill(color)
                    }
                    if v & 2 != 0 {
                        self.stencil.fill((values >> 16) as u8)
                    }
                    if v & 4 != 0 {
                        self.depth.fill((values & 0xffff) as f32 / 32767.5 - 1.)
                    }
                    p += 8;
                }
                4 => self.primitive(v >> 16, (v & 0xffff) as usize),
                8 => p = addr,
                9 => self.imported(),
                10 => self.list(addr, level + 1),
                11 | 12 => return,
                0x10 => self.base = (v & 0xf0000) << 8,
                0x2b | 0x3b | 0x3d | 0x3f => {
                    let cursor = self.reg[op - 1] as usize;
                    let (i, offset) = match op {
                        0x2b => (cursor / 12, cursor % 12),
                        0x3b => (8, cursor),
                        0x3d => (9, cursor),
                        _ => (10, cursor),
                    };
                    let j = if op == 0x3f {
                        offset
                    } else {
                        offset / 3 * 4 + offset % 3
                    };
                    if i < 11 && j < 16 {
                        self.matrices[i][j] = f32::from_bits(v << 8);
                    }
                    self.reg[op - 1] += 1;
                }
                _ => {}
            }
        }
    }
    fn texture(&self) -> Texture {
        let r = &self.reg;
        Texture {
            base: (r[0xa0] | ((r[0xa8] & 0xf0000) << 8)) as usize,
            palette: (r[0xb0] | ((r[0xb1] & 0xf0000) << 8)) as usize,
            width: 1 << (r[0xb8] & 15),
            height: 1 << ((r[0xb8] >> 8) & 15),
            stride: (r[0xa8] & 0xffff) as usize,
            format: r[0xc3] & 15,
            swizzle: r[0xc2] & 1 != 0,
            clamp: r[0xc7],
        }
    }
    fn primitive(&mut self, mode: u32, n: usize) {
        if n == 0 || n > self.budget {
            return;
        }
        self.budget -= n;
        let fmt = self.reg[0x12];
        self.tex = self.texture();
        if (self.replacements.is_some() || self.export.is_some())
            && self.reg[0x1e] != 0
            && self.tex.base != 0
            && self.tex.width <= 512
            && self.tex.height <= 512
        {
            let key = Texture {
                clamp: 0,
                ..self.tex
            };
            self.selected = *self.textures.entry(key).or_insert_with(|| {
                let original = key.image(self.mem);
                let id = image_id(original.size.map(|v| v as u16), &original.rgba);
                if let Some(out) = &mut self.export {
                    out.insert(id.clone(), original);
                }
                self.replacements.and_then(|map| map.get(&id))
            });
        } else {
            self.selected = None;
        }
        let projection = Mat4::from_cols_array(&self.matrices[10]);
        let world = Mat4::from_cols_array(&self.matrices[8]);
        let clip = projection * Mat4::from_cols_array(&self.matrices[9]) * world;
        let screen = fmt & 0x800000 != 0;
        let mut recent = [Vertex::default(); 3];
        let mut first = Vertex::default();
        let mut stride = 0;
        let index = (fmt >> 11) & 3;
        for i in 0..n {
            let j = match index {
                1 => read::<1>(self.mem, self.indices + i)[0] as usize,
                2 => u16::from_le_bytes(read(self.mem, self.indices + 2 * i)) as usize,
                _ => i,
            };
            if i == 0 && j != 0 {
                stride = self.vertex(self.vertices, fmt, &clip, &world).1;
            }
            let (v, len) = self.vertex(self.vertices + j * stride, fmt, &clip, &world);
            stride = len;
            recent.rotate_left(1);
            recent[2] = v;
            if i == 0 {
                first = v
            }
            let [a, b, c] = recent;
            match mode {
                0 => self.line(c, c),
                1 if i % 2 == 1 => self.line(b, c),
                2 if i > 0 => self.line(b, c),
                3 if i % 3 == 2 => self.triangle([a, b, c], screen),
                4 if i >= 2 => {
                    self.triangle(if i % 2 == 0 { [a, b, c] } else { [b, a, c] }, screen)
                }
                5 if i >= 2 => self.triangle([first, b, c], screen),
                6 if i % 2 == 1 => self.sprite(b, c),
                _ => {}
            }
        }
        if index != 0 {
            self.indices += n * index as usize
        } else {
            self.vertices += stride * n
        }
    }
    fn vertex(&self, start: usize, fmt: u32, clip: &Mat4, world: &Mat4) -> (Vertex, usize) {
        let screen = fmt & 0x800000 != 0;
        let mut p = start;
        let kind = (fmt >> 9) & 3;
        let mut skin = Mat4::ZERO;
        if kind != 0 {
            for i in 0..=((fmt >> 14) & 7) as usize {
                let w = component(self.mem, &mut p, kind, false, false);
                if w != 0.0 {
                    skin += Mat4::from_cols_array(&self.matrices[i]) * w;
                }
            }
        }
        let uvtype = fmt & 3;
        let mut uv = Vec2::ZERO;
        if uvtype != 0 {
            let mut value = || component(self.mem, &mut p, uvtype, false, screen);
            uv = Vec2::new(value(), value());
            if !screen {
                uv += Vec2::new(self.float(0x4a), self.float(0x4b));
                uv *= Vec2::new(self.tex.width as f32, self.tex.height as f32);
            }
        }
        let mut color = rgba(self.reg[0x55] | (self.reg[0x58] << 24));
        if (fmt >> 2) & 7 == 7 {
            p = p.next_multiple_of(4);
            color = rgba(word(self.mem, p));
            p += 4;
        }
        let mut xyz = |kind| {
            let mut value = || component(self.mem, &mut p, kind, true, screen);
            Vec3::new(value(), value(), value())
        };
        let normal = (fmt >> 5) & 3;
        let mut dir = if normal == 0 { Vec3::ZERO } else { xyz(normal) };
        let mut pos = xyz((fmt >> 7) & 3).extend(1.);
        let mut fog = 0.;
        if !screen {
            if kind != 0 {
                pos = skin * pos;
                dir = skin.transform_vector3(dir);
            }
            pos = *clip * pos;
            if self.reg[0x17] != 0 && normal != 0 {
                let light = self.light;
                let amount = world
                    .transform_vector3(dir)
                    .normalize_or_zero()
                    .dot(light)
                    .max(0.);
                let ambient = rgba(self.reg[0x5c]) * color;
                color = (ambient + amount * rgba(self.reg[0x56]))
                    .min(Vec4::ONE)
                    .with_w(color.w);
            }
            if self.reg[0x1f] != 0 && self.reg[0xce] != 0 {
                fog = (1. - (self.float(0xcd) - pos.w) * self.float(0xce)).clamp(0., 1.);
            }
        }
        (
            Vertex {
                position: pos,
                uv,
                color,
                fog,
            },
            p.next_multiple_of(4) - start,
        )
    }
    fn float(&self, op: usize) -> f32 {
        f32::from_bits(self.reg[op] << 8)
    }
    fn sprite(&mut self, a: Vertex, b: Vertex) {
        let delta = b.position - a.position;
        if delta.x == 0. || delta.y == 0. {
            return;
        }
        let lo = a.position.min(b.position);
        let hi = a.position.max(b.position);
        let step = (b.uv - a.uv) / delta.truncate().truncate();
        for y in lo.y.max(0.) as usize..(hi.y as usize).min(HEIGHT) {
            let v = a.uv.y + (y as f32 + 0.5 - a.position.y) * step.y;
            for x in lo.x.max(0.) as usize..(hi.x as usize).min(WIDTH) {
                let u = a.uv.x + (x as f32 + 0.5 - a.position.x) * step.x;
                self.pixel(y * WIDTH + x, b.position.z, Vec2::new(u, v), b.color, 0.);
            }
        }
    }
    fn project(&self, mut v: Vertex) -> Vertex {
        let p = v.position;
        let w = p.w.recip();
        let x = self.float(0x45) - self.reg[0x4c] as f32 / 16.;
        let y = self.float(0x46) - self.reg[0x4d] as f32 / 16.;
        v.position = Vec4::new(
            x + p.x * w * self.float(0x42),
            y + p.y * w * self.float(0x43),
            p.z * w,
            w,
        );
        v.uv *= w;
        v
    }
    fn line(&mut self, a: Vertex, b: Vertex) {
        let screen = self.reg[0x12] & 0x800000 != 0;
        let [a, b] = if screen {
            [a, b]
        } else if a.position.w > 0. && b.position.w > 0. {
            [self.project(a), self.project(b)]
        } else {
            return;
        };
        let count = (a.position - b.position)
            .abs()
            .max_element()
            .clamp(1., 1024.) as usize;
        for i in 0..=count {
            let v = a.mix(b, i as f32 / count as f32);
            let p = v.position;
            if p.x >= 0. && p.y >= 0. && p.x < WIDTH as f32 && p.y < HEIGHT as f32 {
                self.pixel(
                    p.y as usize * WIDTH + p.x as usize,
                    p.z,
                    v.uv,
                    v.color,
                    v.fog,
                );
            }
        }
    }
    fn triangle(&mut self, mut tri: [Vertex; 3], screen: bool) {
        if !screen {
            let z = |v: Vertex| v.position.z + v.position.w;
            if tri.iter().any(|&v| z(v) < 0.) {
                let mut clipped = [Vertex::default(); 4];
                let mut count = 0;
                for i in 0..3 {
                    let a = tri[i];
                    let b = tri[(i + 1) % 3];
                    if z(a) >= 0. {
                        clipped[count] = a;
                        count += 1;
                    }
                    if (z(a) >= 0.) != (z(b) >= 0.) {
                        clipped[count] = a.mix(b, z(a) / (z(a) - z(b)));
                        count += 1;
                    }
                }
                for i in 2..count {
                    self.fill([clipped[0], clipped[i - 1], clipped[i]].map(|v| self.project(v)));
                }
                return;
            }
            tri = tri.map(|v| self.project(v));
        }
        self.fill(tri);
    }
    fn fill(&mut self, [a, b, c]: [Vertex; 3]) {
        let [p, q, r] = [a, b, c].map(|v| v.position.truncate().truncate());
        let lo = p.min(q).min(r);
        let hi = p.max(q).max(r);
        let area = (q - p).perp_dot(r - p);
        if area.abs() < 0.0001 || (self.reg[0x1d] != 0 && (area > 0.) == (self.reg[0x9b] == 0)) {
            return;
        }
        let inv = area.recip();
        for y in lo.y.max(0.) as usize..(hi.y.ceil() as usize).min(HEIGHT) {
            for x in lo.x.max(0.) as usize..(hi.x.ceil() as usize).min(WIDTH) {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - p;
                let v = d.perp_dot(r - p) * inv;
                let w = (q - p).perp_dot(d) * inv;
                let u = 1. - v - w;
                if u < 0. || v < 0. || w < 0. {
                    continue;
                }
                let z = a.position.z * u + b.position.z * v + c.position.z * w;
                let depth = a.position.w * u + b.position.w * v + c.position.w * w;
                let uv = (a.uv * u + b.uv * v + c.uv * w) / depth;
                let color = a.color * u + b.color * v + c.color * w;
                self.pixel(
                    y * WIDTH + x,
                    z,
                    uv,
                    color,
                    a.fog * u + b.fog * v + c.fog * w,
                );
            }
        }
    }
    fn pixel(&mut self, i: usize, z: f32, uv: Vec2, mut color: Vec4, fog: f32) {
        let r = &self.reg;
        if r[0x23] != 0 && (z > 1. || !compare(r[0xde], z, self.depth[i])) {
            return;
        }
        if let Some(image) = self.material {
            let [w, h] = image.size.map(|v| v as usize);
            let x = (uv.x.rem_euclid(1.) * w as f32) as usize % w;
            let y = (uv.y.rem_euclid(1.) * h as f32) as usize % h;
            color *= rgba(word(&image.rgba, (y * w + x) * 4));
            if color.w < 0.1 {
                return;
            }
        } else if r[0x1e] != 0 && self.tex.base != 0 {
            let texel = self.tex.sample(self.mem, uv, self.selected);
            color *= texel;
        }
        if r[0x22] != 0 {
            let test = r[0xdb];
            let mask = (test >> 16) & 255;
            if !compare(
                test & 7,
                (((color.w * 255.).round() as u32) & mask) as f32,
                ((test >> 8) & mask) as f32,
            ) {
                return;
            }
        }
        if r[0x24] != 0 {
            let test = r[0xdc];
            let mask = (test >> 16) as u8;
            let reference = (test >> 8) as u8;
            let current = self.stencil[i];
            if !compare(test & 7, (reference & mask) as f32, (current & mask) as f32) {
                return;
            }
            self.stencil[i] = match (r[0xdd] >> 16) & 7 {
                1 => 0,
                2 => reference,
                3 => !current,
                4 => current.saturating_add(1),
                5 => current.saturating_sub(1),
                _ => current,
            };
        }
        if fog > 0. {
            color = color.lerp(rgba(r[0xcf]).with_w(color.w), fog);
        }
        if r[0x21] != 0 {
            let dst = rgba(self.image[i]);
            let blend = r[0xdf];
            let src = match blend & 15 {
                0 => color * dst,
                1 => color * (Vec4::ONE - dst),
                2 => color * color.w,
                3 => color * (1. - color.w),
                10 => color * rgba(r[0xe0]),
                _ => color,
            };
            let bg = match (blend >> 4) & 15 {
                0 => dst * color,
                1 => dst * (Vec4::ONE - color),
                2 => dst * color.w,
                3 => dst * (1. - color.w),
                10 => dst * rgba(r[0xe1]),
                _ => dst,
            };
            color = match (blend >> 8) & 7 {
                1 => src - bg,
                2 => bg - src,
                _ => src + bg,
            }
        }
        self.image[i] = packed(color);
        if r[0xe7] == 0 && r[0x23] != 0 {
            self.depth[i] = z
        }
    }
}
fn compare(op: u32, a: f32, b: f32) -> bool {
    match op {
        0 => false,
        1 => true,
        2 => a == b,
        3 => a != b,
        4 => a < b,
        5 => a <= b,
        6 => a > b,
        _ => a >= b,
    }
}
fn component(bytes: &[u8], p: &mut usize, kind: u32, signed: bool, screen: bool) -> f32 {
    let (value, divisor) = match kind {
        1 => {
            let x = read::<1>(bytes, *p)[0];
            *p += 1;
            (if signed { x as i8 as f32 } else { x as f32 }, 128.)
        }
        2 => {
            *p = p.next_multiple_of(2);
            let x = u16::from_le_bytes(read(bytes, *p));
            *p += 2;
            (if signed { x as i16 as f32 } else { x as f32 }, 32768.)
        }
        3 => {
            *p = p.next_multiple_of(4);
            let x = word(bytes, *p);
            *p += 4;
            return f32::from_bits(x);
        }
        _ => return 0.,
    };
    if screen { value } else { value / divisor }
}

impl Game {
    pub(crate) fn decode_texture(&self, ptr: i32) -> tenchu_assets::Result<Image> {
        let width = usize::from(self.u16(ptr + field::Texture_width));
        let height = usize::from(self.u16(ptr + field::Texture_height));
        if !width.is_power_of_two() || !height.is_power_of_two() || width > 512 || height > 512 {
            return Err("Invalid Taizen material".into());
        }
        let tex = Texture {
            base: (ptr + self.i32(ptr + field::Texture_pixelOffset)) as usize,
            palette: (ptr + self.i32(ptr + field::Texture_paletteOffset)) as usize,
            width,
            height,
            stride: width,
            format: 5,
            swizzle: true,
            clamp: 0,
        };
        let memory = self.memory.borrow();
        Ok(tex.image(&memory))
    }
}
impl Texture {
    fn image(&self, memory: &[u8]) -> Image {
        let mut rgba = Vec::with_capacity(self.width * self.height * 4);
        for y in 0..self.height {
            for x in 0..self.width {
                rgba.extend_from_slice(
                    &packed(self.sample(memory, Vec2::new(x as f32, y as f32), None)).to_le_bytes(),
                );
            }
        }
        Image {
            size: [self.width as u32, self.height as u32],
            rgba,
        }
    }
}
impl Raster<'_> {
    fn imported(&mut self) {
        let g = self.game;
        let Some(model) = &g.imported else { return };
        let actor = g.i32(data::primaryPlayer);
        if actor == 0 {
            return;
        }
        let joints = g.i32(actor + field::Actor_model + field::ActorModel_joints);
        let world = Mat4::from_cols_array(&self.matrices[8]);
        let clip = Mat4::from_cols_array(&self.matrices[10])
            * Mat4::from_cols_array(&self.matrices[9])
            * world;
        let matrices: [_; 31] = std::array::from_fn(|i| {
            let bind = Mat4::from_cols_array(&model.mesh.inverse_bind[i]);
            let joint = crate::exchange::JOINTS[i] as i32;
            g.matrix(joints + 272 * joint + field::ModelJoint_transform) * bind
        });
        for tri in &model.mesh.triangles {
            let Some(tex) = model.textures.get(tri.texture) else {
                continue;
            };
            if tex.size.contains(&0) {
                continue;
            }
            self.material = Some(tex);
            let vertices = tri.vertices.map(|v| {
                let [a, b] = v.joints.map(|i| matrices[i as usize]);
                let m = a * v.weights[0] + b * v.weights[1];
                let position = clip * m.transform_point3(v.position.into()).extend(1.);
                let normal = world
                    .transform_vector3(m.transform_vector3(v.normal.into()))
                    .normalize_or_zero();
                let amount = normal.dot(self.light).max(0.);
                let color = (rgba(self.reg[0x5c]) + amount * rgba(0x7f7f7f))
                    .min(Vec4::ONE)
                    .with_w(1.);
                let fog = if self.reg[0x1f] != 0 && self.reg[0xce] != 0 {
                    (1. - (self.float(0xcd) - position.w) * self.float(0xce)).clamp(0., 1.)
                } else {
                    0.
                };
                Vertex {
                    position,
                    uv: v.uv.into(),
                    color,
                    fog,
                }
            });
            self.triangle(vertices, false);
        }
        self.material = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_texture_uses_low_nibble_first_and_wraps_negative_u() {
        let texture = Texture {
            width: 4,
            height: 1,
            stride: 4,
            format: 4,
            palette: 4,
            ..Default::default()
        };
        let mut data = [0u8; 68];
        data[0] = 0x21;
        data[1] = 0x43;
        data[8..12].copy_from_slice(&[255, 0, 0, 255]);
        data[20..24].copy_from_slice(&[0, 0, 255, 255]);
        let sample = |x| texture.sample(&data, Vec2::new(x, 0.), None);
        assert_eq!(sample(0.), Vec4::new(1., 0., 0., 1.));
        assert_eq!(sample(-1.), Vec4::new(0., 0., 1., 1.));
    }
}
