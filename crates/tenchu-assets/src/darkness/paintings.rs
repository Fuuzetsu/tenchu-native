//! Disc-guided detail for individual Return from Darkness textures.
use super::artwork::valid_id;
use crate::{Result, pixels::Image};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    pub grid: u8,
    pub strength: u8,
    /// Square cells in row-major order.
    pub textures: Vec<String>,
}

struct Painting {
    side: usize,
    strength: u8,
    rgb: Vec<[u8; 3]>,
}

#[derive(Default)]
pub struct Paintings(BTreeMap<String, Painting>);

impl Paintings {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn build(
        sheets: BTreeMap<String, Sheet>,
        mut read: impl FnMut(&str) -> Result<Image>,
        occupied: impl Fn(&str) -> bool,
    ) -> Result<Self> {
        let mut paintings = Self::default();
        let mut remaining = 48 * 1024 * 1024usize;
        if sheets.len() > 64 {
            return Err("Too many RFD painting sheets".into());
        }
        for (path, sheet) in sheets {
            let grid = usize::from(sheet.grid);
            if !(1..=8).contains(&grid)
                || !(1..=100).contains(&sheet.strength)
                || sheet.textures.len() != grid * grid
            {
                return Err(format!("Invalid RFD painting grid or strength in {path}"));
            }
            // Decode one sheet at a time. Only keep the RGB cells, never
            // precompose a catalog's worth of disc images or mip chains.
            let image = read(&path)?;
            let [w, h] = image.size.map(|n| n as usize);
            if w != h || !(grid * 32..=2048).contains(&w) || image.rgba.len() != w * h * 4 {
                return Err(format!("Invalid RFD painting dimensions in {path}"));
            }
            remaining = remaining
                .checked_sub(w * h)
                .ok_or("RFD paintings exceed 48 megapixels")?;
            let side = w / grid;
            for (i, id) in sheet.textures.into_iter().enumerate() {
                if !valid_id(&id) || occupied(&id) || paintings.0.contains_key(&id) {
                    return Err(format!("Invalid or repeated RFD painting {id} in {path}"));
                }
                let x = (i % grid) * w / grid;
                let y = (i / grid) * h / grid;
                let mut rgb = Vec::with_capacity(side * side);
                for row in y..y + side {
                    let start = (row * w + x) * 4;
                    rgb.extend(
                        image.rgba[start..start + side * 4]
                            .chunks_exact(4)
                            .map(|p| [p[0], p[1], p[2]]),
                    );
                }
                paintings.0.insert(
                    id,
                    Painting {
                        side,
                        strength: sheet.strength,
                        rgb,
                    },
                );
            }
        }
        Ok(paintings)
    }

    pub fn detail(&self, id: &str, size: [u32; 2], pixels: &[u8]) -> Option<Image> {
        let painting = self.0.get(id)?;
        let [w, h] = size.map(|v| v as usize);
        if !(1..=65535).contains(&w)
            || !(1..=65535).contains(&h)
            || w.checked_mul(h)?.checked_mul(4)? != pixels.len()
        {
            return None;
        }
        Some(painting.project(w, h, pixels))
    }
}

impl Painting {
    // The material sampler adds a signed RGB offset to the filtered disc
    // texture. Anchor the lower frequencies to the original pixels so a
    // shifted feature cannot paint over a neighbouring UV island.
    fn project(&self, w: usize, h: usize, original: &[u8]) -> Image {
        let side = self.side;
        let mut rgba = vec![128; side * side * 4];
        let source = |p, extent| ((p * 2 + 1) * extent) / (side * 2);
        for y in 2..side - 2 {
            let row = source(y, h) * w;
            for x in 2..side - 2 {
                let i = y * side + x;
                let offset = (row + source(x, w)) * 4;
                let disc = &original[offset..offset + 4];
                if disc[3] == 0 {
                    continue;
                }
                let p = self.rgb[i];
                let near = [i - 2, i + 2, i - 2 * side, i + 2 * side].map(|index| self.rgb[index]);
                let smooth: [i32; 3] = std::array::from_fn(|c| {
                    (near.iter().map(|q| i32::from(q[c])).sum::<i32>() + 4 * i32::from(p[c]) + 4)
                        / 8
                });
                let difference = std::array::from_fn::<_, 3, _>(|c| smooth[c] - i32::from(disc[c]));
                let distance = (0..3)
                    .map(|c| {
                        difference[c]
                            .abs()
                            .max((i32::from(p[c]) - i32::from(disc[c])).abs())
                    })
                    .max()
                    .unwrap();
                let confidence = (64 - distance).clamp(0, 44);
                let gain = 170 - i32::from(disc[1]).min(96);
                let strength = i32::from(self.strength) * confidence * gain;
                for c in 0..3 {
                    let fine = i32::from(p[c]) - smooth[c];
                    let delta = (fine * 2 + difference[c]) * strength / (44 * 100 * 100);
                    rgba[i * 4 + c] = (128 + delta.clamp(-52, 52)) as u8;
                }
            }
        }
        Image {
            size: [side as u32; 2],
            rgba,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> BTreeMap<String, Sheet> {
        BTreeMap::from([(
            "cast.png".to_owned(),
            Sheet {
                grid: 2,
                strength: 100,
                textures: ["a", "b", "c", "d"].map(|s| s.repeat(32)).into(),
            },
        )])
    }

    #[test]
    fn odd_sheets_isolate_cells_and_filter_mismatched_features() {
        let rgb = [
            [84, 78, 64, 255],
            [60, 80, 98, 255],
            [70, 60, 60, 255],
            [248, 10, 155, 255],
        ];
        let paintings = Paintings::build(
            sheet(),
            |_| {
                let mut rgba = Vec::new();
                for y in 0..65 {
                    for x in 0..65 {
                        rgba.extend(rgb[(y / 32).min(1) * 2 + (x / 32).min(1)]);
                    }
                }
                Ok(Image {
                    size: [65; 2],
                    rgba,
                })
            },
            |_| false,
        )
        .unwrap();
        let disc = [70, 70, 70, 255, 70, 70, 70, 0];
        let sample = |id: &str, x: usize| {
            let tile = paintings.detail(&id.repeat(32), [2, 1], &disc).unwrap();
            let i = (16 * 32 + x) * 4;
            <[u8; 3]>::try_from(&tile.rgba[i..i + 3]).unwrap()
        };
        assert_eq!(sample("a", 10), [142, 136, 122]);
        // A larger blue difference should be attenuated without losing its hue.
        let [r, g, b] = sample("b", 10);
        assert!(r < 128 && g > 128 && g < b && b < 156);
        assert_eq!(sample("c", 10), [128, 118, 118]);
        assert_eq!(sample("d", 10), [128; 3]);
        assert_eq!(sample("a", 22), [128; 3]);
        assert_eq!(sample("b", 0), [128; 3]);
        assert!(paintings.detail(&"a".repeat(32), [2, 2], &disc).is_none());
        assert!(paintings.detail(&"f".repeat(32), [2, 1], &disc).is_none());
    }

    #[test]
    fn rejects_missing_cells_and_overlapping_assignments() {
        let image = |_: &str| {
            Ok(Image {
                size: [64; 2],
                rgba: vec![0; 64 * 64 * 4],
            })
        };
        let mut sheets = sheet();
        let rule = sheets.get_mut("cast.png").unwrap();
        rule.textures.pop();
        assert!(Paintings::build(sheets, |_| unreachable!(), |_| false).is_err());
        assert!(Paintings::build(sheet(), image, |id| id.starts_with('c')).is_err());
        let mut sheets = sheet();
        sheets.get_mut("cast.png").unwrap().textures[2] = "d".repeat(32);
        assert!(Paintings::build(sheets, image, |_| false).is_err());
    }
}
