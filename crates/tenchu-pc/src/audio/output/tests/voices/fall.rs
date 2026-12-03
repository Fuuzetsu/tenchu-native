use super::*;
use tenchu_core::{ids::ATTR_SUSPEND, math::Position};

fn death_floor(
    game: &mut Game,
    assets: &tenchu_assets::game::GameAssets<crate::source::DiscSource>,
) {
    // Same isolated ACM floor as tenchu-core's oracle::flat_terrain.
    let mut bytes = vec![0u8; 48];
    bytes[2..4].copy_from_slice(&1i16.to_le_bytes());
    bytes[4..8].copy_from_slice(&32u32.to_le_bytes());
    for base in [8, 36] {
        for (i, value) in [-3000i16, -3000, 3000, 3000].into_iter().enumerate() {
            bytes[base + i * 2..base + i * 2 + 2].copy_from_slice(&value.to_le_bytes());
        }
    }
    bytes[44..46].copy_from_slice(&0x200u16.to_le_bytes());
    bytes[46..48].copy_from_slice(&u16::MAX.to_le_bytes());
    game.mission.terrain = tenchu_assets::terrain::AreaMap::parse(bytes).unwrap();
    *game = Game::new(
        game.mission.clone(),
        &tenchu_assets::executable::Executable::new(&assets.executable).unwrap(),
        0,
        17,
    )
    .unwrap();
    game.events = Default::default();
    for actor in game
        .roster
        .actors
        .iter_mut()
        .flatten()
        .filter(|a| a.id != game.player_id)
    {
        actor.attribute |= ATTR_SUSPEND;
    }
    game.teleport_player(Position::new(0, -24000, 0), false)
        .unwrap();
}

#[test]
#[ignore = "requires JP, EU, Gaisen discs and isolated TENCHU_T2_CONFIG; actual terrain death event and selected audio"]
fn t1_fatal_floor_emits_selected_voice_once() {
    let (assets, library) = configured_library();
    let mut game = prepared(&assets);
    death_floor(&mut game, &assets);
    library
        .apply_player(&mut game, &selected("tenchu2-jp:ayame", true))
        .unwrap();
    let before = postcard::to_allocvec(&game).unwrap();
    game.step(0).unwrap();
    let after = postcard::to_allocvec(&game).unwrap();
    if let Some(path) = std::env::var_os("TENCHU_T1_FALL_BASELINE") {
        let mut baseline: Game = postcard::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let mut current: Game = postcard::from_bytes(&after).unwrap();
        baseline.intelligence.voices.clear();
        current.intelligence.voices.clear();
        assert_eq!(
            postcard::to_allocvec(&current).unwrap(),
            postcard::to_allocvec(&baseline).unwrap(),
            "fatal-fall audio must not change gameplay state"
        );
    }
    if let Some(path) = std::env::var_os("TENCHU_T1_FALL_CAPTURE") {
        let path = std::path::PathBuf::from(path);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("before.state"), before).unwrap();
        let mut audio_game: Game = postcard::from_bytes(&after).unwrap();
        audio_game.music.clear();
        std::fs::write(
            path.join("audio.f32le"),
            live(&assets, &audio_game)
                .iter()
                .flatten()
                .flat_map(|s| s.to_le_bytes())
                .collect::<Vec<_>>(),
        )
        .unwrap();
        std::fs::write(path.join("after.state"), after).unwrap();
        std::fs::write(path.join("state.json"), serde_json::to_vec_pretty(&serde_json::json!({
            "health":game.player().health,"map":game.player().map,"camera":format!("{:?}",game.camera.mode),
            "voices":game.intelligence.voices,"settings":selected("tenchu2-jp:ayame", true),
            "method":"isolated ACM death floor and actual Game.step; not ordinary play"
        })).unwrap()).unwrap();
    }
    assert_eq!(game.player().health, 0);
    assert_eq!(
        game.intelligence
            .voices
            .iter()
            .filter(|v| v.actor == game.player_id && v.id == 0x49)
            .count(),
        1
    );
    game.music.clear();
    assert!(live(&assets, &game) == from_clip(source_clip(Edition::Japan, 1, true)));
    game.step(0).unwrap();
    assert!(
        !game
            .intelligence
            .voices
            .iter()
            .any(|v| v.actor == game.player_id && v.id == 0x49)
    );
}
