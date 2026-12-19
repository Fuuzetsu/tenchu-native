use super::pixels::Image;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub use tenchu_assets::relief::GRADIENT_RANGE;

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rule {
    pub height: Option<String>,
    pub strength: f32,
    pub world_tile: Option<[f32; 2]>,
    pub uv_tile: bool,
    pub snow: Option<bool>,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            height: None,
            strength: 1.0,
            world_tile: None,
            uv_tile: false,
            snow: None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Surface {
    pub height: Option<Arc<Image>>,
    pub strength: f32,
    pub world_tile: Option<[f32; 2]>,
    pub uv_tile: bool,
    pub snow: Option<bool>,
}

pub fn mips(image: &Image, explicit: Option<&Image>, sizes: &[[u32; 2]]) -> Vec<Vec<u8>> {
    tenchu_assets::relief::mips(
        image.size,
        &image.rgba,
        explicit.map(|map| (map.size, map.rgba.as_slice())),
        sizes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_and_cutout_art_stay_flat_while_height_gradients_filter_with_distance() {
        let mut image = Image {
            size: [8, 8],
            rgba: [120, 90, 60, 255].repeat(64),
        };
        let sizes = [[8, 8], [4, 4], [2, 2], [1, 1]];
        assert!(
            mips(&image, None, &sizes)
                .iter()
                .flat_map(|m| m.chunks_exact(4))
                .all(|p| p == [128, 128, 128, 255])
        );
        let map = Image {
            size: [8, 8],
            rgba: (0..64)
                .flat_map(|i| [((i % 8) * 32) as u8, 0, 0, 255])
                .collect(),
        };
        let levels = mips(&image, Some(&map), &sizes);
        assert!(levels[0].chunks_exact(4).all(|p| p[0] > 128 && p[1] == 128));
        assert_eq!(&levels[3][..2], &[128, 128]);
        let upscaled = mips(&image, Some(&map), &[[128, 128]]);
        let original = levels[0][(3 * 8 + 3) * 4];
        let larger = upscaled[0][(56 * 128 + 56) * 4];
        assert!(original.abs_diff(larger) <= 1);
        image.rgba[3] = 0;
        assert!(mips(&image, Some(&map), &sizes).is_empty());
    }
}
