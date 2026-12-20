//! Disc-guided detail for individual Return from Darkness textures.
use super::artwork::valid_id;
use crate::{Result, pixels::Image};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, LazyLock},
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    pub grid: u8,
    pub strength: u8,
    /// Square cells in row-major order, with null for unused space.
    pub textures: Vec<Option<String>>,
}

pub enum Source {
    Decoded(Image),
    Archived {
        size: [u32; 2],
        read: Box<dyn FnOnce() -> Result<Image> + Send + Sync>,
    },
}

type Pixels = Vec<[u8; 3]>;
type Atlas = LazyLock<Option<Pixels>, Box<dyn FnOnce() -> Option<Pixels> + Send + Sync>>;

fn rgb(image: Image) -> Pixels {
    image
        .rgba
        .chunks_exact(4)
        .map(|p| [p[0], p[1], p[2]])
        .collect()
}

struct Painting {
    side: usize,
    strength: u8,
    width: usize,
    origin: usize,
    atlas: Arc<Atlas>,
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
        mut read: impl FnMut(&str) -> Result<Source>,
        occupied: impl Fn(&str) -> bool,
    ) -> Result<Self> {
        let mut paintings = Self::default();
        let mut remaining = 96 * 1024 * 1024usize;
        if sheets.len() > 64 {
            return Err("Too many RFD painting sheets".into());
        }
        for (path, sheet) in sheets {
            let grid = usize::from(sheet.grid);
            if !(1..=8).contains(&grid)
                || !(1..=100).contains(&sheet.strength)
                || sheet.textures.len() != grid * grid
                || sheet.textures.iter().all(Option::is_none)
            {
                return Err(format!("Invalid RFD painting grid or strength in {path}"));
            }
            let source = read(&path)?;
            let size = match &source {
                Source::Decoded(image) => image.size,
                Source::Archived { size, .. } => *size,
            };
            let [w, h] = size.map(|n| n as usize);
            if w != h || !(grid * 32..=2048).contains(&w) {
                return Err(format!("Invalid RFD painting dimensions in {path}"));
            }
            remaining = remaining
                .checked_sub(w * h)
                .ok_or("RFD paintings exceed 96 megapixels")?;
            // All cells share one decode. A cache entry removed or changed
            // since validation must never be indexed with the old dimensions.
            let load: Box<dyn FnOnce() -> Option<Pixels> + Send + Sync> = match source {
                Source::Decoded(image) => {
                    if image.rgba.len() != w * h * 4 {
                        return Err(format!("Invalid RFD painting data in {path}"));
                    }
                    let pixels = rgb(image);
                    Box::new(move || Some(pixels))
                }
                Source::Archived { read, .. } => Box::new(move || {
                    let image = read().ok()?;
                    (image.size == size && image.rgba.len() == w * h * 4).then(|| rgb(image))
                }),
            };
            let atlas = Arc::new(LazyLock::new(load));
            for (i, id) in sheet.textures.into_iter().enumerate() {
                let Some(id) = id else { continue };
                if !valid_id(&id) || occupied(&id) || paintings.0.contains_key(&id) {
                    return Err(format!("Invalid or repeated RFD painting {id} in {path}"));
                }
                let x = (i % grid) * w / grid;
                let y = (i / grid) * h / grid;
                paintings.0.insert(
                    id,
                    Painting {
                        side: w / grid,
                        strength: sheet.strength,
                        width: w,
                        origin: y * w + x,
                        atlas: atlas.clone(),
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
        let rgb = LazyLock::force(&painting.atlas).as_ref()?;
        Some(painting.project(w, h, pixels, rgb))
    }
}

impl Painting {
    // The material sampler adds a signed RGB offset to the filtered disc
    // texture. Anchor the lower frequencies to the original pixels so a
    // shifted feature cannot paint over a neighbouring UV island.
    fn project(&self, w: usize, h: usize, original: &[u8], rgb: &[[u8; 3]]) -> Image {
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
                let k = self.origin + y * self.width + x;
                let p = rgb[k];
                let near =
                    [k - 2, k + 2, k - 2 * self.width, k + 2 * self.width].map(|index| rgb[index]);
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
                textures: ["a", "b", "c", "d"].map(|s| Some(s.repeat(32))).into(),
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
                Ok(Source::Decoded(Image {
                    size: [65; 2],
                    rgba,
                }))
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
    fn archived_cells_share_one_decode_and_skip_padding() {
        let mut rules = sheet();
        rules.get_mut("cast.png").unwrap().textures[0] = None;
        let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        use std::sync::atomic::Ordering;
        let paintings = Paintings::build(
            rules,
            |_| {
                let reads = reads.clone();
                Ok(Source::Archived {
                    size: [64; 2],
                    read: Box::new(move || {
                        reads.fetch_add(1, Ordering::Relaxed);
                        Ok(Image {
                            size: [64; 2],
                            rgba: vec![77; 64 * 64 * 4],
                        })
                    }),
                })
            },
            |_| false,
        )
        .unwrap();
        let sample = |id: &str| paintings.detail(&id.repeat(32), [1, 1], &[70, 70, 70, 255]);
        assert_eq!(paintings.len(), 3);
        assert!(sample("a").is_none());
        assert_eq!(reads.load(Ordering::Relaxed), 0);
        for id in ["d", "b", "c", "d"] {
            assert!(sample(id).is_some());
        }
        assert_eq!(reads.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn changed_dimensions_fall_back_to_disc() {
        let images = Paintings::build(
            sheet(),
            |_| {
                Ok(Source::Archived {
                    size: [128; 2],
                    read: Box::new(|| {
                        Ok(Image {
                            size: [64; 2],
                            rgba: vec![255; 64 * 64 * 4],
                        })
                    }),
                })
            },
            |_| false,
        )
        .unwrap();
        assert!(images.detail(&"d".repeat(32), [1, 1], &[255; 4]).is_none());
    }

    #[test]
    fn budget_counts_unopened_archived_sheets() {
        let sheets = (0..25)
            .map(|n| {
                (
                    format!("{n}.png"),
                    Sheet {
                        grid: 1,
                        strength: 100,
                        textures: vec![Some(format!("{n:032x}"))],
                    },
                )
            })
            .collect();
        let result = Paintings::build(
            sheets,
            |_| {
                Ok(Source::Archived {
                    size: [2048; 2],
                    read: Box::new(|| unreachable!()),
                })
            },
            |_| false,
        );
        assert!(result.err().unwrap().contains("megapixels"));
    }

    #[test]
    fn rejects_missing_cells_and_overlapping_assignments() {
        let image = |_: &str| {
            Ok(Source::Decoded(Image {
                size: [64; 2],
                rgba: vec![0; 64 * 64 * 4],
            }))
        };
        let mut sheets = sheet();
        let rule = sheets.get_mut("cast.png").unwrap();
        rule.textures.pop();
        assert!(Paintings::build(sheets, |_| unreachable!(), |_| false).is_err());
        assert!(Paintings::build(sheet(), image, |id| id.starts_with('c')).is_err());
        let mut sheets = sheet();
        sheets.get_mut("cast.png").unwrap().textures[2] = Some("d".repeat(32));
        assert!(Paintings::build(sheets, image, |_| false).is_err());
    }
}
