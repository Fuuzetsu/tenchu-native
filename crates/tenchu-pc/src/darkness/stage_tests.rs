use super::*;

#[test]
#[ignore = "requires TENCHU_DISC and a resource disc; validates every selectable region has a safe spawn"]
fn darkness_all_region_spawns() {
    let path = crate::darkness::path().unwrap();
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc = crate::source::open_disc(&path).unwrap();
    let mut failures = Vec::new();
    for id in tenchu_assets::darkness::stages::available(&disc) {
        let stage = tenchu_assets::darkness::stages::load(&disc, id).unwrap();
        for region in 0..stage.regions.len() {
            match stages::prepare(&path, id, region, 8, &assets, Default::default()) {
                Ok(mission) => {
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
                        "T2 {id}/{region} spawn floor differs"
                    );
                    eprintln!(
                        "{id}/{region}: {:?}, {} guards",
                        mission.stage.start,
                        mission.enemies.len()
                    );
                }
                Err(error) => failures.push(format!("{id}/{region}: {error}")),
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
        let mission = stages::prepare(&path, stage, 0, 8, &assets, options)
            .unwrap_or_else(|e| panic!("stage {stage}: {e}"));
        let mut game = tenchu_core::game::Game::new(
            mission.as_ref().clone(),
            &tenchu_assets::executable::Executable::new(&assets.executable).unwrap(),
            0,
            1,
        )
        .unwrap();
        let position = game.player().position;
        for _ in 0..60 {
            game.step(0).unwrap();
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
