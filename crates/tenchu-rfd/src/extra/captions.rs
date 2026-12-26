//! Source subtitle glyphs remain localized, including the Japanese bitmap font.
//! This canvas contains text only; stage and character textures come from RFD.
use tenchu_assets::{
    Result,
    texture::{Vram, rgba8},
};
use tenchu_core::hud::Sprite;

pub(crate) struct Caption {
    pub bounds: [u16; 4],
    pub pixels: Vec<u8>,
}

fn bounds(sprite: &Sprite) -> [i32; 4] {
    let left = 160 + i32::from(sprite.xy[0]) - i32::from(sprite.origin[0]);
    let top = 120 + i32::from(sprite.xy[1]) - i32::from(sprite.origin[1]);
    [
        left,
        top,
        left + i32::from(sprite.image.size[0]),
        top + i32::from(sprite.image.size[1]),
    ]
}

pub(crate) fn compose(vram: &Vram, sprites: &[Sprite]) -> Result<Option<Caption>> {
    let mut area = [320, 240, 0, 0];
    for sprite in sprites {
        if sprite.rotation != 0 || sprite.scale != [4096; 2] || sprite.blend != 0 {
            return Err("Unsupported source subtitle transform".into());
        }
        let [left, top, right, bottom] = bounds(sprite);
        area[0] = area[0].min(left.clamp(0, 320));
        area[1] = area[1].min(top.clamp(0, 240));
        area[2] = area[2].max(right.clamp(0, 320));
        area[3] = area[3].max(bottom.clamp(0, 240));
    }
    let [left, top, right, bottom] = area;
    if left >= right || top >= bottom {
        return Ok(None);
    }
    let width = (right - left) as usize;
    let mut pixels = vec![0; width * (bottom - top) as usize * 4];
    for sprite in sprites {
        let [x, y, end_x, end_y] = bounds(sprite);
        let image = sprite.image;
        for row in y.max(top)..end_y.min(bottom) {
            for column in x.max(left)..end_x.min(right) {
                let word = vram.texel(
                    image.page,
                    image.palette,
                    [
                        u16::from(image.uv[0]).wrapping_add((column - x) as u16),
                        u16::from(image.uv[1]).wrapping_add((row - y) as u16),
                    ],
                );
                if word == 0 {
                    continue;
                }
                let mut color = rgba8(word);
                for (value, tint) in color[..3].iter_mut().zip(sprite.color) {
                    *value = ((u16::from(*value) * u16::from(tint)) / 128).min(255) as u8;
                }
                // STP selects a blend class only when the primitive enables
                // blending. Subtitle sprites use opaque nonzero texels.
                color[3] = 255;
                let at = ((row - top) as usize * width + (column - left) as usize) * 4;
                pixels[at..at + 4].copy_from_slice(&color);
            }
        }
    }
    Ok(Some(Caption {
        bounds: area.map(|v| v as u16),
        pixels,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::texture::Image;

    #[test]
    fn cropped_caption_preserves_opaque_black_and_tinted_glyphs() -> Result<()> {
        let mut vram = Vram::default();
        vram.words[..4].copy_from_slice(&[0x8000, 0x7fff, 0, 31]);
        let mut sprite = Sprite::new(
            Image {
                page: 0x100,
                palette: 0,
                uv: [0; 2],
                size: [4, 1],
            },
            [-161, -120],
        );
        sprite.origin = [0; 2];
        sprite.color = [64, 128, 255];
        let caption = compose(&vram, &[sprite])?.unwrap();
        assert_eq!(caption.bounds, [0, 0, 3, 1]);
        assert_eq!(
            caption.pixels,
            [127, 255, 255, 255, 0, 0, 0, 0, 127, 0, 0, 255]
        );
        let mut black = Sprite::new(
            Image {
                page: 0x100,
                palette: 0,
                uv: [0; 2],
                size: [1, 1],
            },
            [0; 2],
        );
        black.origin = [0; 2];
        assert_eq!(compose(&vram, &[black])?.unwrap().pixels, [0, 0, 0, 255]);
        assert!(compose(&vram, &[])?.is_none());
        Ok(())
    }
}
