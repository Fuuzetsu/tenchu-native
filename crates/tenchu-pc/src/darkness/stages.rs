use crate::{
    session::Options,
    source::{DiscSource, open_disc},
};
use std::{path::Path, sync::Arc};
use tenchu_assets::{
    Result,
    darkness::{
        collision,
        layout::{self, Selection, Spawn},
        scene::Scene,
        stages, terrain,
    },
    game::GameAssets,
    stage::{Enemy, MissionAssets},
};
use tenchu_core::{
    math::Position,
    terrain::{self as query, Cursor},
};

pub fn label(id: u8) -> String {
    match id {
        29 | 30 => format!("ST{id} · Xbox exclusive"),
        _ => format!("STG{id:02}"),
    }
}

pub fn prepare(
    path: &Path,
    choice: Selection,
    guards: usize,
    assets: &GameAssets<DiscSource>,
    options: Options,
) -> Result<Arc<MissionAssets>> {
    let disc = open_disc(path)?;
    let stage = choice.stage;
    let difficulty = match options.difficulty {
        tenchu_core::ai::Difficulty::Easy => 0,
        tenchu_core::ai::Difficulty::Normal => 1,
        tenchu_core::ai::Difficulty::Hard => 2,
    };
    let layout = layout::load(&disc, choice, difficulty)?;
    let scene = Arc::new(Scene::arena(&stages::load(&disc, stage)?)?);
    let mut mission = MissionAssets::load_localized(
        assets,
        0,
        options.character,
        1,
        options.language.unwrap_or_default(),
    )?;
    crate::sandbox::clear_campaign(&mut mission)?;
    mission.terrain = terrain::build(
        collision::load_layout(&disc, stage, choice.layout)?,
        scene.bounds,
    )?;
    mission.map = Arc::new(scene.map());
    mission.objects = Arc::default();
    mission.object_names.clear();
    mission.placements.clear();
    mission.balma_terrain = None;
    mission.world_vram = Some(Arc::new(mission.vram.clone()));
    let edition = super::Edition::of(&disc);
    let directory = if disc.is_xbox() { "darkness" } else { "wrath" };
    mission.stage.directory = format!("{directory}/stage{stage:02}/arena");
    mission.stage.name = format!("{} · {}", edition.name(), label(stage));
    mission.reinforcements = [-1; 2];
    mission.darkness = Some(scene);
    mission.stage.start =
        standing_point(&mission, layout.player)?.ok_or("The disc's starting point has no floor")?;
    mission.stage.facing = i32::from(facing(layout.player.yaw));
    for guard in layout.guards {
        if mission.enemies.len() >= guards {
            break;
        }
        let Some(position) = standing_point(&mission, guard)? else {
            continue;
        };
        mission.enemies.push(Enemy {
            slot: mission.enemies.len(),
            kind: [0x10, 0x12, 0x11][mission.enemies.len() % 3],
            think: 0x3454,
            position,
            facing: facing(guard.yaw),
            patrol: Vec::new(),
        });
    }
    Ok(Arc::new(mission))
}

fn facing(yaw: f32) -> i16 {
    ((yaw * (4096.0 / std::f32::consts::TAU)).round() as i32 & 4095) as i16
}

fn standing_point(mission: &MissionAssets, spawn: Spawn) -> Result<Option<[i32; 3]>> {
    let [x, y, z] = spawn.position.map(|v| (v * 10.0).round() as i32);
    let mut cursor = Cursor::new(&mission.terrain);
    // Source heights include offsets above and below the walking surface.
    // Keep the exact horizontal start and select the closest host floor.
    const MAX_OFFSET: i32 = 2500;
    let mut best = None;
    // The query looks down from whole disc units. Cross one unit at a time
    // so nearby stacked surfaces cannot hide the floor just above a start.
    for height in ((y - MAX_OFFSET) / 10..=y / 10).rev() {
        if best.is_some_and(|floor: i32| y - height * 10 > (floor - y).abs()) {
            break;
        }
        let floor = query::level(
            &mission.terrain,
            &mut cursor,
            Position::new(x, height * 10, z),
            0,
        )?;
        if floor != query::NONE && (floor - y).abs() <= MAX_OFFSET {
            best = Some(floor);
        }
    }
    Ok(best.map(|floor| [x, floor, z]))
}
