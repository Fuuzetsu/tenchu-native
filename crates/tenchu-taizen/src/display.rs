#![allow(non_snake_case)]
use crate::Game;
use glam::Mat4;
use std::cell::Cell;

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Display {
    clear: Cell<u32>,
    depth: Cell<u32>,
    stencil: Cell<u32>,
    pub(crate) fog: Cell<(f32, f32, u32)>,
    pub(crate) light: Cell<glam::Vec3>,
    matrix: Cell<Mat4>,
    sprite: Cell<[i32; 4]>,
    pub(crate) cursor: Cell<i32>,
    #[serde(skip)]
    pub(crate) rejected: std::cell::RefCell<Vec<(i32, bool)>>,
    #[serde(skip)]
    pub(crate) models: std::cell::RefCell<Vec<(usize, usize, i32, bool)>>,
    #[serde(skip)]
    pub(crate) contacts: std::cell::RefCell<Vec<(u8, glam::Vec3)>>,
    #[serde(skip)]
    pub(crate) shadow: Cell<(usize, usize)>,
    pub(crate) water: Cell<(usize, usize)>,
    #[serde(skip)]
    pub(crate) blood: std::cell::RefCell<Vec<(usize, usize, usize)>>,
    start: Cell<i32>,
    end: Cell<i32>,
}
impl Game {
    pub(crate) fn sceGeEdramGetAddr(&self) -> i32 {
        0x1a00000
    }
    pub(crate) fn gumInitStacks(&self, _p: i32, _a: i32, _b: i32, _c: i32, _d: i32) {}
    pub(crate) fn gumLoadIdentity(&self) {
        self.display.matrix.set(Mat4::IDENTITY);
    }
    pub(crate) fn gumLookAt(&self, e: i32, f: i32, u: i32) {
        self.display
            .matrix
            .set(Mat4::look_at_rh(self.vec3(e), self.vec3(f), self.vec3(u)));
    }
    pub(crate) fn gumPerspective(&self, fov: f32, aspect: f32, near: f32, far: f32) {
        self.display
            .matrix
            .set(Mat4::perspective_rh_gl(fov, aspect, near, far));
    }
    pub(crate) fn gumStoreMatrix(&self, p: i32) {
        self.write_matrix(p, self.display.matrix.get());
    }
    pub(crate) fn gumMatrixMode(&self, _mode: i32) {}
    pub(crate) fn gumUpdateMatrix(&self) {}
    pub(crate) fn sceGuStart(&self, _mode: i32, base: i32, size: u32) {
        self.display.start.set(base);
        self.display.cursor.set(base);
        self.display.end.set(base + size as i32);
    }
    fn emit(&self, op: u32, param: u32) {
        let p = self.display.cursor.get();
        if p >= self.display.end.get() {
            return;
        }
        self.put_u32(p, (op << 24) | (param & 0xffffff));
        self.display.cursor.set(p + 4);
    }
    pub(crate) fn sceGuFinish(&self) -> i32 {
        self.emit(0x0b, 0);
        self.display.cursor.get() - self.display.start.get()
    }
}

// The menu and editor use the GU entry points. Write the same command
// stream that the map and actor renderers already build directly.
impl Game {
    fn address(&self, op: u32, address: u32) {
        self.emit(0x10, (address >> 8) & 0xf0000);
        self.emit(op, address);
    }
    pub(crate) fn sceGuCallList(&self, address: u32) {
        self.address(0x0a, address);
    }
    pub(crate) fn sceGuDrawArray(&self, prim: i32, fmt: i32, count: i32, idx: i32, v: i32) {
        self.sceGuDrawArrayN(prim, fmt, count, 1, idx, v);
    }
    pub(crate) fn sceGuDrawArrayN(
        &self,
        prim: i32,
        fmt: i32,
        count: i32,
        repeats: i32,
        idx: i32,
        v: i32,
    ) {
        self.emit(0x12, fmt as u32);
        if idx != 0 {
            self.address(2, idx as u32);
        }
        self.address(1, v as u32);
        for _ in 0..repeats {
            self.emit(4, ((prim as u32) << 16) | count as u32);
        }
    }
    pub(crate) fn sceGuSetMatrix(&self, mode: i32, p: i32) {
        let op = match mode {
            0 => 0x3e,
            1 => 0x3c,
            2 => 0x3a,
            _ => 0x40,
        };
        self.emit(op, 0);
        for i in 0..16 {
            if mode == 0 || i % 4 != 3 {
                self.emit(op + 1, self.u32(p + i * 4) >> 8);
            }
        }
    }
    fn enable(&self, id: i32, on: u32) {
        let ops = [
            0x22, 0x23, 0, 0x24, 0x21, 0x1d, 0x20, 0x1f, 0x1c, 0x1e, 0x17, 0x18, 0x19, 0x1a, 0x1b,
            0x25, 0x26, 0x27, 0x28,
        ];
        if let Some(&op) = ops.get(id as usize) {
            self.emit(op, on);
        }
    }
    pub(crate) fn sceGuEnable(&self, id: i32) {
        self.enable(id, 1);
    }
    pub(crate) fn sceGuDisable(&self, id: i32) {
        self.enable(id, 0);
    }
    pub(crate) fn sceGuTexImage(&self, _level: i32, w: i32, h: i32, stride: i32, p: i32) {
        self.emit(0xa0, p as u32);
        self.emit(0xa8, ((p as u32 >> 8) & 0xff0000) | stride as u32);
        self.emit(0xb8, w.max(1).ilog2() | (h.max(1).ilog2() << 8));
    }
    pub(crate) fn sceGuTexMode(&self, fmt: i32, _levels: i32, _reserved: i32, swizzle: i32) {
        self.emit(0xc2, swizzle as u32);
        self.emit(0xc3, fmt as u32);
    }
    pub(crate) fn sceGuClutLoad(&self, blocks: i32, p: i32) {
        self.emit(0xb0, p as u32);
        self.emit(0xb1, (p as u32 >> 8) & 0xff0000);
        self.emit(0xc4, blocks as u32);
    }
    pub(crate) fn sceGuClutMode(&self, fmt: i32, shift: i32, mask: i32, start: i32) {
        self.emit(
            0xc5,
            (fmt | (shift << 2) | (mask << 8) | (start << 16)) as u32,
        );
    }
    pub(crate) fn sceGuTexOffset(&self, u: f32, v: f32) {
        self.emit(0x4a, u.to_bits() >> 8);
        self.emit(0x4b, v.to_bits() >> 8);
    }
    pub(crate) fn sceGuTexWrap(&self, u: i32, v: i32) {
        self.emit(0xc7, (u | v << 8) as u32);
    }
    pub(crate) fn sceGuTexFilter(&self, min: i32, mag: i32) {
        self.emit(0xc6, (min | mag << 8) as u32);
    }
    pub(crate) fn sceGuTexFunc(&self, func: i32, alpha: i32) {
        self.emit(0xc9, (func | alpha << 8) as u32);
    }
    pub(crate) fn sceGuBlendFunc(&self, op: i32, src: i32, dst: i32, sc: u32, dc: u32) {
        self.emit(0xdf, (op << 8 | dst << 4 | src) as u32);
        self.emit(0xe0, sc);
        self.emit(0xe1, dc);
    }
    pub(crate) fn sceGuAlphaFunc(&self, op: i32, reference: u32, mask: u32) {
        self.emit(0xdb, op as u32 | reference << 8 | mask << 16);
    }
    pub(crate) fn sceGuDepthMask(&self, mask: i32) {
        self.emit(0xe7, mask as u32);
    }
    pub(crate) fn sceGuDepthFunc(&self, op: i32) {
        self.emit(0xde, op as u32);
    }
    pub(crate) fn sceGuFrontFace(&self, w: i32) {
        self.emit(0x9b, w as u32);
    }
    pub(crate) fn sceGuMaterial(&self, components: i32, color: u32) {
        if components & 1 != 0 {
            self.emit(0x55, color);
            self.emit(0x58, color >> 24);
        }
        if components & 2 != 0 {
            self.emit(0x56, color);
        }
        if components & 4 != 0 {
            self.emit(0x57, color);
        }
    }
    pub(crate) fn sceGuColor(&self, color: u32) {
        self.sceGuMaterial(1, color);
    }
    pub(crate) fn sceGuAmbient(&self, color: u32) {
        self.emit(0x5c, color);
        self.emit(0x5d, color >> 24);
    }
    pub(crate) fn sceGuShadeModel(&self, mode: i32) {
        self.emit(0x50, mode as u32);
    }
    pub(crate) fn sceGuLight(&self, i: i32, kind: i32, component: i32, p: i32) {
        if i == 0 {
            self.display.light.set(self.vec3(p).normalize_or_zero());
        }
        self.emit(0x5f + i as u32, ((kind << 8) | component) as u32);
        for k in 0..3 {
            self.emit((0x63 + i * 3 + k) as u32, self.u32(p + k * 4) >> 8);
        }
    }
    pub(crate) fn sceGuLightColor(&self, i: i32, component: i32, color: u32) {
        self.emit(0x8f + i as u32 * 3 + component.trailing_zeros(), color);
    }
    pub(crate) fn sceGuSpriteMode(&self, w: i32, h: i32, sw: i32, sh: i32) {
        self.display.sprite.set([w, h, sw, sh]);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sceGuDrawSprite(
        &self,
        x: i32,
        y: i32,
        z: i32,
        u: i32,
        v: i32,
        _mode: i32,
        _flags: i32,
    ) {
        let [du, dv, w, h] = self.display.sprite.get();
        let p = self.spriteVertices();
        for (i, (a, b, tx, ty)) in [
            (x, y, u, v + dv),
            (x + w, y, u, v),
            (x, y + h, u + du, v + dv),
            (x + w, y + h, u + du, v),
        ]
        .into_iter()
        .enumerate()
        {
            let q = p + i as i32 * 16;
            self.put_u16(q, tx as u16);
            self.put_u16(q + 2, ty as u16);
            self.put_u32(q + 4, self.u32(crate::data::fontColor));
            self.put_i16(q + 8, a as i16);
            self.put_i16(q + 10, b as i16);
            self.put_i16(q + 12, z as i16);
        }
        self.drawSpriteQuad();
    }
}

// GU setup specifies the same fixed frame buffers and depth range on every
// launch. The software backend owns these surfaces and completes synchronously.
impl Game {
    pub(crate) fn sceGuDrawBuffer(&self, _format: i32, _base: i32, _stride: i32) {}
    pub(crate) fn sceGuDispBuffer(&self, _width: i32, _height: i32, _base: i32, _stride: i32) {}
    pub(crate) fn sceGuDepthBuffer(&self, _base: i32, _stride: i32) {}
    pub(crate) fn sceGuDepthRange(&self, _near: i32, _far: i32) {}
    pub(crate) fn sceGuSync(&self, _mode: i32, _what: i32) -> i32 {
        0
    }
    pub(crate) fn sceGuColorFunc(&self, op: i32, reference: u32, mask: u32) {
        self.emit(0xd8, op as u32);
        self.emit(0xd9, reference);
        self.emit(0xda, mask);
    }
    pub(crate) fn sceGuLogicalOp(&self, op: i32) {
        self.emit(0xe6, op as u32);
    }
    pub(crate) fn sceGuOffset(&self, x: i32, y: i32) {
        self.emit(0x4c, (x << 4) as u32);
        self.emit(0x4d, (y << 4) as u32);
    }
    pub(crate) fn sceGuScissor(&self, x: i32, y: i32, x2: i32, y2: i32) {
        self.emit(0xd4, (x | y << 10) as u32);
        self.emit(0xd5, ((x2 - 1) | (y2 - 1) << 10) as u32);
    }
    pub(crate) fn sceGuStencilFunc(&self, op: i32, reference: u32, mask: u32) {
        self.emit(0xdc, op as u32 | reference << 8 | mask << 16);
    }
    pub(crate) fn sceGuStencilOp(&self, fail: i32, zfail: i32, pass: i32) {
        self.emit(0xdd, (fail | zfail << 8 | pass << 16) as u32);
    }
    pub(crate) fn sceGuViewport(&self, x: i32, y: i32, w: i32, h: i32) {
        for (op, value) in [(0x42, w / 2), (0x43, -h / 2), (0x45, x), (0x46, y)] {
            self.emit(op, (value as f32).to_bits() >> 8);
        }
    }
    pub(crate) fn sceGuClearColor(&self, color: u32) {
        self.display.clear.set(color);
    }
    pub(crate) fn sceGuClearDepth(&self, depth: u32) {
        self.display.depth.set(depth);
    }
    pub(crate) fn sceGuClearStencil(&self, stencil: u32) {
        self.display.stencil.set(stencil);
    }
    pub(crate) fn sceGuClear(&self, mask: i32) {
        // The game only clears entire buffers. Encode a clear as a single
        // command with its values instead of allocating temporary sprites.
        self.emit(3, mask as u32);
        self.emit(0, self.display.clear.get());
        self.emit(
            0,
            self.display.depth.get() | (self.display.stencil.get() << 16),
        );
    }
}
