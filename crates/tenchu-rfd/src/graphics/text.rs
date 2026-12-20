//! Xbox HUD, menu and debug fonts. Fixed-point text carries fractional
//! advances between glyphs. Pixel text discards the fraction on each step.
use super::{
    packet::argb,
    queue::{Blend, Queue},
};
use crate::host::{Memory, op};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{Result, darkness::hud::Font};

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Text {
    pub(crate) page: u32,
    color: u32,
    default_color: u32,
    depth: u32,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            page: 0,
            color: 0,
            default_color: 0,
            depth: 0xfff030,
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Style {
    pub x: i32,
    pub y: i32,
    pub size: i32,
    pub color: u32,
}

fn step(size: i32) -> i32 {
    match size {
        1 => 32,
        2 => 8,
        3 => 12,
        4 => 10,
        5 => 24,
        6 => 20,
        7 => 9,
        8 => 13,
        9 => 14,
        _ => 16,
    }
}

fn wide_advance(size: i32) -> i32 {
    let width = match size {
        3 => 10.,
        5 => 20.,
        7 => 14.999999,
        9 => 16. * (5. / 6.),
        _ => step(size) as f32 * (5. / 6.),
    };
    (width * 16.) as i32 * 2
}

impl Text {
    fn glyph(
        &self,
        queue: &mut Queue,
        bounds: [f32; 4],
        depth: f32,
        [u, v, w, h]: [u32; 4],
    ) -> Result<()> {
        queue.blend = Blend::Translucent;
        queue.select(self.page + 12)?;
        queue.glyph(
            bounds,
            depth,
            argb(self.color),
            [
                u as f32 / 256.,
                v as f32 / 512.,
                (u + w - 1) as f32 / 256.,
                (v + h - 1) as f32 / 512.,
            ],
        );
        Ok(())
    }

    pub(crate) fn debug(
        &self,
        queue: &mut Queue,
        text: &[u8],
        [x, y, dimensions]: [u32; 3],
    ) -> Result<()> {
        let width = (dimensions & 0xffff) as i32;
        let height = (dimensions >> 16) as f32;
        let top = y as i32 as f32 + 8.;
        for (i, &byte) in text.iter().enumerate() {
            let index = if (32..=128).contains(&byte) {
                u32::from(byte - 32)
            } else {
                0
            };
            let left = (x as i32 + width * i as i32) as f32;
            self.glyph(
                queue,
                [left, top * 2., left + width as f32, (top + height) * 2.],
                1.,
                [index % 32 * 8, index / 32 * 16, 8, 16],
            )?;
        }
        Ok(())
    }

    pub(crate) fn narrow(
        &mut self,
        queue: &mut Queue,
        font: &Font,
        text: &[u8],
        style: Style,
        pixels: bool,
        japanese: bool,
    ) -> Result<()> {
        if !pixels && japanese && self.page == 1 {
            self.page = 0;
        }
        if text.is_empty() {
            return Ok(());
        }
        let widths = font
            .widths
            .get(self.page as usize)
            .ok_or("Invalid RFD text page")?;
        let scale = step(style.size);
        let advance =
            |index: usize| (i32::from(widths[index]) * scale) >> if pixels { 4 } else { 0 };
        let height = match style.size {
            8 => 16,
            9 if pixels => 16,
            _ => scale,
        };
        let shift = if pixels { 0 } else { 4 };
        let depth = if pixels {
            self.depth as f32 / 150994944.
        } else {
            5. / 9.
        };
        let left = style.x << shift;
        let mut x = left;
        let mut y = style.y << shift;
        for &byte in text {
            // The separator draws a blank after backing up by the width
            // of glyph 32, which need not equal the space at index zero.
            let (index, spacing) = match byte {
                b'|' => {
                    y += advance(1);
                    x = left - advance(32);
                    (0, 0)
                }
                0..=31 => (0, 32),
                32..=128 => (byte - 32, byte - 32),
                _ => (byte - 64, byte - 64),
            };
            let u = u32::from(index % 16) * 16;
            let v = u32::from(index / 16) * 32 + 128;
            let column = x >> shift;
            let top = (y >> shift) as f32 + 8.;
            self.glyph(
                queue,
                [
                    column as f32,
                    top * 2.,
                    (column + height) as f32,
                    (top + height as f32) * 2.,
                ],
                depth,
                [u, v, 16, 32],
            )?;
            x += advance(usize::from(spacing));
        }
        Ok(())
    }

    pub(crate) fn wide(
        &mut self,
        queue: &mut Queue,
        ram: &Memory<'_>,
        address: &mut u32,
        style: Style,
        japanese: bool,
    ) -> Result<u32> {
        if japanese {
            self.page = 1;
        }
        let mut result = if japanese { 0 } else { u32::MAX };
        let height = if (1..=6).contains(&style.size) {
            step(style.size)
        } else {
            16
        };
        let mut x = style.x << 4;
        let top = style.y as f32 + 8.;
        loop {
            let code = u32::from(ram.read::<u16>(*address)?);
            *address += 2;
            if code == 0xffff {
                return Ok(result);
            }
            if !japanese {
                continue;
            }
            result = 1;
            let (index, page, offset) = if code < 190 {
                (code, 17, 48)
            } else {
                (code - 190, 124, 0)
            };
            self.page = page;
            let column = x >> 4;
            self.glyph(
                queue,
                [
                    column as f32,
                    top * 2.,
                    (column + height * 2) as f32,
                    (top + height as f32) * 2.,
                ],
                5. / 9.,
                [index % 10 * 24, index / 10 * 24 + offset, 24, 24],
            )?;
            x += wide_advance(style.size);
        }
    }

    pub(crate) fn colored(
        &mut self,
        queue: &mut Queue,
        font: &Font,
        text: &[u8],
        style: Style,
        pixels: bool,
        japanese: bool,
    ) -> Result<()> {
        self.color = style.color;
        self.narrow(queue, font, text, style, pixels, japanese)?;
        self.color = self.default_color;
        Ok(())
    }

    pub(crate) fn request(
        &mut self,
        queue: &mut Queue,
        font: &Font,
        ram: &Memory<'_>,
        op: u32,
        [mut address, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        let japanese = c != 0;
        match op {
            op::TextReset => {
                self.default_color = 0x80808080;
                self.color = self.default_color;
                self.page = 0;
            }
            op::TextPage => self.page = address,
            op::TextColor => {
                self.color = address;
                return Ok(0);
            }
            op::TextDepth => self.depth = address,
            op::DebugText => self.debug(queue, &line(ram, address)?, [b, c, d])?,
            op::WideText => return self.wide(queue, ram, &mut address, ram.read(b)?, japanese),
            op::MessageLines | op::WideLines => {
                for (i, [x, y]) in font.rows.into_iter().enumerate() {
                    let style = Style {
                        x: i32::from(x),
                        y: i32::from(y),
                        size: if i < 2 { 0 } else { 3 },
                        color: self.color,
                    };
                    if op == op::MessageLines {
                        self.page = u32::from(i < 2);
                        let text = line(ram, address)?;
                        self.narrow(queue, font, &text, style, false, japanese)?;
                        address += text.len() as u32 + 1;
                    } else {
                        self.wide(queue, ram, &mut address, style, japanese)?;
                    }
                }
            }
            op::DrawText..=op::ColoredPixels => {
                let style: Style = ram.read(b)?;
                let colored = matches!(op, op::ColoredText | op::ColoredPixels);
                let pixels = matches!(op, op::PixelText | op::ColoredPixels);
                let text = line(ram, address)?;
                if colored {
                    self.colored(queue, font, &text, style, pixels, japanese)?;
                } else {
                    self.narrow(queue, font, &text, style, pixels, japanese)?;
                }
                if pixels {
                    return Ok(text.len() as u32);
                }
            }
            _ => return Err("Invalid RFD text command".into()),
        }
        Ok(1)
    }
}

// These strings contain byte indices into the Xbox font, including values
// above 127. Read whole spans to avoid a JS boundary crossing per byte.
pub(crate) fn line<'a>(ram: &'a Memory<'_>, address: u32) -> Result<std::borrow::Cow<'a, [u8]>> {
    use std::borrow::Cow;
    let mut size = 128;
    loop {
        let bytes = ram.bytes(address, size)?;
        if let Some(end) = bytes.iter().position(|&c| c == 0) {
            return Ok(match bytes {
                Cow::Borrowed(s) => Cow::Borrowed(&s[..end]),
                Cow::Owned(mut v) => {
                    v.truncate(end);
                    Cow::Owned(v)
                }
            });
        }
        size *= 2;
    }
}
