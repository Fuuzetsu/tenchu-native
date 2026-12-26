// GIF packed A+D packets. Register layouts follow PS2SDK gs_gp.h.
use crate::cache::{self, Slots};
use glam::Vec2;
use tenchu_assets::{Result, model::Texture, texture::Vram};
use tenchu_console::{
    HEIGHT, WIDTH,
    render::{self, Surface, Triangle},
};
use tenchu_core::game::Game;

unsafe extern "C" {
    fn ps2_back() -> u32;
    fn ps2_packet(commands: *const Quad, count: usize);
    fn ps2_upload(data: *const u8, block: u32, size: u32, format: u32);
    fn ps2_present();
}

// Two 512x448 RGBA buffers followed by a Z24 buffer. Each consumes
// 112 8 KiB pages. The remaining 1408 KiB holds 18 indexed textures,
// one direct-colour texture and 128 palettes.
const Z: u64 = 224 | 1 << 24;
const PAGES: u32 = 336 * 32;
const DIRECT: u32 = PAGES + 18 * 256;
const PALETTES: u32 = DIRECT + 512;
const _: () = assert!(PALETTES + 128 * 4 == 4 * 1024 * 1024 / 256);
const ORIGIN: u64 = 2048 * 16;
const PRIM: u64 = 0x00;
const RGBAQ: u64 = 0x01;
const ST: u64 = 0x02;
const XYZ2: u64 = 0x05;
const TEX0: u64 = 0x06;
const ALPHA: u64 = 0x42;
const TEST: u64 = 0x47;
const ZBUF: u64 = 0x4e;

#[repr(C, align(16))]
struct Quad(u64, u64);

#[derive(Default)]
pub struct Graphics {
    commands: Vec<Quad>,
    translucent: Vec<Triangle>,
    revision: Option<u64>,
    source: usize,
    pages: Slots<18, (usize, u16)>,
    palettes: Slots<128, (usize, u16)>,
    direct: Option<(usize, u16)>,
    staging: Box<crate::page::Page>,
    texture: Option<Texture>,
    blend: u8,
}

fn xy(p: Vec2) -> u64 {
    let x = p.x * (512.0 * 16.0 / WIDTH as f32);
    let y = p.y * (448.0 * 16.0 / HEIGHT as f32);
    u64::from((x + ORIGIN as f32) as u16) | (u64::from((y + ORIGIN as f32) as u16) << 16)
}

fn xyz(p: Vec2, q: f32) -> u64 {
    // World vertices carry reciprocal depth, sprites carry HUD draw order.
    let z = if q >= 1.0 {
        0xff0000 + (q * 128.0) as u32
    } else {
        ((q * 1_500_000_000.0) as u32).min(0xfeffff)
    };
    xy(p) | (u64::from(z) << 32)
}

fn color([r, g, b]: [u8; 3], q: f32) -> u64 {
    u64::from(u32::from_le_bytes([r, g, b, 128])) | u64::from(q.to_bits()) << 32
}

impl Graphics {
    pub fn invalidate(&mut self) {
        self.revision = None;
    }

    pub fn draw(&mut self, game: &Game) -> Result<()> {
        let revision = game.mission.vram.revision;
        if self.revision != Some(revision) {
            self.pages.clear();
            self.palettes.clear();
            self.direct = None;
        }
        render::draw(self, game)?;
        self.present();

        // The next game update applies these VRAM copies before drawing.
        // A missed copy, a glyph upload, or any other revision change
        // still invalidates the whole cache at the start of draw.
        let moves = &game.effects.texture_moves;
        for movement in moves {
            self.pages.discard(|(_, page)| cache::page(movement, page));
            self.palettes
                .discard(|(_, palette)| cache::palette(movement, palette));
            if self
                .direct
                .is_some_and(|(_, page)| cache::page(movement, page))
            {
                self.direct = None;
            }
        }
        self.revision = Some(revision.wrapping_add(moves.len() as u64));
        Ok(())
    }

    pub fn present(&mut self) {
        self.reg(0x61, 0); // FINISH
        self.flush();
        unsafe { ps2_present() };
    }

    fn reg(&mut self, register: u64, value: u64) {
        if self.commands.len() >= 2048 {
            self.flush();
        }
        if self.commands.is_empty() {
            self.commands.push(Quad(0, 0));
        }
        self.commands.push(Quad(value, register));
    }

    fn flush(&mut self) {
        if self.commands.is_empty() {
            return;
        }
        self.commands[0] = Quad((self.commands.len() - 1) as u64 | 0x8000 | 1 << 60, 0x0e);
        unsafe { ps2_packet(self.commands.as_ptr(), self.commands.len()) };
        self.commands.clear();
    }

    fn palette(&mut self, palette: u16, vram: &Vram) -> u32 {
        let (slot, present) = self.palettes.lookup((self.source, palette));
        let block = PALETTES + slot * 4;
        if present {
            return block;
        }
        self.flush();
        let row = usize::from((palette >> 6) & 511) * 1024;
        let start = usize::from(palette & 63) * 16;
        #[repr(align(64))]
        struct Clut([u32; 256]);
        let mut table = Clut([0; 256]);
        for i in 0..256 {
            let w = vram.words[row + ((start + i) & 1023)];
            if w == 0 {
                continue;
            }
            let [r, g, b, _] = tenchu_assets::texture::rgba8(w);
            // CSM1 exchanges index bits 3 and 4. PABE uses the high
            // alpha bit to distinguish blended and opaque PS1 texels.
            let index = (i & !24) | ((i & 8) << 1) | ((i & 16) >> 1);
            table.0[index] = u32::from_le_bytes([r, g, b, if w & 0x8000 == 0 { 64 } else { 128 }]);
        }
        unsafe { ps2_upload(table.0.as_ptr().cast(), block, 16, 0) };
        block
    }

    fn page(&mut self, page: u16, vram: &Vram) -> u32 {
        let mode = page >> 7;
        let block = if mode >= 2 {
            if self.direct == Some((self.source, page)) {
                return DIRECT;
            }
            self.direct = Some((self.source, page));
            DIRECT
        } else {
            let (slot, present) = self.pages.lookup((self.source, page));
            let block = PAGES + slot * 256;
            if present {
                return block;
            }
            block
        };
        self.flush();
        let data = self.staging.load(page, vram);
        unsafe {
            ps2_upload(
                data.as_ptr().cast(),
                block,
                256,
                if mode >= 2 { 2 } else { 0x13 },
            )
        };
        block
    }

    fn bind(&mut self, texture: Texture, vram: &Vram) {
        // The immutable level, item, character and HUD banks in Tenchu 2
        // can use the same PS1 addresses for entirely different textures.
        // A mission owns both its banks and this cache for their lifetime.
        if cfg!(feature = "tenchu2") && self.source != vram.words.as_ptr() as usize {
            self.source = vram.words.as_ptr() as usize;
            self.texture = None;
        }
        if Some(texture) == self.texture {
            return;
        }
        let page = texture.page & 0x19f;
        let block = self.page(page, vram);
        let format = if page >> 7 >= 2 {
            2 << 20
        } else {
            let palette = self.palette(texture.palette, vram);
            (0x13 << 20) | (u64::from(palette) << 37) | (1 << 61)
        };
        self.reg(
            TEX0,
            u64::from(block) | 4 << 14 | format | 8 << 26 | 8 << 30 | 1 << 34,
        );
        self.texture = Some(texture);
    }

    fn primitive(&mut self, kind: u64, blend: u8) {
        if self.blend != blend {
            if blend != 0 {
                let (a, b, fix) = match blend {
                    2 => (0, 2, 128),
                    3 => (2, 0, 128),
                    4 => (0, 2, 32),
                    _ => (0, 1, 64),
                };
                self.reg(ALPHA, a | b << 2 | 2 << 4 | 1 << 6 | fix << 32);
            }
            self.reg(ZBUF, Z | (u64::from(blend != 0) << 32));
            self.blend = blend;
        }
        self.reg(PRIM, kind | u64::from(blend != 0) << 6);
    }
}

impl Surface for Graphics {
    fn translucent(&mut self) -> &mut Vec<Triangle> {
        &mut self.translucent
    }

    fn clear(&mut self) {
        self.commands.clear();
        self.texture = None;
        self.blend = 0;
        self.reg(0x4c, u64::from(unsafe { ps2_back() }) | 8 << 16);
        self.reg(ZBUF, Z);
        self.reg(0x18, ORIGIN | ORIGIN << 32);
        self.reg(0x40, 511 << 16 | 447 << 48);
        self.reg(0x1a, 1); // PRMODECONT
        self.reg(0x46, 1); // COLCLAMP
        self.reg(0x49, 1); // PABE
        self.reg(0x3b, 64 | 1 << 15 | 128 << 32); // TEXA
        self.reg(TEST, 1 << 16 | 1 << 17);
        self.reg(PRIM, 6);
        self.reg(RGBAQ, color([0; 3], 1.0));
        self.reg(XYZ2, xy(Vec2::ZERO));
        self.reg(XYZ2, xy(Vec2::new(WIDTH as f32, HEIGHT as f32)));
        self.reg(TEST, 1 | 6 << 1 | 1 << 16 | 2 << 17);
    }

    fn triangle(&mut self, triangle: Triangle, vram: &Vram) {
        if let Some(texture) = triangle.texture {
            self.bind(texture, vram);
        }
        self.primitive(
            3 | 1 << 3 | u64::from(triangle.texture.is_some()) << 4,
            triangle.blend,
        );
        for v in triangle.vertices {
            let q = v.position.z;
            if triangle.texture.is_some() {
                let st = v.uv * (1.0 / 256.0);
                self.reg(
                    ST,
                    u64::from(st.x.to_bits()) | u64::from(st.y.to_bits()) << 32,
                );
            }
            self.reg(RGBAQ, color(v.color.to_array().map(|c| c as u8), q));
            self.reg(XYZ2, xyz(v.position.truncate(), q));
        }
    }

    fn line(&mut self, points: [Vec2; 2], z: f32, rgb: [u8; 3], mode: u8) {
        self.primitive(1, mode);
        self.reg(RGBAQ, color(rgb, 1.0));
        for p in points {
            self.reg(XYZ2, xyz(p, z));
        }
    }

    fn band(&mut self, top: usize, bottom: usize, rgb: [u8; 3], mode: u8) {
        self.primitive(6, mode);
        self.reg(ZBUF, Z | 1 << 32);
        self.reg(RGBAQ, color(rgb, 1.0));
        self.reg(XYZ2, xyz(Vec2::new(0.0, top as f32), 258.0));
        self.reg(XYZ2, xyz(Vec2::new(WIDTH as f32, bottom as f32), 258.0));
        if mode == 0 {
            self.reg(ZBUF, Z);
        }
    }
}
