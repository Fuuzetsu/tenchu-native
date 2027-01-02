//! Display-list reader and portable rasterizer for the game's two drawing paths.
use crate::{Game, data, retail::field};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tenchu_assets::pixels::{Image, image_id};

mod actors;
pub mod batches;
mod catalog;
pub mod interpolation;
mod visibility;

pub type Artwork = BTreeMap<String, Arc<Image>>;

/// The host may defer work on disc-backed replacements until the first draw.
pub trait Replacements {
    fn imported(&self, _id: &str) -> Option<&Levels> {
        None
    }
    fn is_empty(&self) -> bool;
    fn resolve<'a>(&self, id: &str, original: &dyn Fn() -> &'a Image) -> Option<Arc<Image>>;
}

impl Replacements for Artwork {
    fn is_empty(&self) -> bool {
        self.is_empty()
    }

    fn resolve<'a>(&self, id: &str, _: &dyn Fn() -> &'a Image) -> Option<Arc<Image>> {
        self.get(id).cloned()
    }
}

/// Command addresses for the current frame only. Kept out of PSP address space.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Tags {
    shadow: (usize, usize),
    water: (usize, usize),
    blood: Vec<(usize, usize, usize)>,
    models: Vec<(usize, usize, i32, bool)>,
}
impl Game {
    pub fn tags(&self) -> Tags {
        Tags {
            shadow: self.display.shadow.get(),
            water: self.display.water.get(),
            blood: self.display.blood.borrow().clone(),
            models: self.display.models.borrow().clone(),
        }
    }
    pub fn set_tags(&mut self, t: Tags) {
        self.display.shadow.set(t.shadow);
        self.display.water.set(t.water);
        self.display.blood.replace(t.blood);
        self.display.models.replace(t.models);
    }
}
#[derive(Clone, Copy, Default)]
pub struct Model {
    pub slot: usize,
    pub offsets: [Vec3; 4],
    pub coat: f32,
    pub reflect: f32,
    pub metal_only: bool,
    pub wound: Option<Vec3>,
    pub color: Vec3,
}
#[derive(Clone, Copy, Default)]
struct Part {
    base: usize,
    weapon: bool,
    model: Model,
}
/// Presentation-only controls. The UMD's command lists and simulation are untouched.
#[derive(Clone)]
pub struct Options {
    pub models: Vec<Model>,
    pub pose: Option<interpolation::Sample>,
    pub refinement: u16,
    pub magnification: u16,
    pub relief: u16,
    pub relief_strength: f32,
    pub mipmaps: bool,
    pub anisotropy: u16,
    pub upscale: u16,
    pub size: [usize; 2],
    pub camera: Option<Mat4>,
    pub free_camera: bool,
    pub bilinear: bool,
    pub textures: bool,
    pub shading: bool,
    pub fog: bool,
    pub distance: f32,
    pub shadows: bool,
    pub hud: bool,
    pub cross_confirm: Option<bool>,
    pub light: Option<(Vec3, Vec3, f32)>,
    pub blood: [bool; 3],
    pub blood_color: Option<Vec3>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            models: Vec::new(),
            pose: None,
            refinement: 0,
            magnification: 0,
            relief: 0,
            relief_strength: 0.,
            mipmaps: false,
            anisotropy: 1,
            upscale: 1,
            size: [WIDTH, HEIGHT],
            camera: None,
            free_camera: false,
            bilinear: false,
            textures: true,
            shading: true,
            fog: true,
            distance: 1.,
            shadows: true,
            hud: true,
            cross_confirm: None,
            light: None,
            blood: [true; 3],
            blood_color: None,
        }
    }
}
pub struct Frame<'a> {
    pub width: usize,
    pub height: usize,
    pub image: &'a mut [u32],
    pub water: &'a [bool],
    pub scenery: &'a [bool],
    pub depth: &'a [f32],
}

pub const WIDTH: usize = 480;
pub const HEIGHT: usize = 272;
pub const MAX_DIMENSION: usize = 8192;

#[derive(Default, Clone, Copy)]
struct Vertex {
    local: Vec3,
    normal: Vec3,
    position: Vec4,
    uv: Vec2,
    color: Vec4,
    fog: f32,
}
impl Vertex {
    fn mix(self, b: Self, t: f32) -> Self {
        Self {
            local: self.local.lerp(b.local, t),
            normal: self.normal.lerp(b.normal, t),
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
            } else if size.is_power_of_two() {
                x.floor() as i32 as usize & (size - 1)
            } else {
                (x.floor() as i32).rem_euclid(size as i32) as usize
            }
        };
        let x = coord(uv.x, self.width, self.clamp & 1 != 0);
        let y = coord(uv.y, self.height, self.clamp & 256 != 0);
        if let Some(image) = replacement {
            let [w, h] = image.size.map(|i| i as usize);
            let u = coord(uv.x * w as f32 / self.width as f32, w, self.clamp & 1 != 0);
            let v = coord(
                uv.y * h as f32 / self.height as f32,
                h,
                self.clamp & 256 != 0,
            );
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
pub type Levels = Arc<[Image]>;

#[derive(Default)]
pub(crate) struct Cache {
    bytes: usize,
    entries: HashMap<Texture, Entry>,
}
#[derive(Default)]
struct Entry {
    pixels: Vec<u8>,
    palette: Vec<u8>,
    id: Option<String>,
    filter: (u16, bool),
    replacement: Option<std::sync::Weak<Image>>,
    levels: Levels,
}

impl Cache {
    // PSP addresses can be reused at any time, including on a state restore.
    // Compare both sources once per frame before reusing any decoded artwork.
    fn entry(&mut self, tex: Texture, mem: &[u8]) -> &mut Entry {
        let bytes = |x: usize| match tex.format {
            3 => x * 4,
            4 => x.div_ceil(2),
            _ => x,
        };
        let stride = bytes(tex.stride);
        let line = bytes(tex.width);
        let length = if tex.swizzle {
            (tex.height - 1) / 8 * stride * 8 + line.div_ceil(16) * 128
        } else {
            (tex.height - 1) * stride + line
        };
        let range =
            |base: usize, len: usize| mem.get(base..).map_or(&[][..], |v| &v[..v.len().min(len)]);
        let pixels = range(tex.base, length);
        let palette = range(
            tex.palette,
            match tex.format {
                3 => 0,
                4 => 64,
                _ => 1024,
            },
        );
        if self.bytes > 96 * 1024 * 1024 {
            self.entries.clear();
            self.bytes = 0;
        }
        let e = self.entries.entry(tex).or_default();
        if pixels != e.pixels || palette != e.palette {
            self.bytes += pixels.len() + palette.len();
            *e = Entry {
                pixels: pixels.to_vec(),
                palette: palette.to_vec(),
                ..Entry::default()
            };
        }
        e
    }

    fn pyramid(
        &mut self,
        tex: Texture,
        mem: &[u8],
        replacement: Option<&Arc<Image>>,
        filter: (u16, bool),
    ) -> Levels {
        let entry = self.entry(tex, mem);
        if entry.filter == filter
            && !entry.levels.is_empty()
            && match (&entry.replacement, replacement) {
                (None, None) => true,
                (Some(old), Some(image)) => std::ptr::eq(old.as_ptr(), Arc::as_ptr(image)),
                _ => false,
            }
        {
            return entry.levels.clone();
        }
        let (upscale, mipmaps) = filter;
        let base = if let Some(img) = replacement {
            (**img).clone()
        } else if upscale > 1 {
            tex.image(mem).upscale(upscale)
        } else {
            tex.image(mem)
        };
        let mut levels = vec![base];
        if mipmaps {
            while let Some(prev) = levels.last() {
                if prev.size == [1, 1] {
                    break;
                }
                let rgba = tenchu_assets::pixels::reduce_mip(&prev.rgba, prev.size, true);
                levels.push(Image {
                    size: prev.size.map(|x| (x / 2).max(1)),
                    rgba,
                });
            }
        }
        let bytes = levels.iter().map(|l| l.rgba.len()).sum::<usize>();
        entry.replacement = replacement.map(Arc::downgrade);
        entry.filter = filter;
        entry.levels = levels.into();
        let result = entry.levels.clone();
        self.bytes += bytes;
        result
    }
}
struct Raster<'a> {
    map: visibility::Map,
    batches: Option<batches::Batches>,
    game: &'a Game,
    options: Options,
    blood: bool,
    model_clip: Mat4,
    pyramids: HashMap<(Texture, bool), Levels>,
    active_levels: Option<Levels>,
    footprint: [Vec2; 2],
    part: Option<Part>,
    bones: [usize; 8],
    surface: bool,
    water: Vec<bool>,
    scenery: Vec<bool>,
    scale: Vec2,
    width: usize,
    height: usize,
    material: Option<&'a Levels>,
    replacements: Option<&'a dyn Replacements>,
    export: Option<Artwork>,
    selected: Option<Arc<Image>>,
    textures: HashMap<Texture, Option<Arc<Image>>>,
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
    pub fn render_with(&self, artwork: &dyn Replacements) -> Vec<u8> {
        self.render_frame(artwork, Options::default(), |_| {})
    }
    pub fn render_frame(
        &self,
        artwork: &dyn Replacements,
        options: Options,
        mut effects: impl FnMut(Frame<'_>),
    ) -> Vec<u8> {
        let mem = self.memory.borrow();
        let mut gpu = Raster::new(self, &mem, options, false);
        if !artwork.is_empty() {
            gpu.replacements = Some(artwork);
        }
        gpu.draw(&mut effects);
        gpu.image
            .into_iter()
            .flat_map(|v| (v | 0xff000000).to_le_bytes())
            .collect()
    }
    /// Extract the original textures actually used by this display list.
    /// The shared image identifier includes size and decoded RGBA pixels.
    pub fn artwork(&self) -> Artwork {
        let mem = self.memory.borrow();
        let mut gpu = Raster::new(self, &mem, Options::default(), false);
        gpu.export = Some(Artwork::new());
        gpu.draw(&mut |_| {});
        gpu.export.unwrap()
    }
}
impl Raster<'_> {
    fn draw(&mut self, effects: &mut dyn FnMut(Frame<'_>)) {
        let gpu = self;
        let (near, far, color) = gpu.game.display.fog.get();
        if far > near {
            gpu.reg[0xcd] = far.to_bits() >> 8;
            gpu.reg[0xce] = (far - near).recip().to_bits() >> 8;
            gpu.reg[0xcf] = color;
        }
        gpu.light = gpu.game.display.light.get();
        gpu.list(data::frameCommands as usize, 0, effects);
    }
}
impl<'a> Raster<'a> {
    fn new(game: &'a Game, mem: &'a [u8], mut options: Options, hardware: bool) -> Self {
        let [width, height] = options.size.map(|n| n.clamp(1, MAX_DIMENSION));
        let pixels = if hardware { 0 } else { width * height };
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
            batches: hardware.then(batches::Batches::default),
            map: visibility::Map::new(game, &mut options),
            options,
            blood: false,
            model_clip: Mat4::IDENTITY,
            footprint: [Vec2::ZERO; 2],
            pyramids: HashMap::new(),
            active_levels: None,
            part: None,
            bones: [0; 8],
            surface: false,
            water: vec![false; pixels],
            scenery: vec![false; pixels],
            scale: Vec2::new(width as f32 / WIDTH as f32, height as f32 / HEIGHT as f32),
            width,
            height,
            material: None,
            replacements: None,
            export: None,
            selected: None,
            textures: HashMap::new(),
            mem,
            image: vec![0; pixels],
            depth: vec![1.; pixels],
            stencil: vec![0; pixels],
            reg,
            tex: Texture::default(),
            matrices: [Mat4::IDENTITY.to_cols_array(); 11],
            base: 0,
            vertices: 0,
            indices: 0,
            light: Vec3::ZERO,
            budget: 4_000_000,
        }
    }
    fn list(&mut self, mut p: usize, level: usize, effects: &mut dyn FnMut(Frame<'_>)) {
        if level >= 12 || p == 0 {
            return;
        }
        while self.budget > 0 && p + 4 <= self.mem.len() {
            if level == 1
                && let Some(&(tail, next)) = self.map.props.front()
                && p == tail
            {
                self.map.props.pop_front();
                if next == 0 {
                    return;
                }
                self.base = (next as u32) & 0x0f00_0000;
                p = next;
                continue;
            }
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
                    if let Some(batches) = &mut self.batches {
                        if !batches.vertices.is_empty() || v & 7 != 7 || values != 0xffff {
                            batches.unsupported = true;
                        }
                        batches.clear = color;
                    }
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
                4 => {
                    let (a, b) = self.game.display.water.get();
                    self.set_part(p);
                    self.surface = p > a && p <= b;
                    let kind = self
                        .game
                        .display
                        .blood
                        .borrow()
                        .iter()
                        .find(|&&(a, b, _)| p > a && p <= b)
                        .map(|e| e.2);
                    self.blood = kind.is_some();
                    let (start, end) = self.game.display.shadow.get();
                    if (self.options.shadows || p <= start || p > end)
                        && kind.is_none_or(|k| self.options.blood.get(k).copied().unwrap_or(true))
                    {
                        self.primitive(v >> 16, (v & 0xffff) as usize)
                    }
                }
                8 => p = addr,
                9 => {
                    self.set_part(p);
                    self.imported();
                }
                10 => {
                    self.set_part(p);
                    if let Some(part) = self.part.filter(|part| {
                        !part.weapon && addr >= part.base && addr - part.base < 29 * 52
                    }) {
                        let slot = self.reg[0x2a] as usize / 12;
                        if slot < 8 {
                            self.bones[slot] = (addr - part.base) / 52;
                        }
                    }
                    let overlay = level == 0
                        && (addr == data::overlayCommands as usize
                            || addr == data::overlayCommands as usize + 114688);
                    if overlay {
                        self.extra_models(effects);
                        if let Some(frame) = self.batches.as_mut() {
                            frame.overlay.get_or_insert(frame.draws.len());
                        }
                        effects(Frame {
                            image: &mut self.image,
                            water: &self.water,
                            scenery: &self.scenery,
                            depth: &self.depth,
                            width: self.width,
                            height: self.height,
                        });
                    }
                    if !overlay || self.options.hud {
                        self.list(addr, level + 1, effects);
                        if level == 0
                            && let Some(i) =
                                self.map.chunks.iter().position(|pass| pass.setup == addr)
                        {
                            let pass = self.map.chunks.swap_remove(i);
                            // Each retail sceGuCallList emits BASE followed by CALL.
                            p += 8 * pass.original;
                            for list in pass.lists {
                                self.base = (list as u32) & 0x0f00_0000;
                                self.list(list, 1, effects);
                            }
                        }
                    }
                }
                11 | 12 => return,
                0x1c if v == 0 && self.map.distance > 0. => {
                    let (start, end) = self.game.display.water.get();
                    if p > start && p <= end {
                        self.distant_water();
                    }
                }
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
                        if i <= 8
                            && offset == 11
                            && let Some(matrix) = self
                                .options
                                .pose
                                .as_ref()
                                .and_then(|pose| pose.matrices.get(&p))
                        {
                            self.matrices[i] = *matrix;
                        }
                    }
                    self.reg[op - 1] += 1;
                }
                _ => {}
            }
        }
    }
    fn set_part(&mut self, command: usize) {
        if self.options.models.is_empty() {
            return;
        }
        self.part = None;
        let list = self.game.display.models.borrow();
        let Some(&(_, _, ptr, weapon)) = list
            .iter()
            .find(|&&(a, b, _, _)| command > a && command <= b)
        else {
            return;
        };
        let g = self.game;
        for &model in &self.options.models {
            let Some(actor) = g.actor_ptr(model.slot) else {
                continue;
            };
            let body = actor + field::Actor_model;
            let matches = if weapon {
                [field::Actor_equipment, field::Actor_otherEquipment]
                    .iter()
                    .any(|&off| g.i32(actor + off) + field::ActorEquipment_model == ptr)
            } else {
                body == ptr
            };
            if matches {
                self.part = Some(Part {
                    base: interpolation::bone_base(g, body),
                    weapon,
                    model,
                });
                return;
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
    fn prepare_primitive(&mut self, fmt: u32) -> (Mat4, Mat4) {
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
            self.selected = self
                .textures
                .entry(key)
                .or_insert_with(|| {
                    let mut cache = self.game.textures.borrow_mut();
                    let entry = cache.entry(key, self.mem);
                    let original = std::cell::OnceCell::new();
                    let decode = || original.get_or_init(|| key.image(self.mem));
                    let id = entry.id.get_or_insert_with(|| {
                        image_id(decode().size.map(|v| v as u16), &decode().rgba)
                    });
                    if let Some(out) = &mut self.export {
                        out.insert(id.clone(), Arc::new(decode().clone()));
                    }
                    self.replacements.and_then(|map| map.resolve(id, &decode))
                })
                .clone();
        } else {
            self.selected = None;
        }
        let projection = Mat4::from_cols_array(&self.matrices[10]);
        let world = Mat4::from_cols_array(&self.matrices[8]);
        let clip = self
            .options
            .camera
            .unwrap_or_else(|| projection * Mat4::from_cols_array(&self.matrices[9]))
            * world;
        self.model_clip = clip;
        let screen = fmt & 0x800000 != 0;
        self.active_levels = if (self.batches.is_some()
            || (!screen && (self.options.upscale > 1 || self.options.mipmaps)))
            && self.reg[0x1e] != 0
            && self.tex.base != 0
            && self.tex.width <= 512
            && self.tex.height <= 512
        {
            let tex = Texture {
                clamp: 0,
                ..self.tex
            };
            let levels = self.pyramids.entry((tex, screen)).or_insert_with(|| {
                self.game.textures.borrow_mut().pyramid(
                    tex,
                    self.mem,
                    self.selected.as_ref(),
                    if screen {
                        (1, false)
                    } else {
                        (self.options.upscale, self.options.mipmaps)
                    },
                )
            });
            Some(levels.clone())
        } else {
            None
        };
        (clip, world)
    }
    fn primitive(&mut self, mode: u32, n: usize) {
        if n == 0 || n > self.budget {
            return;
        }
        self.budget -= n;
        let fmt = self.reg[0x12];
        let (clip, world) = self.prepare_primitive(fmt);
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
        let mut movement = Vec3::ZERO;
        if kind != 0 {
            for i in 0..=((fmt >> 14) & 7) as usize {
                let w = component(self.mem, &mut p, kind, false, false);
                if w != 0.0 {
                    if let Some(part) = self.part {
                        movement += part.model.offset(self.bones[i]) * w;
                    }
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
        let local;
        let mut fog = 0.;
        if !screen {
            if kind != 0 {
                pos = skin * pos;
                dir = skin.transform_vector3(dir);
            }
            if let Some(part) = self.part {
                if part.weapon {
                    pos += part.model.offsets[2].extend(0.);
                } else {
                    pos += movement.extend(0.);
                }
            }
            local = pos.truncate();
            pos = *clip * pos;
            if self.options.shading
                && normal != 0
                && let Some((direction, diffuse, ambient)) = self.options.light
            {
                let strength = world
                    .transform_vector3(dir)
                    .normalize_or_zero()
                    .dot(direction)
                    .max(0.);
                color *= (Vec3::splat(ambient) + diffuse * strength).extend(1.);
            } else if self.options.shading && self.reg[0x17] != 0 && normal != 0 {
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
            fog = self.fog(pos.w);
        } else {
            local = pos.truncate();
            pos.x *= self.scale.x;
            pos.y *= self.scale.y;
        }
        (
            Vertex {
                local,
                normal: dir.normalize_or_zero(),
                position: pos,
                uv,
                color,
                fog,
            },
            p.next_multiple_of(4) - start,
        )
    }
    fn fog(&self, depth: f32) -> f32 {
        if self.options.fog && self.reg[0x1f] != 0 && self.reg[0xce] != 0 {
            (1. - (self.float(0xcd) - depth / self.options.distance) * self.float(0xce))
                .clamp(0., 1.)
        } else {
            0.
        }
    }
    fn float(&self, op: usize) -> f32 {
        f32::from_bits(self.reg[op] << 8)
    }
    // The footer sprites use adjacent confirm/back tiles. Some translations
    // reversed the two symbols in the atlas, even within one language. Read
    // the opaque center of the Cross from the original disc, then address the
    // chosen tile in either the original texture or its replacement.
    fn prompt_offset(&self, a: Vertex, b: Vertex, cross: bool) -> f32 {
        if a.local.y != 240.
            || b.local.y != 272.
            || b.local.x - a.local.x != 32.
            || b.uv - a.uv != Vec2::splat(32.)
        {
            return 0.;
        }
        let base = match a.uv.y as i32 {
            0 | 128 | 144 => 0.,
            288 => 128.,
            _ => return 0.,
        };
        if a.uv.x != base && a.uv.x != base + 32. {
            return 0.;
        }
        let filled = |x| {
            self.tex
                .sample(self.mem, Vec2::new(x, a.uv.y + 16.), None)
                .w
                > 0.5
        };
        let first = filled(base + 16.);
        if first == cross || first == filled(base + 48.) {
            0.
        } else if a.uv.x == base {
            32.
        } else {
            -32.
        }
    }
    fn sprite(&mut self, mut a: Vertex, mut b: Vertex) {
        if let Some(cross) = self.options.cross_confirm {
            let offset = self.prompt_offset(a, b, cross);
            a.uv.x += offset;
            b.uv.x += offset;
        }
        let delta = b.position - a.position;
        if delta.x == 0. || delta.y == 0. {
            return;
        }
        if self.batches.is_some() {
            self.batch_sprite(a, b);
            return;
        }
        let lo = a.position.min(b.position);
        let hi = a.position.max(b.position);
        let step = (b.uv - a.uv) / delta.truncate().truncate();
        for y in lo.y.max(0.) as usize..(hi.y as usize).min(self.height) {
            let v = a.uv.y + (y as f32 + 0.5 - a.position.y) * step.y;
            for x in lo.x.max(0.) as usize..(hi.x as usize).min(self.width) {
                let u = a.uv.x + (x as f32 + 0.5 - a.position.x) * step.x;
                self.pixel(
                    y * self.width + x,
                    b.position.z,
                    Vec2::new(u, v),
                    b.color,
                    0.,
                );
            }
        }
    }
    fn project(&self, mut v: Vertex) -> Vertex {
        let p = v.position;
        let w = p.w.recip();
        let x = self.float(0x45) - self.reg[0x4c] as f32 / 16.;
        let y = self.float(0x46) - self.reg[0x4d] as f32 / 16.;
        v.position = Vec4::new(
            (x + p.x * w * self.float(0x42)) * self.scale.x,
            (y + p.y * w * self.float(0x43)) * self.scale.y,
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
        if self.batches.is_some() {
            if a.position == b.position {
                self.batch(&[a]);
            } else {
                self.batch(&[a, b]);
            }
            return;
        }
        let count = (a.position - b.position)
            .abs()
            .max_element()
            .clamp(1., 1024.) as usize;
        for i in 0..=count {
            let v = a.mix(b, i as f32 / count as f32);
            let p = v.position;
            if p.x >= 0. && p.y >= 0. && p.x < self.width as f32 && p.y < self.height as f32 {
                self.pixel(
                    p.y as usize * self.width + p.x as usize,
                    p.z,
                    v.uv,
                    v.color,
                    v.fog,
                );
            }
        }
    }
    fn triangle(&mut self, tri: [Vertex; 3], screen: bool) {
        if !screen
            && self.options.refinement > 0
            && self.part.is_some_and(|p| !p.weapon)
            && tri
                .iter()
                .all(|v| v.normal != Vec3::ZERO && v.position.w > 0.)
        {
            let [a, b, c] = tri;
            let midpoint = |a: Vertex, b: Vertex| {
                let mut q = a.mix(b, 0.5);
                let edge = b.local - a.local;
                let strength = if self.options.refinement == 1 {
                    0.055
                } else {
                    0.12
                };
                if a.normal.dot(b.normal) > 0.15 {
                    q.local +=
                        strength * (b.normal * b.normal.dot(edge) - a.normal * a.normal.dot(edge));
                    q.position = self.model_clip * q.local.extend(1.);
                }
                q
            };
            let (ab, bc, ca) = (midpoint(a, b), midpoint(b, c), midpoint(c, a));
            for sub in [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]] {
                self.clip_triangle(sub, false);
            }
        } else {
            self.clip_triangle(tri, screen);
        }
    }
    fn clip_triangle(&mut self, mut tri: [Vertex; 3], screen: bool) {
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
        if hi.x <= 0. || hi.y <= 0. || lo.x >= self.width as f32 || lo.y >= self.height as f32 {
            return;
        }
        let area = (q - p).perp_dot(r - p);
        if area.abs() < 0.0001 || (self.reg[0x1d] != 0 && (area > 0.) == (self.reg[0x9b] == 0)) {
            return;
        }
        if self.batches.is_some() {
            self.batch(&[a, b, c]);
            return;
        }
        let inv = area.recip();
        if self.options.mipmaps {
            let t = |v: Vertex| v.uv / v.position.w;
            let ds = t(b) - t(a);
            let dt = t(c) - t(a);
            self.footprint = [
                (ds * (r.y - p.y) - dt * (q.y - p.y)) * inv,
                (dt * (q.x - p.x) - ds * (r.x - p.x)) * inv,
            ];
        }
        for y in lo.y.max(0.) as usize..(hi.y.ceil() as usize).min(self.height) {
            for x in lo.x.max(0.) as usize..(hi.x.ceil() as usize).min(self.width) {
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
                    y * self.width + x,
                    z,
                    uv,
                    color,
                    a.fog * u + b.fog * v + c.fog * w,
                );
            }
        }
    }
    fn relief(&self) -> bool {
        self.options.bilinear
            && self.options.relief != 0
            && self.part.is_none()
            && self.reg[0x21] == 0
    }
    fn filtered(&self, mut uv: Vec2, index: usize) -> Vec4 {
        let s = &self.options;
        let tex = self.tex;
        let mut image = self.selected.as_deref();
        let mut count = 1;
        let mut axis = Vec2::ZERO;
        let mut close = true;
        if let Some(levels) = &self.active_levels {
            let [mut a, mut b] = self.footprint;
            if a.length_squared() < b.length_squared() {
                std::mem::swap(&mut a, &mut b);
            }
            let extent = a.length();
            close = extent <= 1.;
            if s.mipmaps && !close {
                count = ((extent / b.length().max(1.)).round() as u16)
                    .clamp(1, s.anisotropy.clamp(1, 16));
                axis = a / f32::from(count);
            }
            let scale = levels[0].size[0] as f32 / tex.width as f32;
            let level = if s.mipmaps {
                (extent * scale / f32::from(count)).log2().round() as usize
            } else {
                0
            };
            image = levels.get(level.min(levels.len() - 1));
        }
        let sample = |p: Vec2| tex.sample(self.mem, p, image);
        if !s.bilinear || s.magnification == 3 && close {
            return sample(uv);
        }
        let delta = image.map_or(Vec2::ONE, |img| {
            Vec2::new(
                tex.width as f32 / img.size[0] as f32,
                tex.height as f32 / img.size[1] as f32,
            )
        });
        let mut shade = 1.;
        if self.relief() {
            let height = |v: Vec2| sample(v).truncate().dot(Vec3::new(0.299, 0.587, 0.114));
            let h = height(uv);
            let gradient = Vec2::new(h - height(uv - Vec2::X), h - height(uv - Vec2::Y));
            let light = s.light.map_or(self.light, |l| l.0);
            shade += gradient.dot(light.truncate()) * s.relief_strength;
            if s.relief > 1 {
                let ray = Vec2::new(
                    (index % self.width) as f32 / self.width as f32,
                    (index / self.width) as f32 / self.height as f32,
                ) - 0.5;
                uv += ray * (h - 0.5) * s.relief_strength * 3.;
            }
        }
        let mut color = Vec4::ZERO;
        for i in 0..count {
            let q = uv + axis * (f32::from(i) - f32::from(count - 1) * 0.5) - delta * 0.5;
            let mut t = (q / delta).fract_gl();
            if close {
                if s.magnification == 1 {
                    t = ((t - 0.5) * 2. + 0.5).clamp(Vec2::ZERO, Vec2::ONE);
                } else if s.magnification == 2 {
                    t = t * t * (3. - 2. * t);
                }
            }
            color += sample(q).lerp(sample(q + Vec2::X * delta), t.x).lerp(
                sample(q + Vec2::Y * delta).lerp(sample(q + delta), t.x),
                t.y,
            );
        }
        color / f32::from(count) * Vec3::splat(shade).extend(1.)
    }
    fn pixel(&mut self, i: usize, z: f32, uv: Vec2, mut color: Vec4, fog: f32) {
        let r = &self.reg;
        if r[0x23] != 0 && (z > 1. || !compare(r[0xde], z, self.depth[i])) {
            return;
        }
        let screen = r[0x12] & 0x800000 != 0;
        if !screen && !self.options.textures {
            color.w = 1.;
        } else if let Some(levels) = self.material {
            let image = &levels[0];
            let [w, h] = image.size.map(|v| v as usize);
            let x = (uv.x.rem_euclid(1.) * w as f32) as usize % w;
            let y = (uv.y.rem_euclid(1.) * h as f32) as usize % h;
            color *= rgba(word(&image.rgba, (y * w + x) * 4));
            if color.w < 0.1 {
                return;
            }
        } else if r[0x1e] != 0 && self.tex.base != 0 {
            color *= if screen {
                self.tex.sample(self.mem, uv, self.selected.as_deref())
            } else {
                self.filtered(uv, i)
            };
        }
        if let Some(part) = self.part
            && !screen
        {
            let m = part.model;
            if part.weapon {
                let brightness = color.truncate().max_element();
                let metal = !m.metal_only || brightness - color.truncate().min_element() < 0.16;
                if metal {
                    let gloss = (uv.y * 0.2 + self.game.frame() as f32 * 0.05)
                        .sin()
                        .max(0.)
                        .powi(12);
                    color += (Vec3::splat(gloss * m.reflect * brightness)).extend(0.);
                    color = color.lerp(
                        (m.color * (brightness + 0.2)).extend(color.w),
                        m.coat.clamp(0., 1.),
                    );
                }
            } else if let Some(center) = m.wound {
                let d =
                    Vec2::new((i % self.width) as f32, (i / self.width) as f32) - center.truncate();
                let noise = (uv.x * 2.7 + uv.y * 1.7).sin() * 0.18;
                color = color.lerp(
                    m.color.extend(color.w),
                    (1. - d.length() / center.z + noise).clamp(0., 0.78),
                );
            }
        }
        if self.blood
            && let Some(tint) = self.options.blood_color
        {
            color = (tint * color.truncate().max_element()).extend(color.w);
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
        self.water[i] = self.surface;
        self.scenery[i] =
            self.part.is_none() && !screen && r[0x23] != 0 && r[0xe7] == 0 && r[0x21] == 0;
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
        let actor = g.i32(data::players);
        if actor == 0 {
            return;
        }
        let joints = g.i32(actor + field::Actor_model + field::ActorModel_joints);
        let world = Mat4::from_cols_array(&self.matrices[8]);
        let clip = self.options.camera.unwrap_or_else(|| {
            Mat4::from_cols_array(&self.matrices[10]) * Mat4::from_cols_array(&self.matrices[9])
        }) * world;
        self.model_clip = clip;
        let matrices: [_; 31] = std::array::from_fn(|i| {
            let bind = Mat4::from_cols_array(&model.mesh.inverse_bind[i]);
            let joint = crate::exchange::JOINTS[i] as i32;
            let matrix = self
                .options
                .pose
                .as_ref()
                .and_then(|pose| pose.imported.as_ref())
                .map_or_else(
                    || g.matrix(joints + 272 * joint + field::ModelJoint_transform),
                    |pose| pose[joint as usize],
                );
            matrix * bind
        });
        for tri in &model.mesh.triangles {
            let Some((id, original)) = model.textures.get(tri.texture) else {
                continue;
            };
            let tex = self
                .replacements
                .and_then(|art| art.imported(id))
                .unwrap_or(original);
            if tex[0].size.contains(&0) {
                continue;
            }
            self.material = Some(tex);
            let vertices = tri.vertices.map(|v| {
                let [a, b] = v.joints.map(|i| matrices[i as usize]);
                let m = a * v.weights[0] + b * v.weights[1];
                let mut p = m.transform_point3(v.position.into());
                if let Some(part) = self.part {
                    for (joint, weight) in v.joints.into_iter().zip(v.weights) {
                        p += part.model.offset(crate::exchange::JOINTS[joint as usize]) * weight;
                    }
                }
                let position = clip * p.extend(1.);
                let normal = world
                    .transform_vector3(m.transform_vector3(v.normal.into()))
                    .normalize_or_zero();
                let amount = normal.dot(self.light).max(0.);
                let color = if !self.options.shading {
                    Vec4::ONE
                } else if let Some((light, diffuse, ambient)) = self.options.light {
                    (Vec3::splat(ambient) + diffuse * normal.dot(light).max(0.)).extend(1.)
                } else {
                    (rgba(self.reg[0x5c]) + amount * rgba(0x7f7f7f))
                        .min(Vec4::ONE)
                        .with_w(1.)
                };
                let fog = if self.options.fog && self.reg[0x1f] != 0 && self.reg[0xce] != 0 {
                    (1. - (self.float(0xcd) - position.w / self.options.distance)
                        * self.float(0xce))
                    .clamp(0., 1.)
                } else {
                    0.
                };
                Vertex {
                    local: p,
                    normal: m.transform_vector3(v.normal.into()).normalize_or_zero(),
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

impl Model {
    fn offset(self, joint: usize) -> Vec3 {
        match joint {
            10 | 11 | 27 | 28 => self.offsets[0],
            1 | 2 | 20 | 21 | 24 => self.offsets[1],
            3..=9 | 12..=19 => self.offsets[3],
            _ => Vec3::ZERO,
        }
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
