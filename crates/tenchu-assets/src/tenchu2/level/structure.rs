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
    map: usize,
    pub grid: Grid,
    pub objects: Objects,
    pub collision: Collision,
}

impl Structure {
    /// Geometry for collision/authoring, without loading source textures.
    pub fn geometry(&self, disc: &Disc<impl ReadAt>) -> Result<Vec<crate::model::Part>> {
        map_geometry(&Volume::open(disc)?, self.map, &self.grid)
    }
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
                map,
                grid: Grid::parse(&read("map.msd")?, map)?,
                objects: Objects::parse(&read(layout)?, variant, count)?,
                collision: Collision::parse(&read(collision)?)?,
            },
            archive,
        ))
    }
}

pub(super) fn map_geometry(
    volume: &Volume<'_, impl ReadAt>,
    id: usize,
    grid: &Grid,
) -> Result<Vec<crate::model::Part>> {
    let directory = directory(id);
    let read = |name: &str| volume.read(&directory, name);
    let mut map = Vec::new();
    for (index, cell) in grid.cells.iter().enumerate() {
        if cell.is_none() {
            continue;
        }
        let center = grid.center(index);
        let mut position = [0; 3];
        for axis in 0..3 {
            position[axis] = (center[axis] * 100)
                .try_into()
                .map_err(|_| "Tenchu 2 map exceeds world bounds")?;
        }
        let geometry = crate::tenchu2::model::scenery(&read(&format!("map{index:04}.mdl"))?)?;
        map.push(crate::model::Part {
            parent: -1000,
            child: -1,
            position,
            geometry: vec![geometry],
        });
    }
    if map.is_empty() {
        return Err("Tenchu 2 map has no geometry".into());
    }
    Ok(map)
}
