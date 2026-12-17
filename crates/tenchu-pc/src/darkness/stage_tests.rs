use super::*;
use tenchu_assets::darkness::layout::{self, Selection};

#[test]
#[ignore = "requires TENCHU_DISC and a resource disc; low roofs retain walking floors and absent animated doors leave usable passages"]
fn darkness_collision_clearance() {
    use tenchu_core::{math::Position, terrain};
    let path = crate::darkness::path().unwrap();
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    for (stage, points) in [
        (
            0,
            &[
                [15183, -15552, -75380],
                [29172, -20998, -98043],
                [27815, -20498, -95946],
                [31896, -20998, -95946],
                [33263, -20498, -98043],
                [27866, -15980, -107342],
                [121424, -4506, -40410],
                [135253, -4590, -55412],
                [114413, -4602, -33380],
            ][..],
        ),
        (1, &[[66560, -17817, -188413], [85480, -19816, -139020]][..]),
    ] {
        let mission = stages::prepare(
            &path,
            Selection {
                stage,
                ..Default::default()
            },
            0,
            &assets,
            Default::default(),
        )
        .unwrap();
        let map = &mission.terrain;
        let native = tenchu_assets::tenchu2::collision::Collision::from_gaisen(map).unwrap();
        for &point in points {
            let mut cursor = terrain::Cursor::new(map);
            let point: Position = point.into();
            let floor = terrain::level(map, &mut cursor, point, terrain::STEP_DOWN).unwrap();
            assert_ne!(floor, terrain::NONE, "STG{stage:02}: {point:?}");
            assert!(
                (floor - point.y).abs() < 20,
                "STG{stage:02}: {point:?} -> {floor}"
            );
            let query = Position::new(point.x, point.y - 1500, point.z);
            let mut cursor = tenchu_core::tenchu2::terrain::Cursor::default();
            assert_eq!(
                tenchu_core::tenchu2::terrain::level(
                    &native,
                    &mut cursor,
                    query,
                    tenchu_core::tenchu2::terrain::Query::Uncached
                )
                .unwrap(),
                Some(floor)
            );
        }
        if stage == 0 {
            for (a, b) in [
                ([24710, -16000, -83060], [24710, -16000, -79060]),
                ([23880, -16000, -94720], [27880, -16000, -94720]),
                ([117490, -1500, -67470], [121490, -1500, -67470]),
            ] {
                assert!(
                    !map.darkness.as_ref().unwrap().blocked(map, a, b),
                    "Door {a:?} -> {b:?}"
                );
            }
            // The fourth panel overlaps permanent building walls in the source.
            assert!(map.darkness.as_ref().unwrap().blocked(
                map,
                [8000, -16000, -81630],
                [8000, -16000, -77630]
            ));
        }
    }
}

#[test]
#[ignore = "requires a resource disc; checks all route, layout and difficulty banks"]
fn darkness_guard_layouts() {
    let path = crate::darkness::path().unwrap();
    let disc = crate::source::open_disc(&path).unwrap();
    let mut banks = 0;
    for stage in tenchu_assets::darkness::stages::available(&disc) {
        if !layout::story(stage) {
            continue;
        }
        for route in 0..layout::routes(stage) {
            for layout in 0..3 {
                let choice = Selection {
                    stage,
                    route,
                    layout,
                    entry: 0,
                };
                let mut counts = [0; 3];
                for (difficulty, count) in counts.iter_mut().enumerate() {
                    let spawns = layout::load(&disc, choice, difficulty as u8).unwrap();
                    *count = spawns.guards.len();
                    assert!((1..=32).contains(count));
                }
                if (stage, route) == (0, 0) {
                    assert_eq!(counts, [[20, 20, 21], [15, 15, 15], [13, 13, 13]][layout]);
                }
                banks += 1;
            }
        }
    }
    assert_eq!(banks, if disc.is_xbox() { 96 } else { 78 });
}

#[test]
#[ignore = "requires TENCHU_DISC and a resource disc; validates every stage start and relocated arrival on both host collision systems"]
fn darkness_all_stage_spawns() {
    let path = crate::darkness::path().unwrap();
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc = crate::source::open_disc(&path).unwrap();
    let mut failures = Vec::new();
    for id in tenchu_assets::darkness::stages::available(&disc) {
        let starts = (0..layout::routes(id)).map(|route| (route, 0, 0));
        let arrivals = (1..layout::entry_count(id)).map(|entry| (0, entry, 0));
        let alternate = layout::bonus_setups(id).map(|_| (0, 0, 1));
        for (route, entry, layout) in starts.chain(arrivals).chain(alternate) {
            let choice = Selection {
                stage: id,
                route,
                entry,
                layout,
            };
            match stages::prepare(&path, choice, 32, &assets, Default::default()) {
                Ok(mission) => {
                    assert!(!mission.darkness.as_ref().unwrap().mesh_collision);
                    if (id, route, entry) == (0, 0, 0) {
                        assert_eq!(mission.stage.start, [4300, -15000, -116300]);
                        assert_eq!(mission.enemies.len(), 20);
                        let first = &mission.enemies[0];
                        let last = mission.enemies.last().unwrap();
                        assert_eq!(
                            (first.position, first.facing),
                            ([15800, -15000, -108100], 2048)
                        );
                        assert_eq!(
                            (last.position, last.facing),
                            ([138000, -4000, -69700], 1024)
                        );
                    }
                    if matches!(id, 10 | 12..=15) && layout == 0 {
                        assert!(!mission.enemies.is_empty(), "STG{id} has no guards");
                    }
                    let native =
                        tenchu_assets::tenchu2::collision::Collision::from_gaisen(&mission.terrain)
                            .unwrap();
                    let mut cursor = tenchu_core::tenchu2::terrain::Cursor::default();
                    let floor = tenchu_core::tenchu2::terrain::level(
                        &native,
                        &mut cursor,
                        mission.stage.start.into(),
                        tenchu_core::tenchu2::terrain::Query::Uncached,
                    )
                    .unwrap();
                    assert_eq!(
                        floor,
                        Some(mission.stage.start[1]),
                        "T2 {id}/{route}/{entry}/{layout} spawn floor differs"
                    );
                    eprintln!(
                        "{id}/{route}/{entry}/{layout}: {:?}, {} guards",
                        mission.stage.start,
                        mission.enemies.len()
                    );
                }
                Err(error) => failures.push(format!("{id}/{route}/{entry}/{layout}: {error}")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "requires TENCHU_DISC and a resource disc; loads owned resource geometry/collision as T1 scenery sandboxes"]
fn darkness_stage_sandboxes() {
    let path = crate::darkness::path().unwrap();
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let ids = std::env::var("TENCHU_RFD_STAGES")
        .map(|s| {
            s.split(',')
                .map(|v| v.parse::<u8>().unwrap())
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|_| {
            tenchu_assets::darkness::stages::available(&crate::source::open_disc(&path).unwrap())
        });
    let output = std::env::var_os("TENCHU_RFD_REVIEW").map(std::path::PathBuf::from);
    if let Some(path) = &output {
        std::fs::create_dir_all(path).unwrap();
    }
    for stage in ids {
        let options = crate::session::Options::default();
        let mission = stages::prepare(
            &path,
            Selection {
                stage,
                ..Default::default()
            },
            32,
            &assets,
            options,
        )
        .unwrap_or_else(|e| panic!("stage {stage}: {e}"));
        let mut game = tenchu_core::game::Game::new(
            mission.as_ref().clone(),
            &tenchu_assets::executable::Executable::new(&assets.executable).unwrap(),
            0,
            1,
        )
        .unwrap();
        let position = game.player().position;
        assert_eq!(position.to_array(), mission.stage.start);
        assert_eq!(game.roster.order.len(), mission.enemies.len() + 1);
        for (&id, spawn) in game.roster.order[1..].iter().zip(&mission.enemies) {
            let actor = game.roster.get(id);
            assert_eq!(
                actor.position.to_array(),
                spawn.position,
                "T1 stage {stage}, guard {id}"
            );
            assert_eq!(actor.rotation[1], spawn.facing);
        }
        for _ in 0..60 {
            game.step(0)
                .unwrap_or_else(|e| panic!("stage {stage}: {e}"));
        }
        assert_eq!(
            game.player().position.y,
            position.y,
            "stage {stage} lost its starting floor"
        );
        assert!(game.player().health > 0);
        eprintln!(
            "stage {stage}: {} map chunks, {} guards, start {:?}",
            mission.map.len(),
            mission.enemies.len(),
            mission.stage.start
        );
        if let Some(output) = &output {
            let mut settings = crate::settings::Settings::default();
            settings.graphics.fog = false;
            settings.player_model = if crate::source::open_disc(&path).unwrap().is_xbox() {
                "pack:rfd/pl00"
            } else {
                "pack:woh/00000000"
            }
            .into();
            crate::capture::frame_with_settings(
                &game,
                &output.join(format!("stage-{stage:02}-t1.png")),
                &assets,
                &settings,
            )
            .unwrap();
        }
        if stage == 0 {
            for _ in 0..12 {
                game.step(tenchu_core::input::UP).unwrap();
            }
            assert_ne!(
                game.player().position,
                position,
                "T1 player cannot leave the spawn"
            );
        }
        let bytes = postcard::to_allocvec(&game).unwrap();
        let restored: tenchu_core::game::Game = postcard::from_bytes(&bytes).unwrap();
        assert!(restored.mission.darkness.is_some());
        assert_eq!(restored.mission.terrain, game.mission.terrain);
        assert_eq!(restored.player().position, game.player().position);
    }
}
