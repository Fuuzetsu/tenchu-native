use crate::{
    session::Options,
    source::{DiscSource, open_disc},
};
use std::{path::Path, sync::Arc};
use tenchu_assets::{
    Result,
    darkness::{collision, scene::Scene, stages, terrain},
    game::GameAssets,
    stage::{Enemy, MissionAssets},
};
use tenchu_core::{
    math::{Math, Position},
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
    stage: u8,
    region: usize,
    guards: usize,
    assets: &GameAssets<DiscSource>,
    options: Options,
) -> Result<Arc<MissionAssets>> {
    let disc = open_disc(path)?;
    let source = stages::load_region(&disc, stage, region)?;
    let scene = Arc::new(Scene::new(&source, 0)?);
    let mut mission = MissionAssets::load_localized(
        assets,
        0,
        options.character,
        1,
        options.language.unwrap_or_default(),
    )?;
    crate::sandbox::clear_campaign(&mut mission)?;
    mission.terrain = terrain::build(collision::load(&disc, stage)?, scene.bounds)?;
    mission.map = Arc::new(scene.map());
    mission.objects = Arc::default();
    mission.object_names.clear();
    mission.placements.clear();
    mission.balma_terrain = None;
    mission.world_vram = Some(Arc::new(mission.vram.clone()));
    let edition = super::Edition::of(&disc);
    let directory = if disc.is_xbox() { "darkness" } else { "wrath" };
    mission.stage.directory = format!("{directory}/stage{stage:02}/region{region}");
    mission.stage.name = format!(
        "{} · {} · Area {}",
        edition.name(),
        label(stage),
        region + 1
    );
    mission.reinforcements = [-1; 2];
    mission.darkness = Some(scene);
    let mut points = spawns(&mission)?;
    if points.is_empty() {
        let scene = Arc::make_mut(mission.darkness.as_mut().unwrap());
        scene.mesh_collision = true;
        let triangles = scene
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.triangles)
            .filter_map(|triangle| {
                let [a, b, c] = triangle.vertices.map(|v| glam::Vec3::from(v.position));
                let normal = (b - a).cross(c - a).normalize_or_zero();
                (normal != glam::Vec3::ZERO).then(|| collision::Triangle {
                    points: triangle.vertices.map(|v| v.position),
                    normal: normal.to_array(),
                    attributes: 0,
                })
            })
            .collect();
        mission.terrain = terrain::build(
            collision::Collision {
                triangles,
                grounds: Vec::new(),
            },
            scene.bounds,
        )?;
        points = spawns(&mission)?;
    }
    mission.stage.start = *points
        .first()
        .ok_or("This area has no safe standing surface")?;
    mission.stage.facing = i32::from(facing(&mission, &assets.executable)?);
    let mut chosen = vec![mission.stage.start];
    for position in points.into_iter().skip(1) {
        if mission.enemies.len() >= guards.min(24) {
            break;
        }
        if chosen.iter().any(|p| {
            let distance = (i64::from(p[0]) - i64::from(position[0])).pow(2)
                + (i64::from(p[2]) - i64::from(position[2])).pow(2);
            distance < 6000 * 6000
        }) {
            continue;
        }
        chosen.push(position);
        mission.enemies.push(Enemy {
            slot: mission.enemies.len(),
            kind: [0x10, 0x12, 0x11][mission.enemies.len() % 3],
            think: 0x3454,
            position,
            facing: (mission.enemies.len() as i16 * 877) & 4095,
            patrol: Vec::new(),
        });
    }
    Ok(Arc::new(mission))
}

fn facing(mission: &MissionAssets, executable: &[u8]) -> Result<i16> {
    let math = Math {
        tables: tenchu_assets::executable::Executable::new(executable)?.math_tables()?,
    };
    let terrain = mission.terrain.darkness.as_ref().unwrap();
    let [x, y, z] = mission.stage.start;
    let head = [x, y - 1500, z];
    let clear_distance = |yaw, limit| {
        (1000..=limit)
            .step_by(1000)
            .take_while(|&distance| {
                let [dx, _, dz] = math.velocity(yaw, distance, 0);
                !terrain.blocked(
                    &mission.terrain,
                    head,
                    [x + i32::from(dx), head[1], z + i32::from(dz)],
                )
            })
            .count()
    };
    let mut best = (0, 0);
    for yaw in (0..4096i16).step_by(256) {
        let view = [-256, 0, 256]
            .into_iter()
            .map(|offset| clear_distance((yaw + offset) & 4095, 12000))
            .sum::<usize>();
        let camera = clear_distance((yaw + 2048) & 4095, 3000);
        let score = view + camera * 4;
        if score > best.0 {
            best = (score, yaw);
        }
    }
    Ok(best.1)
}

fn spawns(mission: &MissionAssets) -> Result<Vec<[i32; 3]>> {
    let terrain = mission
        .terrain
        .darkness
        .as_ref()
        .ok_or("Missing imported terrain")?;
    let mut candidates = Vec::new();
    for chunk in &mission.darkness.as_ref().unwrap().chunks {
        for triangle in &chunk.triangles {
            let [a, b, c] = triangle.vertices.map(|v| glam::Vec3::from(v.position));
            let normal = (b - a).cross(c - a);
            if normal.y > 1000.0 && normal.normalize().y > 0.9 {
                candidates.push(((a + b + c) * (10.0 / 3.0)).as_ivec3().to_array());
            }
        }
    }
    let mut cursor = Cursor::new(&mission.terrain);
    let mut safe = Vec::new();
    for mut point in candidates {
        let floor = query::level(
            &mission.terrain,
            &mut cursor,
            Position::new(point[0], point[1] - 1500, point[2]),
            0,
        )?;
        if floor == query::NONE || (floor - point[1]).abs() > 100 {
            continue;
        }
        point[1] = floor;
        let probe = query::vector(
            &mission.terrain,
            &mut cursor,
            point.into(),
            450,
            query::STEP_DOWN,
        )?;
        if probe.vector == 0
            && probe.level == floor
            && probe.height == 0
            && !safe.iter().any(|(_, p)| p == &point)
        {
            let open = query::vector(
                &mission.terrain,
                &mut cursor,
                point.into(),
                2000,
                query::STEP_DOWN,
            )?;
            safe.push((open.vector == 0 && open.height == 0, point));
        }
    }
    let bounds = terrain.bounds;
    let center = [
        f64::from(bounds[0] + bounds[2]) * 5.0,
        f64::from(bounds[1] + bounds[3]) * 5.0,
    ];
    safe.sort_by(|(open_a, a), (open_b, b)| {
        let distance = |p: &[i32; 3]| {
            (f64::from(p[0]) - center[0]).powi(2) + (f64::from(p[2]) - center[1]).powi(2)
        };
        open_b
            .cmp(open_a)
            .then_with(|| distance(a).total_cmp(&distance(b)))
    });
    Ok(safe.into_iter().map(|(_, p)| p).collect())
}
