use super::{Enemy, Pickup, Placement, point};
use crate::{
    ReadAt, Result,
    game::{GameAssets, Stage},
    i16_le, text, u32_le,
};
use std::collections::BTreeMap;

/// Authored scenery and fixed placements, independent of textures, actor models and animation.
pub struct Construction {
    pub data: Vec<u8>,
    pub area: String,
    pub object_names: Vec<String>,
    pub placements: Vec<Placement>,
    pub actors: Vec<Enemy>,
    pub pickups: Vec<(usize, Pickup)>,
}

impl Construction {
    pub fn load(game: &GameAssets<impl ReadAt>, stage: &Stage) -> Result<Self> {
        Self::parse(game.asset(&format!("STAGE/{}/STAGE.CON", stage.directory))?)
    }

    fn parse(data: Vec<u8>) -> Result<Self> {
        if !data.len().is_multiple_of(32) {
            return Err("Partial CON record".into());
        }
        let mut out = Self {
            data,
            area: "STAGE.ACM".into(),
            object_names: Vec::new(),
            placements: Vec::new(),
            actors: Vec::new(),
            pickups: Vec::new(),
        };
        let mut originals = BTreeMap::new();
        for (i, row) in out.data.chunks_exact(32).enumerate() {
            match i16_le(row, 0)? {
                0 => out.area = format!("{}.ACM", text(&row[4..16])?),
                2 => {
                    let name = text(&row[4..16])?;
                    let part = if name.is_empty() {
                        *originals
                            .get(&(i16_le(row, 2)? as usize))
                            .ok_or("Invalid CON clone")?
                    } else {
                        let index = out.object_names.len();
                        out.object_names.push(name.to_owned());
                        originals.insert(i, index);
                        index
                    };
                    out.placements.push(Placement {
                        part,
                        cloned: name.is_empty(),
                        position: point(row, 16)?,
                        facing: u32_le(row, 28)? as i32,
                    });
                }
                3 => out.actors.push(Enemy {
                    slot: i,
                    kind: i16_le(row, 2)?,
                    think: 0,
                    position: point(row, 16)?,
                    facing: u32_le(row, 28)? as i16,
                    patrol: Vec::new(),
                }),
                4 => out.pickups.push((
                    i,
                    Pickup {
                        kind: i16_le(row, 2)? as usize,
                        position: point(row, 16)?,
                    },
                )),
                _ => {}
            }
        }
        Ok(out)
    }

    pub fn validate_models(&self, count: usize) -> Result<()> {
        if self.placements.iter().any(|p| p.part >= count) {
            return Err("CON object outside MAD archive".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: i16, index: i16, name: &str) -> [u8; 32] {
        let mut row = [0; 32];
        row[..2].copy_from_slice(&kind.to_le_bytes());
        row[2..4].copy_from_slice(&index.to_le_bytes());
        row[4..4 + name.len()].copy_from_slice(name.as_bytes());
        row
    }

    #[test]
    fn construction_preserves_record_indices_and_resolves_clones_before_model_loading() {
        let data = [
            row(0, 0, "FORT"),
            row(3, 17, ""),
            row(2, 0, "BRIDGE"),
            row(4, 8, ""),
            row(2, 2, ""),
            row(2, 0, "TREE"),
        ]
        .concat();
        let source = Construction::parse(data.clone()).unwrap();
        assert_eq!(source.data, data);
        assert_eq!(source.area, "FORT.ACM");
        assert_eq!(source.object_names, ["BRIDGE", "TREE"]);
        assert_eq!(
            source
                .placements
                .iter()
                .map(|p| (p.part, p.cloned))
                .collect::<Vec<_>>(),
            [(0, false), (0, true), (1, false)]
        );
        assert_eq!((source.actors[0].slot, source.actors[0].kind), (1, 17));
        assert_eq!((source.pickups[0].0, source.pickups[0].1.kind), (3, 8));
        assert!(source.validate_models(1).is_err());
        source.validate_models(2).unwrap();
        assert!(Construction::parse(row(2, 1, "").to_vec()).is_err());
        assert!(Construction::parse(vec![0; 31]).is_err());
    }
}
