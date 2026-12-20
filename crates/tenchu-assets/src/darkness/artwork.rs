//! Optional material detail. Only the artist's sheet is processed here.
//! The Xbox texture and its cutouts stay on the renderer's original UVs.
use crate::{Result, pixels::Image};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub image: String,
    pub cell: [u8; 2],
    pub strength: u8,
    #[serde(default)]
    pub vertical: bool,
    /// Left, top, right and bottom percentages within a mixed atlas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<[u8; 4]>,
    /// Repeat length in stage units for static meshes with stretched UVs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_tile: Option<u16>,
    pub textures: Vec<String>,
}

#[derive(Default)]
pub struct Layers {
    tiles: Vec<Image>,
    by_texture: BTreeMap<String, (usize, Option<u16>)>,
}

pub(super) fn valid_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

impl Layers {
    pub fn tiles(&self) -> &[Image] {
        &self.tiles
    }

    pub fn len(&self) -> usize {
        self.by_texture.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_texture.is_empty()
    }

    pub fn tile(&self, id: &str) -> Option<(usize, Option<u16>)> {
        self.by_texture.get(id).copied()
    }

    pub fn build(
        rules: BTreeMap<String, Layer>,
        mut read: impl FnMut(&str) -> Result<std::sync::Arc<Image>>,
        has_override: impl Fn(&str) -> bool,
    ) -> Result<Self> {
        if rules.len() > 32 {
            return Err("Too many RFD material layers".into());
        }
        let mut sheets = BTreeMap::new();
        let mut layers = Self::default();
        for (name, layer) in rules {
            if layer.cell.iter().any(|&i| i > 1)
                || !(1..=100).contains(&layer.strength)
                || layer
                    .region
                    .is_some_and(|[x, y, r, b]| x >= r || y >= b || r > 100 || b > 100)
                || layer
                    .world_tile
                    .is_some_and(|n| !(16..=4096).contains(&n) || layer.region.is_some())
                || layer.textures.is_empty()
            {
                return Err(format!("Invalid RFD material layer {name}"));
            }
            for id in layer.textures {
                if !valid_id(&id)
                    || has_override(&id)
                    || layers
                        .by_texture
                        .insert(id.clone(), (layers.tiles.len(), layer.world_tile))
                        .is_some()
                {
                    return Err(format!("Invalid or repeated RFD texture {id} in {name}"));
                }
            }
            let sheet = match sheets.entry(layer.image) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let image = read(entry.key())?;
                    entry.insert(image)
                }
            };
            layers.tiles.push(tile(
                sheet,
                layer.cell,
                layer.vertical,
                layer.strength,
                layer.region,
            )?);
        }
        Ok(layers)
    }
}

// High-pass the material so it adds small-scale variation without replacing
// the original shading. Taper the outer texels to the same neutral value on
// both sides. This also keeps adjacent cells out of the mip chain.
fn tile(
    sheet: &Image,
    cell: [u8; 2],
    vertical: bool,
    strength: u8,
    region: Option<[u8; 4]>,
) -> Result<Image> {
    let [w, h] = sheet.size.map(|v| v as usize);
    if w != h || !(64..=2048).contains(&w) || !w.is_multiple_of(2) || sheet.rgba.len() != w * h * 4
    {
        return Err("RFD material sheets need four equal square cells".into());
    }
    let cell_size = w / 2;
    let side = (cell_size - 8).min(512);
    let [ox, oy] = cell.map(|c| usize::from(c) * cell_size + (cell_size - side) / 2);
    let luma = |x: usize, y: usize| {
        let i = (y * w + x) * 4;
        let p = &sheet.rgba[i..i + 3];
        (i32::from(p[0]) * 3 + i32::from(p[1]) * 6 + i32::from(p[2])) / 10
    };
    let [left, top, right, bottom] = region
        .unwrap_or([0, 0, 100, 100])
        .map(|v| usize::from(v) * side / 100);
    let mut rgba = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let fade = x
                .saturating_sub(left)
                .min(right.saturating_sub(x + 1))
                .min(y.saturating_sub(top))
                .min(bottom.saturating_sub(y + 1))
                .min(8) as i32;
            let (u, v) = if vertical { (y, side - 1 - x) } else { (x, y) };
            let (u, v) = (u + ox, v + oy);
            let surround = luma(u - 4, v)
                + luma(u + 4, v)
                + luma(u, v - 4)
                + luma(u, v + 4)
                + luma(u - 2, v - 2)
                + luma(u + 2, v - 2)
                + luma(u - 2, v + 2)
                + luma(u + 2, v + 2);
            let variation = luma(u, v) * 8 - surround;
            let value = (128 + (variation * i32::from(strength) * fade) / (8 * 8 * 100))
                .clamp(0, 255) as u8;
            rgba.extend_from_slice(&[value, value, value, 255]);
        }
    }
    Ok(Image {
        size: [side as u32; 2],
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn sheets_keep_edges_neutral_and_isolate_rotated_grain() {
        let mut pixels = Image {
            size: [128; 2],
            rgba: vec![230; 128 * 128 * 4],
        };
        for y in 0..64 {
            for x in 0..64 {
                let offset = (y * 128 + x) * 4;
                pixels.rgba[offset..offset + 4].fill(if y == 18 { 180 } else { 50 });
            }
        }
        let sheet = Arc::new(pixels);
        let rule = |id: String, vertical| Layer {
            image: "wood.png".into(),
            cell: [0, 0],
            strength: 80,
            vertical,
            region: None,
            world_tile: None,
            textures: vec![id],
        };
        let mut reads = 0;
        let layers = Layers::build(
            BTreeMap::from([
                ("beam".into(), rule("1".repeat(32), false)),
                ("post".into(), rule("2".repeat(32), true)),
            ]),
            |_| {
                reads += 1;
                Ok(sheet.clone())
            },
            |_| false,
        )
        .unwrap();
        assert_eq!(reads, 1);
        let value = |tile: usize, x: usize, y: usize| layers.tiles()[tile].rgba[(y * 56 + x) * 4];
        assert_eq!(value(0, 0, 14), 128);
        assert_eq!(value(0, 21, 28), 128);
        assert!(value(0, 21, 14) > 128);
        assert_eq!(value(0, 21, 14), value(1, 41, 21));
        let cropped = tile(&sheet, [0, 0], false, 80, Some([50, 0, 100, 100])).unwrap();
        assert_eq!(cropped.rgba[(14 * 56 + 21) * 4], 128);
        assert_eq!(cropped.rgba[(14 * 56 + 41) * 4], value(0, 41, 14));
        assert!(
            Layers::build(
                BTreeMap::from([("post".into(), rule("2".repeat(32), true))]),
                |_| unreachable!(),
                |_| true
            )
            .is_err()
        );
        assert!(
            tile(&sheet, [1, 1], false, 80, None)
                .unwrap()
                .rgba
                .chunks_exact(4)
                .all(|p| p == [128, 128, 128, 255])
        );
    }
}
