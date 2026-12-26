//! Layout and terrain inputs for RFD remakes. Loading these definitions does
//! not load PS1 textures or actor meshes, or launch the source engine.
//! Scene motion remains source data for retargeting to RFD actors.
use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    game::{GameAssets, Stage},
    stage::Construction,
    tenchu2::{self, level::Structure},
    terrain::AreaMap,
};

mod population;
mod preview;
mod terrain;
mod walls;
pub use population::{
    Population, gaisen_cast, gaisen_population, tenchu2_population, tenchu2_scene_population,
};
pub use preview::{Preview, tenchu2_preview};
pub use terrain::{gaisen_surfaces, tenchu2_surfaces};
pub use walls::architecture_walls;

pub struct GaisenMap {
    pub stage: Stage,
    pub construction: Construction,
    pub terrain: AreaMap,
    pub balma_terrain: Option<AreaMap>,
}

impl GaisenMap {
    pub fn geometry(
        &self,
        game: &GameAssets<impl ReadAt>,
    ) -> Result<Vec<tenchu_assets::model::Part>> {
        tenchu_assets::model::archive(
            &game.asset(&format!("STAGE/{}/MAP.MAD", self.stage.directory))?,
        )
    }
    pub fn load(game: &GameAssets<impl ReadAt>, id: usize) -> Result<Self> {
        let stage = game
            .stages()?
            .into_iter()
            .find(|s| s.id == id)
            .ok_or("Unknown Gaisen stage")?;
        let construction = Construction::load(game, &stage)?;
        let asset = |name: &str| game.asset(&format!("STAGE/{}/{name}", stage.directory));
        let terrain = AreaMap::parse(asset(&construction.area)?)?;
        let balma_terrain = (id == 4)
            .then(|| AreaMap::parse(asset("BALMER.ACM")?))
            .transpose()?;
        Ok(Self {
            stage,
            construction,
            terrain,
            balma_terrain,
        })
    }
}

/// Use the selected gameplay sequence's objects and collision, not the map's
/// default scenery. Several missions change either table on the same map.
pub fn tenchu2_gameplay(
    disc: &Disc<impl ReadAt>,
    layout: &tenchu2::layout::Layout,
) -> Result<Structure> {
    Structure::load(disc, layout.map, Some(layout.sequence), false)
}

pub struct Tenchu2Scene {
    pub map: usize,
    pub script: tenchu2::story::Script,
    pub structure: Structure,
}

pub fn tenchu2_scene(
    disc: &Disc<impl ReadAt>,
    sequence: usize,
    event: u16,
) -> Result<Tenchu2Scene> {
    let script = tenchu2::story::Script::load(disc, event)?;
    let map = script.map(disc, event)?;
    let structure = Structure::load(disc, map, Some(sequence), true)?;
    Ok(Tenchu2Scene {
        map,
        script,
        structure,
    })
}

#[cfg(test)]
mod tests;
