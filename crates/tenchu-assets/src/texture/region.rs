//! Original texture identities and UV regions shared by asset authoring and renderers.
use super::Vram;
use crate::model::Texture;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Region {
    pub page: u16,
    pub palette: u16,
    pub rect: [u16; 4],
}

impl Region {
    pub fn sprite(vram: &Vram, image: crate::texture::Image) -> Self {
        let [u, v] = image.uv.map(u16::from);
        Self::find(
            vram,
            Texture {
                page: image.page,
                palette: image.palette,
            },
            [
                u,
                v,
                u + image.size[0].saturating_sub(1),
                v + image.size[1].saturating_sub(1),
            ],
        )
    }

    pub fn scroll_offset(self, vram: &Vram) -> Option<[u16; 2]> {
        let image = crate::texture::Image {
            page: self.page,
            palette: self.palette,
            uv: [self.rect[0] as u8, self.rect[1] as u8],
            size: [self.rect[2], self.rect[3]],
        };
        vram.scrolling
            .iter()
            .find(|s| {
                s.image.page & 0x180 == image.page & 0x180
                    && s.image.word_rect() == image.word_rect()
            })
            .map(|s| s.offset)
    }

    pub fn original_pixels(self, vram: &Vram) -> Vec<u8> {
        let pixels = self.read_pixels(vram, true);
        let Some([dx, dy]) = self.scroll_offset(vram) else {
            return pixels;
        };
        let [_, _, width, height] = self.rect;
        let mut original = Vec::with_capacity(pixels.len());
        for y in 0..height {
            for x in 0..width {
                let at = (usize::from((y + height - dy) % height) * usize::from(width)
                    + usize::from((x + width - dx) % width))
                    * 4;
                original.extend_from_slice(&pixels[at..at + 4]);
            }
        }
        original
    }

    pub fn find(vram: &Vram, texture: Texture, bounds: [u16; 4]) -> Self {
        let page = texture.page & 0x19f;
        let palette = if page & 0x180 == 0x100 {
            0
        } else {
            texture.palette
        };
        let scale = 4 >> ((page >> 7) & 3);
        let origin = [i32::from(page & 15) * 64 * scale, i32::from(page & 16) * 16];
        let rect = vram
            .images
            .iter()
            .rev()
            .filter_map(|image| {
                if image.page & 0x180 != page & 0x180
                    || (page & 0x180 != 0x100 && image.palette != palette)
                {
                    return None;
                }
                let x =
                    i32::from(image.page & 15) * 64 * scale + i32::from(image.uv[0]) - origin[0];
                let y = i32::from(image.page & 16) * 16 + i32::from(image.uv[1]) - origin[1];
                let end = [x + i32::from(image.size[0]), y + i32::from(image.size[1])];
                let start = [x.max(0), y.max(0)];
                let end = end.map(|n| n.min(256));
                if start[0] > i32::from(bounds[0])
                    || start[1] > i32::from(bounds[1])
                    || end[0] < i32::from(bounds[2])
                    || end[1] < i32::from(bounds[3])
                    || end[0] <= i32::from(bounds[0])
                    || end[1] <= i32::from(bounds[1])
                {
                    return None;
                }
                Some([
                    start[0] as u16,
                    start[1] as u16,
                    (end[0] - start[0]) as u16,
                    (end[1] - start[1]) as u16,
                ])
            })
            .min_by_key(|rect| u32::from(rect[2]) * u32::from(rect[3]))
            .unwrap_or([
                bounds[0],
                bounds[1],
                bounds[2] - bounds[0] + 1,
                bounds[3] - bounds[1] + 1,
            ]);
        Self {
            page,
            palette,
            rect,
        }
    }

    pub fn pixels(self, vram: &Vram) -> Vec<u8> {
        self.read_pixels(vram, false)
    }

    fn read_pixels(self, vram: &Vram, authored: bool) -> Vec<u8> {
        let [x, y, width, height] = self.rect;
        let mut pixels = Vec::with_capacity(usize::from(width) * usize::from(height) * 4);
        for v in y..y + height {
            for u in x..x + width {
                let word = if authored {
                    vram.authored_texel(self.page, self.palette, [u, v])
                } else {
                    vram.texel(self.page, self.palette, [u, v])
                };
                pixels.extend(crate::texture::rgba8(word));
            }
        }
        pixels
    }
}

pub fn face_region(vram: &Vram, face: &crate::model::Face) -> Option<Region> {
    let (page, palette, bounds) = face_texture(face)?;
    Some(Region::find(vram, Texture { page, palette }, bounds))
}

pub type FaceTexture = (u16, u16, [u16; 4]);

pub fn face_texture(face: &crate::model::Face) -> Option<FaceTexture> {
    let texture = face.texture?;
    let mut bounds = [255, 255, 0, 0];
    for corner in &face.corners {
        for axis in 0..2 {
            bounds[axis] = bounds[axis].min(u16::from(corner.uv[axis]));
            bounds[axis + 2] = bounds[axis + 2].max(u16::from(corner.uv[axis]));
        }
    }
    Some((texture.page, texture.palette, bounds))
}
