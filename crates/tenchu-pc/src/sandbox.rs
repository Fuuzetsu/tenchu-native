use crate::{session::Options, source::DiscSource, tenchu2::Music};
use std::sync::Arc;
use tenchu_assets::{Result, executable::Executable, game::GameAssets, stage::MissionAssets};
use tenchu_core::game::Game;

pub enum Sandbox {
    Tenchu2(Box<crate::tenchu2::Sandbox>),
    Darkness {
        mission: Arc<MissionAssets>,
        music: Music,
    },
}

impl From<crate::tenchu2::Sandbox> for Sandbox {
    fn from(value: crate::tenchu2::Sandbox) -> Self {
        Self::Tenchu2(Box::new(value))
    }
}

impl Sandbox {
    pub fn music(&self) -> &Music {
        match self {
            Self::Tenchu2(source) => &source.music,
            Self::Darkness { music, .. } => music,
        }
    }
    pub fn music_mut(&mut self) -> &mut Music {
        match self {
            Self::Tenchu2(source) => &mut source.music,
            Self::Darkness { music, .. } => music,
        }
    }
    pub fn load(&self, assets: &GameAssets<DiscSource>, options: Options) -> Result<Game> {
        match self {
            Self::Tenchu2(source) => source.load(assets, options),
            Self::Darkness { mission, .. } => {
                let mut game = Game::new(
                    mission.as_ref().clone(),
                    &Executable::new(&assets.executable)?,
                    options.character,
                    1,
                )?;
                game.camera.snap_pending = true;
                game.intelligence.difficulty = options.difficulty;
                game.roster.get_mut(game.player_id).inventory[..4]
                    .copy_from_slice(&[255, 10, 5, 2]);
                Ok(game)
            }
        }
    }
}

pub fn clear_campaign(mission: &mut MissionAssets) -> Result<()> {
    mission.map_image.size = [0; 2];
    mission.enemies.clear();
    mission.construction_actors.clear();
    mission.construction_pickups.clear();
    mission.pickups.clear();
    mission.story.clear();
    mission.construction.clear();
    mission.layout.clear();
    mission.random_layouts = None;
    mission.misc.spawns.clear();
    mission.scripts.events.clear();
    mission.scripts.cutscenes = tenchu_assets::script::Cutscenes::parse(vec![255; 2])?;
    Ok(())
}
