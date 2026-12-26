use super::{HEIGHT, Surface, WIDTH};
use glam::{Vec2, Vec3};
use tenchu_assets::{model::Texture, texture::Vram};

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub position: Vec3,
    pub uv: Vec2,
    pub color: Vec3,
}

impl Vertex {
    pub fn lerp(self, end: Self, t: f32) -> Self {
        Self {
            position: self.position.lerp(end.position, t),
            uv: self.uv.lerp(end.uv, t),
            color: self.color.lerp(end.color, t),
        }
    }

    fn step(self, end: Self, distance: f32) -> Self {
        let factor = distance.recip();
        Self {
            position: (end.position - self.position) * factor,
            uv: (end.uv - self.uv) * factor,
            color: (end.color - self.color) * factor,
        }
    }

    fn advance(&mut self, step: Self, count: f32) {
        self.position += step.position * count;
        self.uv += step.uv * count;
        self.color += step.color * count;
    }
}

#[derive(Clone, Copy)]
pub struct Triangle {
    pub vertices: [Vertex; 3],
    pub texture: Option<Texture>,
    pub blend: u8,
}

pub struct Frame {
    pub pixels: Vec<u32>,
    depth: Vec<f32>,
    translucent: Vec<Triangle>,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            depth: vec![0.; WIDTH * HEIGHT],
            ..Self::menu()
        }
    }
}

impl Frame {
    // The PS2 uses the software framebuffer only for launcher screens.
    pub fn menu() -> Self {
        Self {
            pixels: vec![0; WIDTH * HEIGHT],
            depth: Vec::new(),
            translucent: Vec::new(),
        }
    }
}

fn blend(old: u32, rgb: [u8; 3], mode: u8) -> u32 {
    let [r, g, b, _] = old.to_le_bytes();
    let [r, g, b] = match mode {
        0 => rgb,
        _ => std::array::from_fn(|i| {
            let a = [r, g, b][i];
            let b = rgb[i];
            match mode {
                2 => a.saturating_add(b),
                3 => a.saturating_sub(b),
                4 => a.saturating_add(b / 4),
                _ => (a & b) + ((a ^ b) >> 1),
            }
        }),
    };
    u32::from_le_bytes([r, g, b, 255])
}

impl Frame {
    pub fn draw(&mut self, game: &tenchu_core::game::Game) -> tenchu_assets::Result<()> {
        super::draw(self, game)
    }
}

impl Surface for Frame {
    fn clear(&mut self) {
        self.pixels.fill(0xff000000);
        self.depth.clear();
        self.depth.resize(WIDTH * HEIGHT, 0.0);
    }

    fn translucent(&mut self) -> &mut Vec<Triangle> {
        &mut self.translucent
    }

    fn band(&mut self, top: usize, bottom: usize, rgb: [u8; 3], mode: u8) {
        for p in &mut self.pixels[top * WIDTH..bottom * WIDTH] {
            *p = blend(*p, rgb, mode);
        }
    }

    fn line(&mut self, [a, b]: [Vec2; 2], z: f32, color: [u8; 3], mode: u8) {
        let d = b - a;
        let n = d.abs().max_element().max(1.0) as i32;
        let delta = d / n as f32;
        for i in 0..=n {
            let p = (a + delta * i as f32).round().as_ivec2();
            if (p.x as usize) < WIDTH && (p.y as usize) < HEIGHT {
                let at = p.y as usize * WIDTH + p.x as usize;
                if z >= self.depth[at] {
                    self.pixels[at] = blend(self.pixels[at], color, mode);
                }
            }
        }
    }

    // Pixel centres, top and left edges inclusive. Depth stores 1/z and the
    // texture coordinates are u/z, v/z until a fragment passes the depth test.
    fn triangle(&mut self, mut triangle: Triangle, vram: &Vram) {
        let [a, b, c] = &mut triangle.vertices;
        if a.position.y > b.position.y {
            std::mem::swap(a, b);
        }
        if b.position.y > c.position.y {
            std::mem::swap(b, c);
        }
        if a.position.y > b.position.y {
            std::mem::swap(a, b);
        }
        let [a, b, c] = triangle.vertices;
        let row = |v: Vertex| (v.position.y - 0.5).ceil().clamp(0.0, HEIGHT as f32) as usize;
        if row(a) == row(c) {
            return;
        }
        let long = a.step(c, c.position.y - a.position.y);
        for (from, to) in [(a, b), (b, c)] {
            let rows = row(from)..row(to);
            if rows.is_empty() {
                continue;
            }
            let short = from.step(to, to.position.y - from.position.y);
            let mut left = a;
            let mut right = from;
            let y = rows.start as f32 + 0.5;
            left.advance(long, y - a.position.y);
            right.advance(short, y - from.position.y);
            for y in rows {
                let (start, end) = if left.position.x <= right.position.x {
                    (left, right)
                } else {
                    (right, left)
                };
                let col = |x: f32| (x - 0.5).ceil().clamp(0.0, WIDTH as f32) as usize;
                let x0 = col(start.position.x);
                let x1 = col(end.position.x);
                if x1 > x0 {
                    let step = start.step(end, end.position.x - start.position.x);
                    let mut v = start;
                    v.advance(step, x0 as f32 + 0.5 - start.position.x);
                    let range = y * WIDTH + x0..y * WIDTH + x1;
                    let pixels = &mut self.pixels[range.clone()];
                    for (pixel, depth) in pixels.iter_mut().zip(&mut self.depth[range]) {
                        if v.position.z >= *depth {
                            let mut mode = triangle.blend;
                            let mut rgb = v.color;
                            let mut draw = true;
                            if let Some(tex) = triangle.texture {
                                let uv = v.uv * v.position.z.recip();
                                let word =
                                    vram.texel(tex.page, tex.palette, [uv.x as u16, uv.y as u16]);
                                draw = word != 0;
                                if word & 0x8000 == 0 {
                                    mode = 0;
                                }
                                rgb *= Vec3::new(
                                    (word & 31) as f32,
                                    ((word >> 5) & 31) as f32,
                                    ((word >> 10) & 31) as f32,
                                ) * (255.0 / (31.0 * 128.0));
                            }
                            if draw {
                                *pixel = blend(*pixel, rgb.to_array().map(|t| t as u8), mode);
                                if mode == 0 {
                                    *depth = v.position.z;
                                }
                            }
                        }
                        v.advance(step, 1.0);
                    }
                }
                left.advance(long, 1.0);
                right.advance(short, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_edges_and_texture_holes_leave_the_background_intact() {
        let mut frame = Frame::default();
        let mut vram = Vram::default();
        vram.words[0] = 31;
        vram.words[2] = 31;
        let draw = |frame: &mut Frame, texture: Option<Texture>, z| {
            let vertices = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE].map(|uv| Vertex {
                position: (uv * 2.0 + Vec2::splat(0.5)).extend(z),
                uv: uv * (2.0 * z),
                color: Vec3::splat(128.0),
            });
            for triangle in [[0, 1, 2], [1, 3, 2]] {
                frame.triangle(
                    Triangle {
                        vertices: triangle.map(|i| vertices[i]),
                        texture,
                        blend: 0,
                    },
                    &vram,
                );
            }
        };
        draw(
            &mut frame,
            Some(Texture {
                page: 256,
                palette: 0,
            }),
            1.0,
        );
        draw(&mut frame, None, 0.5);
        assert_eq!(&frame.pixels[..3], &[0xff0000ff, 0xff808080, 0]);
        assert_eq!(frame.pixels[WIDTH], 0xff808080);
        assert_eq!(frame.pixels[2 * WIDTH], 0);
    }
}
