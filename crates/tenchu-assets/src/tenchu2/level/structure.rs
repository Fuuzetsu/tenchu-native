use super::{
    directory,
    grid::Grid,
    objects::{Objects, Variant},
};
use crate::{
    ReadAt, Result,
    disc::Disc,
    tenchu2::{collision::Collision, volume::Volume},
    u32_le,
};

/// The source map's collision and object definitions without its textures or models.
/// Sequence selection also chooses the alternate MCD and interactive object tables.
pub struct Structure {
    pub grid: Grid,
    pub objects: Objects,
    pub collision: Collision,
}

impl Structure {
    pub fn load(
        disc: &Disc<impl ReadAt>,
        map: usize,
        sequence: Option<usize>,
        hidden: bool,
    ) -> Result<Self> {
        let variant = sequence.map_or(Variant::Base, |id| Variant::japanese(map, id, hidden));
        Self::read(&Volume::open(disc)?, map, variant, sequence).map(|(structure, _)| structure)
    }

    pub(super) fn read(
        volume: &Volume<'_, impl ReadAt>,
        map: usize,
        variant: Variant,
        sequence: Option<usize>,
    ) -> Result<(Self, Vec<u8>)> {
        if map >= 24 {
            return Err("Tenchu 2 map index must be 0–23".into());
        }
        let directory = directory(map);
        let read = |name: &str| volume.read(&directory, name);
        let (layout, archive) = variant.files();
        let archive = read(archive)?;
        let count = u32_le(&archive, 0)? as usize;
        if count > 1024 {
            return Err("Excessive Tenchu 2 object count".into());
        }
        let collision = match sequence {
            Some(179 | 216) => "map2.mcd",
            Some(245) => "map3.mcd",
            _ => "map.mcd",
        };
        Ok((
            Self {
                grid: Grid::parse(&read("map.msd")?, map)?,
                objects: Objects::parse(&read(layout)?, variant, count)?,
                collision: Collision::parse(&read(collision)?)?,
            },
            archive,
        ))
    }
}
