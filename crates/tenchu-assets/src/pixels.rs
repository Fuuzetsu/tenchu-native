use sha2::{Digest, Sha256};

pub fn image_id(size: [u16; 2], pixels: &[u8]) -> String {
    let mut hash = Sha256::new();
    for value in size {
        hash.update(value.to_le_bytes());
    }
    hash.update(pixels);
    format!("{:x}", hash.finalize())[..32].to_owned()
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Image {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

pub struct Mip {
    pub size: [u32; 2],
    pub classes: [Vec<u8>; 2],
}

impl Image {
    pub fn upscale(&self, scale: u16) -> Self {
        let (size, rgba) = crate::texture::reconstruct(self.size, &self.rgba, scale);
        Self {
            size,
            rgba: rgba.into_owned(),
        }
    }

    pub fn mips(&self) -> Vec<Mip> {
        let mut levels = vec![Mip {
            size: self.size,
            classes: std::array::from_fn(|class| {
                self.rgba
                    .chunks_exact(4)
                    .flat_map(|pixel| {
                        if pixel[3] > 0 && usize::from(pixel[3] < 192) == class {
                            [pixel[0], pixel[1], pixel[2], 255]
                        } else {
                            [0; 4]
                        }
                    })
                    .collect()
            }),
        }];
        while levels.last().unwrap().size != [1, 1] {
            let previous = levels.last().unwrap();
            let size = previous.size.map(|n| (n / 2).max(1));
            let classes = previous
                .classes
                .each_ref()
                .map(|pixels| downsample(pixels, previous.size, size));
            levels.push(Mip { size, classes });
        }
        levels
    }
}

/// Build one level of a straight-alpha texture. Cutouts use premultiplied
/// color during reduction to avoid halos around transparent texels.
/// Keep RGB independent for materials that write color at zero alpha.
pub fn reduce_mip(pixels: &[u8], [width, height]: [u32; 2], alpha_weighted: bool) -> Vec<u8> {
    let (w, h) = ((width / 2).max(1), (height / 2).max(1));
    if !alpha_weighted {
        return downsample(pixels, [width, height], [w, h]);
    }
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut rgb = [0; 3];
            let mut alpha = 0;
            let mut count = 0;
            for sy in y * height / h..(y + 1) * height / h {
                for sx in x * width / w..(x + 1) * width / w {
                    let i = ((sy * width + sx) * 4) as usize;
                    let a = u32::from(pixels[i + 3]);
                    for c in 0..3 {
                        rgb[c] += u32::from(pixels[i + c]) * a;
                    }
                    alpha += a;
                    count += 1;
                }
            }
            out.extend(rgb.map(|v| ((v + alpha / 2) / alpha.max(1)) as u8));
            out.push(((alpha + count / 2) / count) as u8);
        }
    }
    out
}

fn downsample(pixels: &[u8], from: [u32; 2], size: [u32; 2]) -> Vec<u8> {
    let scale = [from[0] / size[0], from[1] / size[1]];
    if (0..2).all(|axis| from[axis].is_multiple_of(size[axis])) {
        let [sx, sy] = scale;
        let count = (sx * sy) as u16;
        let mut out = Vec::with_capacity((size[0] * size[1] * 4) as usize);
        for y in 0..size[1] {
            for x in 0..size[0] {
                let mut sum = [0u16; 4];
                for py in y * sy..(y + 1) * sy {
                    for px in x * sx..(x + 1) * sx {
                        let at = ((py * from[0] + px) * 4) as usize;
                        for channel in 0..4 {
                            sum[channel] += u16::from(pixels[at + channel]);
                        }
                    }
                }
                out.extend(sum.map(|n| ((n + count / 2) / count) as u8));
            }
        }
        return out;
    }
    area_filter(pixels, from, size)
}

fn area_filter(pixels: &[u8], from: [u32; 2], size: [u32; 2]) -> Vec<u8> {
    let scale = [
        from[0] as f32 / size[0] as f32,
        from[1] as f32 / size[1] as f32,
    ];
    let mut out = Vec::with_capacity((size[0] * size[1] * 4) as usize);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let mut sum = [0.0f32; 4];
            let low = [x as f32 * scale[0], y as f32 * scale[1]];
            let high = [(x + 1) as f32 * scale[0], (y + 1) as f32 * scale[1]];
            for py in low[1].floor() as u32..(high[1].ceil() as u32).min(from[1]) {
                let dy = high[1].min((py + 1) as f32) - low[1].max(py as f32);
                for px in low[0].floor() as u32..(high[0].ceil() as u32).min(from[0]) {
                    let dx = high[0].min((px + 1) as f32) - low[0].max(px as f32);
                    let at = ((py * from[0] + px) * 4) as usize;
                    for channel in 0..4 {
                        sum[channel] += f32::from(pixels[at + channel]) * dx * dy;
                    }
                }
            }
            out.extend(sum.map(|n| (n / (scale[0] * scale[1])).round() as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_texels_do_not_bleed_and_thin_mips_keep_the_last_pixel() {
        let line = [255, 0, 0, 0, 0, 255, 0, 255, 0, 0, 255, 255];
        for size in [[3, 1], [1, 3]] {
            assert_eq!(reduce_mip(&line, size, true), [0, 128, 128, 170]);
            assert_eq!(reduce_mip(&line, size, false), [85, 85, 85, 170]);
        }
    }

    #[test]
    fn direct_mip_reduction_preserves_area_coverage_and_rounding() {
        for from in [
            [1, 16],
            [32, 1],
            [4, 4],
            [3, 3],
            [7, 9],
            [128, 64],
            [255, 128],
        ] {
            let pixels: Vec<_> = (0..from[0] * from[1] * 4)
                .map(|i| (i * 2137 % 256) as u8)
                .collect();
            let size = from.map(|n| (n / 2).max(1));
            assert_eq!(
                downsample(&pixels, from, size),
                area_filter(&pixels, from, size)
            );
        }
    }

    #[test]
    fn mipmaps_keep_coverage_and_blend_classes_separate() {
        let image = Image {
            size: [2, 2],
            rgba: vec![255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 0, 0, 0, 255],
        };
        let levels = image.mips();
        assert_eq!(levels[1].classes[0], [64, 0, 0, 128]);
        assert_eq!(levels[1].classes[1], [0, 64, 0, 64]);
        let odd = Image {
            size: [3, 1],
            rgba: [255, 0, 0, 255].repeat(3),
        };
        assert_eq!(odd.mips().last().unwrap().classes[0], [255, 0, 0, 255]);
        let odd = Image {
            size: [3, 1],
            rgba: vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255],
        };
        assert_eq!(odd.mips().last().unwrap().classes[0], [85, 85, 85, 255]);
    }
}
