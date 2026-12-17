use super::*;

fn game() -> Game {
    let disc = std::env::var_os("TENCHU_DISC").expect("TENCHU_DISC");
    let assets =
        tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
            .unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    game.events = Default::default();
    game
}

#[test]
#[ignore = "requires TENCHU_DISC; actual source fade keeps a sprite when surface projection misses"]
fn original_splats_survive_missing_projection_receivers() {
    let mut game = game();
    let models = Models::build(&game.mission, &Default::default(), &Default::default()).unwrap();
    let surfaces = Surfaces::default();
    let settings = settings::Blood {
        retain_original: true,
        conform_retained: true,
        marks: 0,
        ..Default::default()
    };
    let mut blood = Blood::default();
    game.effects = Default::default();
    blood.tick(&game, &models, &surfaces, &settings, None);
    game.effects.slots[0] = Some(Effect::Blood(tenchu_core::effects::Blood {
        hint: None,
        position: game.player().position,
        velocity: [0; 3],
        scale: 18000,
        rotation: 57 * 4096,
        time: 2,
        brightness: 128,
        sprite: 1,
        mode: 2,
        gore: false,
    }));
    for _ in 0..100 {
        game.step(0).unwrap();
        let before = crate::session::tests::state(&game);
        blood.tick(&game, &models, &surfaces, &settings, None);
        assert_eq!(before, crate::session::tests::state(&game));
    }
    assert!(game.effects.slots[0].is_none());
    assert_eq!(blood.original.len(), 1);
    assert!(blood.marks.is_empty());
}

#[test]
#[ignore = "requires TENCHU_DISC; a growing pool crossing the former per-mark cap must persist"]
fn dense_floor_pool_survives_the_retention_handoff() {
    let mut game = game();
    let models = Models::build(&game.mission, &Default::default(), &Default::default()).unwrap();
    let player = game.roster.get_mut(game.player_id);
    player.health = 0;
    player.status = tenchu_core::actor::State::Dead;
    player.motion.loops = -1;
    player.velocity = [0; 3];
    player.map.attribute = 0;
    let body = translation(
        game.player()
            .motion
            .pose
            .matrices(&game.math, game.player().root(&game.math))[0],
    );
    let center = Vec3::new(body.x, game.player().position.y as f32, body.z);
    let mut floor = Vec::new();
    for x in -48..48 {
        for z in -48..48 {
            let p = center + Vec3::new(x as f32 * 15.0, 0.0, z as f32 * 15.0);
            floor.extend(crate::render_effects::quad(
                [
                    p,
                    p + Vec3::X * 15.0,
                    p + Vec3::Z * 15.0,
                    p + (Vec3::X + Vec3::Z) * 15.0,
                ]
                .map(|p| p.to_array()),
                [[0.4; 3]; 4],
                None,
                0,
            ));
        }
    }
    for v in &mut floor {
        v.flags = render_mesh::SCENERY | render_mesh::DOUBLE_SIDED;
        v.normal = [0.0, -1.0, 0.0];
    }
    let surfaces = Surfaces::new(&floor);
    let settings = settings::Blood {
        player_death: true,
        death: BloodStyle::Modern,
        marks: 0,
        memory_mib: 64,
        ..Default::default()
    };
    let mut blood = Blood::default();
    blood.tick(&game, &models, &surfaces, &settings, None);
    let mut growing = 0;
    for _ in 0..150 {
        game.tick += 1;
        blood.tick(&game, &models, &surfaces, &settings, None);
        growing = growing.max(blood.pool_vertices().count());
    }
    assert!(
        growing > 3072,
        "fixture must cross the former silent cap: {growing}"
    );
    assert!(blood.pools.is_empty());
    assert_eq!(blood.marks.len(), 1);
    assert!(blood.marks.vertices > 3072);
    eprintln!(
        "Growing pool {growing} vertices; retained {} vertices",
        blood.marks.vertices
    );
    let saved = postcard::to_allocvec(&blood).unwrap();
    let restored: Blood = postcard::from_bytes(&saved).unwrap();
    assert_eq!(restored.marks.vertices, blood.marks.vertices);
}
