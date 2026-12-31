//! Portable draw records for Kurenai menus and in-game overlays.
use crate::{Result, darkness, pixels::Image, slice, u16_le, u32_le};

/// Color-only primitives do not select a texture.
pub const SOLID: usize = usize::MAX;

/// The GTEX upload table and resident GS pages both have low numbered
/// entries. Reserve a disjoint range for quads selecting an upload slot.
pub const RELOADED: usize = 4096;
pub const TECHNIQUE: [usize; 2] = [RELOADED + 6, RELOADED + 202];
pub const RANBU: [usize; 2] = [7, RELOADED + 203];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Blend {
    #[default]
    Opaque,
    Alpha,
    Add,
    Subtract,
    Custom(u64),
    AlphaTest(u8),
    /// resultStrDisplay writes an alpha-only box and strip, then tests
    /// the destination high bit on each score sprite.
    ResultMask,
    ResultText,
    /// Alpha-blended sprites with GS Z testing and writes enabled.
    DepthAlpha(u16),
}

impl Blend {
    /// GS TEST with ATST=GREATER compares before converting 0x80 to
    /// full opacity. Threshold 128 must reject even saturated texels.
    pub fn cutoff(self) -> f32 {
        match self {
            Self::AlphaTest(value) => (2. * f32::from(value) + 1.) / 255.,
            Self::ResultText => Self::AlphaTest(0).cutoff(), // GEQUAL 1
            Self::DepthAlpha(_) => 2. / 255.,                // GEQUAL 1 after modulation
            _ => 0.,
        }
    }

    pub const fn register(self) -> Option<u64> {
        match self {
            Self::Opaque | Self::AlphaTest(_) => None,
            Self::Alpha | Self::ResultText | Self::DepthAlpha(_) => Some(0x44),
            Self::ResultMask => Some(0x4a),
            Self::Add => Some(0x48),
            Self::Subtract => Some(0x42),
            Self::Custom(value) => Some(value),
        }
    }
}

/// Triangle strip in top-left, top-right, bottom-left, bottom-right order.
/// Coordinates use the 512 by 224 framebuffer and texture pixels. The
/// neutral modulation value for each channel is 128.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Quad {
    pub page: usize,
    pub xy: [[f32; 2]; 4],
    pub uv: [[f32; 2]; 4],
    pub color: [[u8; 4]; 4],
    pub blend: Blend,
    /// Menu draw state is supplied when building the frame. Persisted
    /// gameplay sprites always use repeating, fixed UV coordinates.
    #[serde(skip)]
    pub clamp: bool,
    #[serde(skip)]
    pub reciprocal_w: Option<[f32; 4]>,
    /// Disc glyph or lettering, even if this page also holds illustration.
    pub glyph: bool,
}

impl Quad {
    pub fn glyph(mut self) -> Self {
        self.glyph = true;
        self
    }

    /// Slots 100 and higher retain the direct numbering used by prompts.
    pub fn slot(&self) -> Option<i32> {
        match self.page {
            SOLID | 0..100 => None,
            RELOADED.. => Some((self.page - RELOADED) as i32),
            page => Some(page as i32),
        }
    }

    /// Both rectangles use left, top, right, bottom endpoints.
    pub fn rect(page: usize, xy: [f32; 4], uv: [f32; 4], color: [u8; 4], blend: Blend) -> Self {
        let corners = |[l, t, r, b]: [f32; 4]| [[l, t], [r, t], [l, b], [r, b]];
        Self {
            page,
            xy: corners(xy),
            uv: corners(uv),
            color: [color; 4],
            blend,
            glyph: false,
            clamp: false,
            reciprocal_w: None,
        }
    }
}

// Font pages use one 16-entry palette, with the left pixel in the low
// nibble. The GS uploads pages 34 and 35 into separate nibble lanes.
fn font_image(data: &[u8]) -> Result<Image> {
    let end = u32_le(data, 12)? as usize;
    let data = slice(data, 0, end)?;
    let size = [u32::from(u16_le(data, 16)?), u32::from(u16_le(data, 18)?)];
    if !data.starts_with(b"K2Tx") || size != [256, 512] || u16_le(data, 28)? & 2 != 0 {
        return Err("Unsupported Kurenai 4-bit font layout".into());
    }
    let packed = slice(data, u32_le(data, 4)? as usize, 256 * 512 / 2)?;
    let palette = slice(data, u32_le(data, 8)? as usize, 16 * 4)?;
    let mut rgba = Vec::with_capacity(256 * 512 * 4);
    for &pair in packed {
        for index in [pair & 15, pair >> 4] {
            let i = usize::from(index) * 4;
            rgba.extend_from_slice(&palette[i..i + 3]);
            rgba.push(palette[i + 3].saturating_mul(2));
        }
    }
    Ok(Image { size, rgba })
}

/// Decode an indexed K2Tx record and apply the matching SceneAlphaMode.
/// Image represents full GS opacity (0x80) by 255.
pub fn texture(data: &[u8], alpha: u32) -> Result<Image> {
    let mut image = match u16_le(data, 26)? {
        4 => font_image(data)?,
        5 => darkness::texture::ps2(data)?,
        _ => return Err("Unsupported Kurenai scene texture format".into()),
    };
    if alpha != 3 {
        for pixel in image.rgba.chunks_exact_mut(4) {
            let total = u16::from(pixel[0]) + u16::from(pixel[1]) + u16::from(pixel[2]);
            match alpha {
                1 | 2 => {
                    pixel[3] = ((total / 3) as u8).saturating_mul(2);
                    if alpha == 2 {
                        pixel[..3].fill(0);
                    }
                }
                4 => pixel[3] = (total.min(128) as u8).saturating_mul(2),
                _ if total == 0 => pixel[3] = 0,
                _ => (),
            }
        }
    }
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_tints_after_integer_averaging_and_saturates_summed_alpha() {
        let mut data = vec![0; 0x422];
        data[..4].copy_from_slice(b"K2Tx");
        for (at, value) in [(4, 0x20u32), (8, 0x22), (12, 0x422)] {
            data[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        data[16] = 2;
        data[18] = 1;
        data[26] = 5;
        data[33] = 1;
        data[37] = 128;
        data[38..42].copy_from_slice(&[17, 29, 88, 5]);
        assert_eq!(
            texture(&data, 0).unwrap().rgba,
            [0, 0, 0, 0, 17, 29, 88, 10]
        );
        assert_eq!(
            texture(&data, 1).unwrap().rgba,
            [0, 0, 0, 0, 17, 29, 88, 88]
        );
        assert_eq!(texture(&data, 2).unwrap().rgba, [0, 0, 0, 0, 0, 0, 0, 88]);
        assert_eq!(
            texture(&data, 3).unwrap().rgba,
            [0, 0, 0, 255, 17, 29, 88, 10]
        );
        assert_eq!(
            texture(&data, 4).unwrap().rgba,
            [0, 0, 0, 0, 17, 29, 88, 255]
        );
    }
}
