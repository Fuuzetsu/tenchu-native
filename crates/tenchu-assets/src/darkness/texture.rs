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

fn rgb(value: u16) -> [u8; 4] {
    let r = (value >> 11) as u8;
    let g = ((value >> 5) & 63) as u8;
    let b = (value & 31) as u8;
    [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2, 255]
}

fn mix(a: u8, b: u8, i: u16, n: u16) -> u8 {
    ((u16::from(a) * (n - i) + u16::from(b) * i) / n) as u8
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
    let bytes = match &header[84..88] {
        b"DXT1" => 8,
        b"DXT5" => 16,
        _ => return Err("Unsupported RFD texture compression".into()),
    };
    let pixels = (width * height) as usize;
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
