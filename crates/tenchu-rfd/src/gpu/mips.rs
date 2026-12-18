//! Filter cutout textures in premultiplied space, then return to the straight
//! alpha expected by the game's fixed-function texture combiners.
pub(super) fn reduce(pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = ((width / 2).max(1), (height / 2).max(1));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_texels_do_not_bleed_and_thin_mips_keep_the_last_pixel() {
        let line = [255, 0, 0, 0, 0, 255, 0, 255, 0, 0, 255, 255];
        assert_eq!(reduce(&line, 3, 1), [0, 128, 128, 170]);
        assert_eq!(reduce(&line, 1, 3), [0, 128, 128, 170]);
    }
}
