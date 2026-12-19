use crate::{Result, slice, u16_le, u32_le};

/// The first matching basename selects one of the HUD draw queue slots.
pub fn slot_names(exe: &[u8]) -> Result<Vec<String>> {
    let start = super::data_offset(0x454ee8)?;
    (0..266)
        .map(|id| {
            let pointer = u32_le(exe, start + 4 * id)?;
            let bytes = super::xbox_address(exe, pointer as usize, 44)?;
            if !bytes.contains(&0) {
                return Err(format!("Invalid RFD draw queue name {id}"));
            }
            Ok(crate::text(bytes)?.to_ascii_lowercase())
        })
        .collect()
}

pub use crate::pixels::Image;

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

fn rgb(value: u16) -> [u8; 4] {
    let r = (value >> 11) as u8;
    let g = ((value >> 5) & 63) as u8;
    let b = (value & 31) as u8;
    [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2, 255]
}

fn mix(a: u8, b: u8, i: u16, n: u16) -> u8 {
    ((u16::from(a) * (n - i) + u16::from(b) * i) / n) as u8
}

/// Walk the verified disc's texture archive one image at a time, including
/// different groups that use the same basename.
pub fn for_each_dds(
    disc: &crate::disc::Disc<impl crate::ReadAt>,
    mut visit: impl FnMut(&str, Image) -> Result<()>,
) -> Result<()> {
    let archive = super::archive::Archive::open(disc, "MEDIA/T.CON")?;
    for member in &archive.files {
        let bytes = archive.prefix(disc, member, member.size as usize)?;
        let image = dds(&bytes).map_err(|e| format!("{} — {e}", member.name))?;
        visit(&member.name, image)?;
    }
    Ok(())
}

pub fn dds(data: &[u8]) -> Result<Image> {
    let header = slice(data, 0, 128)?;
    let height = u32_le(header, 12)?;
    let width = u32_le(header, 16)?;
    if &header[..4] != b"DDS "
        || u32_le(header, 4)? != 124
        || !(4..=2048).contains(&width)
        || !(4..=2048).contains(&height)
        || !width.is_multiple_of(4)
        || !height.is_multiple_of(4)
    {
        return Err("Invalid RFD DDS texture".into());
    }
    let pixels = (width * height) as usize;
    if u32_le(header, 80)? == 0x41
        && u32_le(header, 88)? == 32
        && u32_le(header, 92)? == 0x00ff0000
        && u32_le(header, 96)? == 0x0000ff00
        && u32_le(header, 100)? == 0x000000ff
        && u32_le(header, 104)? == 0xff000000
    {
        let mut rgba = slice(data, 128, pixels * 4)?.to_vec();
        for pixel in rgba.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        return Ok(Image {
            size: [width, height],
            rgba,
        });
    }
    let bytes = match &header[84..88] {
        b"DXT1" => 8,
        b"DXT5" => 16,
        _ => return Err("Unsupported RFD texture compression".into()),
    };
    let blocks = slice(data, 128, pixels / 16 * bytes)?;
    let mut rgba = vec![0; pixels * 4];
    let stride = width as usize;
    for (index, block) in blocks.chunks_exact(bytes).enumerate() {
        let color = &block[bytes - 8..];
        let (a, b) = (u16_le(color, 0)?, u16_le(color, 2)?);
        let mut palette = [rgb(a), rgb(b), [0; 4], [0; 4]];
        if a > b || bytes == 16 {
            for i in [1, 2] {
                palette[i + 1] =
                    std::array::from_fn(|k| mix(palette[0][k], palette[1][k], i as u16, 3));
            }
        } else {
            palette[2] = std::array::from_fn(|k| mix(palette[0][k], palette[1][k], 1, 2));
        }
        let indices = u32_le(color, 4)?;
        let mut alpha = [block[0], block[1], 0, 0, 0, 0, 0, 255];
        let alpha_bits = u64::from_le_bytes(block[..8].try_into().unwrap()) >> 16;
        if bytes == 16 {
            let n = if block[0] > block[1] { 7 } else { 5 };
            for i in 1..n {
                alpha[usize::from(i) + 1] = mix(block[0], block[1], i, n);
            }
        }
        let origin = index * 4 % stride + index / (stride / 4) * 4 * stride;
        for i in 0..16 {
            let mut pixel = palette[((indices >> (i * 2)) & 3) as usize];
            if bytes == 16 {
                pixel[3] = alpha[((alpha_bits >> (i * 3)) & 7) as usize];
            }
            let dst = (origin + i / 4 * stride + i % 4) * 4;
            rgba[dst..dst + 4].copy_from_slice(&pixel);
        }
    }
    Ok(Image {
        size: [width, height],
        rgba,
    })
}

#[test]
fn dds_transparency_and_truncated_blocks() {
    let mut data = [0u8; 144];
    data[..4].copy_from_slice(b"DDS ");
    data[4] = 124;
    data[12] = 4;
    data[16] = 4;
    data[84..88].copy_from_slice(b"DXT1");
    data[130..136].fill(255);
    assert_eq!(dds(&data).unwrap().rgba, [0; 64]);
    assert!(dds(&data[..135]).is_err());
    data[84..88].copy_from_slice(b"DXT5");
    data[128..131].copy_from_slice(&[0, 255, 0b00111110]);
    data[136..138].copy_from_slice(&0xf800u16.to_le_bytes());
    assert_eq!(
        dds(&data).unwrap().rgba[..8],
        [255, 0, 0, 0, 255, 0, 0, 255]
    );
    assert!(dds(&data[..143]).is_err());
}

#[test]
fn dds_argb_channels_and_truncation() {
    let mut data = [0u8; 192];
    data[..4].copy_from_slice(b"DDS ");
    data[4] = 124;
    data[12] = 4;
    data[16] = 4;
    data[80] = 0x41;
    data[88] = 32;
    for index in [94, 97, 100, 107] {
        data[index] = 255;
    }
    data[128..132].copy_from_slice(&[1, 2, 3, 4]);
    assert_eq!(dds(&data).unwrap().rgba[..4], [3, 2, 1, 4]);
    assert!(dds(&data[..191]).is_err());
}

pub fn ps2(data: &[u8]) -> Result<Image> {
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
        let image = ps2(&bytes).unwrap();
        assert_eq!(&image.rgba[..8], &[1, 2, 3, 255, 4, 5, 6, 64]);
        for length in [0, 4, 16, 31, 0x120, bytes.len() - 1] {
            assert!(ps2(&bytes[..length]).is_err());
        }
        bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(ps2(&bytes).is_err());
    }
}
