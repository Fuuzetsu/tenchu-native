use crate::{Result, slice, u16_le, u32_le};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Image {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

pub fn stage(data: &[u8]) -> Result<Image> {
    let header = slice(data, 0, 0x480)?;
    let width = 1usize
        .checked_shl(u32::from(header[0x43e]))
        .ok_or("Invalid stage texture width")?;
    let height = 1usize
        .checked_shl(u32::from(header[0x43f]))
        .ok_or("Invalid stage texture height")?;
    if width > 2048 || height > 2048 {
        return Err("Excessive stage texture dimensions".into());
    }
    let start = u32_le(header, 0x438)? as usize;
    if start < 0x480 {
        return Err("Stage texture pixels overlap its palette".into());
    }
    let pixels = slice(data, start, width * height)?;
    let mut rgba = Vec::with_capacity(width * height * 4);
    for &pixel in pixels {
        let index = usize::from(pixel);
        let index = (index & !24) | ((index & 8) << 1) | ((index & 16) >> 1);
        rgba.extend_from_slice(&header[index * 4..index * 4 + 3]);
        rgba.push(header[index * 4 + 3].saturating_mul(2));
    }
    Ok(Image {
        size: [width as u32, height as u32],
        rgba,
    })
}

pub fn decode(data: &[u8]) -> Result<Image> {
    if slice(data, 0, 4)? != b"K2Tx" {
        return Err("Invalid K2Tx texture".into());
    }
    let pixels = u32_le(data, 4)? as usize;
    let palette = u32_le(data, 8)? as usize;
    let end = u32_le(data, 12)? as usize;
    let [width, height] = [u16_le(data, 16)?, u16_le(data, 18)?].map(usize::from);
    if width == 0 || height == 0 || width > 2048 || height > 2048 {
        return Err("Invalid K2Tx dimensions".into());
    }
    let data = slice(data, 0, end)?;
    let count = width * height;
    if pixels.checked_add(count) != Some(palette) || palette + 1024 > end {
        return Err("Unsupported K2Tx palette layout".into());
    }
    let swizzled = u16_le(data, 28)? == 2;
    if swizzled && (!width.is_multiple_of(16) || !height.is_multiple_of(16)) {
        return Err("Invalid swizzled K2Tx dimensions".into());
    }
    let mut rgba = Vec::with_capacity(count * 4);
    for y in 0..height {
        for x in 0..width {
            let address = if swizzled {
                (y & !15) * width
                    + (x & !15) * 2
                    + ((((y & !3) >> 1) + (y & 1)) & 7) * width * 2
                    + ((x + (((y + 2) >> 2) & 1) * 4) & 7) * 4
                    + ((y >> 1) & 1)
                    + ((x >> 2) & 2)
            } else {
                y * width + x
            };
            if address >= count {
                return Err("Invalid K2Tx swizzle".into());
            }
            let index = usize::from(data[pixels + address]);
            let index = (index & !24) | ((index & 8) << 1) | ((index & 16) >> 1);
            let color = slice(data, palette + index * 4, 4)?;
            rgba.extend_from_slice(&color[..3]);
            rgba.push(color[3].saturating_mul(2));
        }
    }
    Ok(Image {
        size: [width as u32, height as u32],
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_order_alpha_and_pixel_bounds() {
        let mut bytes = vec![0; 0x20 + 256 + 1024];
        bytes[..4].copy_from_slice(b"K2Tx");
        for (at, value) in [(4, 0x20u32), (8, 0x120), (12, 0x520)] {
            bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[16..18].copy_from_slice(&16u16.to_le_bytes());
        bytes[18..20].copy_from_slice(&16u16.to_le_bytes());
        bytes[28..30].copy_from_slice(&2u16.to_le_bytes());
        // First two texels in PSMT8 memory, using the swapped CLUT banks.
        bytes[0x20] = 8;
        bytes[0x24] = 16;
        bytes[0x120 + 16 * 4..0x120 + 17 * 4].copy_from_slice(&[1, 2, 3, 0x80]);
        bytes[0x120 + 8 * 4..0x120 + 9 * 4].copy_from_slice(&[4, 5, 6, 32]);
        let image = decode(&bytes).unwrap();
        assert_eq!(&image.rgba[..8], &[1, 2, 3, 255, 4, 5, 6, 64]);
        for length in [0, 4, 16, 31, 0x120, bytes.len() - 1] {
            assert!(decode(&bytes[..length]).is_err());
        }
        bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode(&bytes).is_err());
    }
}
