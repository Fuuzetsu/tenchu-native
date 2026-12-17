use super::*;

fn floor_vertices() -> Vec<Vertex> {
    let mut vertices = crate::render_effects::quad(
        [
            [-10000.0, 0.0, -10000.0],
            [10000.0, 0.0, -10000.0],
            [-10000.0, 0.0, 10000.0],
            [10000.0, 0.0, 10000.0],
        ],
        [[0.4; 3]; 4],
        None,
        0,
    );
    for v in &mut vertices {
        v.flags = render_mesh::SCENERY | render_mesh::DOUBLE_SIDED;
        v.normal = [0.0, -1.0, 0.0];
    }
    vertices
}
fn floor() -> Surfaces {
    Surfaces::new(&floor_vertices())
}
fn blood(surfaces: &Surfaces) -> Blood {
    let mut blood = Blood {
        settings: settings::Blood::modern(),
        tick: Some(0),
        ..Default::default()
    };
    let mark = Blood::project_contact(
        &Receivers {
            world: surfaces,
            hinges: Vec::new(),
        },
        None,
        surfaces.cast(Vec3::NEG_Y * 100.0, Vec3::Y * 100.0).unwrap(),
        500.0,
        0,
    );
    blood.retain(mark, 32);
    blood
}
fn foot(position: Vec3) -> Vec<(Part, Vec3, Vec3)> {
    vec![(
        Part::Actor {
            root: 1,
            model: 8,
            kind: 0,
            inspection: false,
        },
        position,
        Vec3::Z,
    )]
}
fn step(blood: &mut Blood, floor: &Surfaces, tick: u64, position: Vec3, smear: bool) {
    blood.tick = Some(tick);
    blood.expire();
    blood.trail_tick(
        tick,
        floor,
        if smear { Vec::new() } else { foot(position) },
        if smear {
            vec![(3, position)]
        } else {
            Vec::new()
        },
    );
}

#[test]
fn soles_transfer_a_finite_trail_and_checkpoint_its_remaining_blood() {
    let floor = floor();
    let mut blood = blood(&floor);
    assert!(blood.wet(Vec3::ZERO));
    assert!(
        !blood.wet(Vec3::new(480.0, 0.0, 480.0)),
        "transparent stain corner coated a foot"
    );
    assert!(
        !blood.wet(Vec3::new(0.0, -50.0, 0.0)),
        "different floor coated a foot"
    );
    for tick in 1..=4 {
        step(
            &mut blood,
            &floor,
            tick,
            Vec3::Z * (tick - 1) as f32 * 400.0,
            false,
        );
    }
    let bytes = postcard::to_allocvec(&blood).unwrap();
    let mut recorder = crate::rewind::Recorder::default();
    blood.capture(&mut recorder).unwrap();
    let saved = recorder.finish().unwrap();
    assert_eq!(saved.bytes().unwrap(), bytes);
    let mut restored: Blood = saved.decode().unwrap();
    for tick in 5..=30 {
        let position = Vec3::Z * (tick - 1) as f32 * 400.0;
        step(&mut blood, &floor, tick, position, false);
        step(&mut restored, &floor, tick, position, false);
        assert_eq!(
            postcard::to_allocvec(&blood).unwrap(),
            postcard::to_allocvec(&restored).unwrap()
        );
    }
    assert!(
        blood.marks.len() > 5 && blood.marks.len() < 23,
        "footprints replenished their own blood"
    );
    let frozen = postcard::to_allocvec(&blood).unwrap();
    for _ in 0..10 {
        blood.trail_tick(30, &floor, foot(Vec3::ZERO), Vec::new());
    }
    assert_eq!(
        postcard::to_allocvec(&blood).unwrap(),
        frozen,
        "paused redraw advanced a trail"
    );
    blood.clear();
    assert!(blood.marks.is_empty());
    assert!(blood.trails.feet.is_empty());
}

#[test]
fn corpse_smears_stay_on_the_floor_and_stop_across_gaps_or_teleports() {
    let floor = floor();
    let mut blood = blood(&floor);
    for tick in 1..=20 {
        step(
            &mut blood,
            &floor,
            tick,
            Vec3::X * (tick - 1) as f32 * 120.0,
            true,
        );
    }
    let count = blood.marks.len();
    assert!(count > 5 && count < 20);
    assert!(
        blood
            .pages()
            .flat_map(|v| v.iter())
            .all(|v| v.position[1].abs() < 1.0)
    );
    step(&mut blood, &floor, 21, Vec3::new(5000.0, 0.0, 0.0), true);
    assert_eq!(blood.marks.len(), count, "teleport drew a long smear");
    step(&mut blood, &floor, 22, Vec3::new(5100.0, -300.0, 0.0), true);
    assert!(
        blood.trails.bodies.is_empty(),
        "airborne corpse retained ground contact"
    );
}

#[test]
fn disabling_and_expiring_blood_cannot_leave_an_infinite_footprint_source() {
    let floor = floor();
    let mut blood = blood(&floor);
    blood.settings.ground = BloodStyle::OriginalHd;
    blood.settings.fade_seconds = 1;
    blood.settings.retain_original = false;
    for tick in 1..=5 {
        step(
            &mut blood,
            &floor,
            tick,
            Vec3::Z * (tick - 1) as f32 * 400.0,
            false,
        );
    }
    assert!(blood.marks.len() > 1);
    blood.tick = Some(200);
    blood.expire();
    assert_eq!(blood.marks.len(), 1);
    let options = settings::Blood {
        footprints: false,
        smears: false,
        ..blood.settings
    };
    blood.configure(&options);
    assert_eq!(blood.marks.len(), 1);
    step(&mut blood, &floor, 201, Vec3::ZERO, false);
    assert!(blood.trails.feet.is_empty());
    blood.settings = settings::Blood::modern();
    blood.settings.marks = 32;
    for tick in 202..1202 {
        let z = ((tick % 10) as f32 - 5.0) * 400.0;
        step(&mut blood, &floor, tick, Vec3::Z * z, false);
        assert!(blood.marks.len() <= 32);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_RETAINED_REVIEW and GPU; actual T1 sole contacts in an isolated presentation fixture"]
fn authored_t1_soles_leave_visible_blood_without_mutating_gameplay() {
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    for _ in 0..5 {
        game.step(0).unwrap();
    }
    let models = Models::build(&game.mission, &Default::default(), &Default::default()).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_RETAINED_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let floor = floor();
    let mut blood = blood(&floor);
    for tick in 1..=40 {
        let player = game.roster.get_mut(game.player_id);
        player.position = tenchu_core::math::Position::new(0, 0, (tick as i32 - 1) * 120);
        player.map.height = 0;
        game.tick = tick;
        let before = postcard::to_allocvec(&game).unwrap();
        blood.tick = Some(tick);
        blood.game_trails(&game, &models, &floor);
        assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
    }
    assert!(
        blood.marks.len() >= 9,
        "authored soles never picked up the pool"
    );
    assert!(blood.trails.feet.values().all(|track| track.wet == 0));
    // A separate moving-body contact exposes the smear shape in the same image.
    let mut smear = self::blood(&floor);
    for tick in 1..=16 {
        step(
            &mut smear,
            &floor,
            tick,
            Vec3::X * (tick - 1) as f32 * 120.0,
            true,
        );
    }
    let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
    review.configure(settings::Graphics {
        fog: false,
        blood: settings::Blood::modern(),
        ..Default::default()
    });
    let terrain = review.renderer.upload(&floor_vertices());
    let camera = crate::debug::camera::Camera {
        position: Vec3::new(2500.0, -5500.0, 4200.0),
        yaw: -2.4,
        pitch: -0.95,
        fov: 55.0,
    };
    let mut geometry = blood.geometry(&game, &models, None, Some(camera.source_view()), 1.0);
    geometry.append(smear.geometry(&game, &models, None, Some(camera.source_view()), 1.0));
    let effects = review.renderer.upload_effects(geometry);
    review
        .capture(
            camera.matrix(1280.0 / 720.0),
            &[&terrain],
            Some(&effects),
            false,
            &output.join("169-sole-and-smear.png"),
        )
        .unwrap();
}

#[test]
fn water_and_intervening_walls_wash_or_interrupt_carried_blood() {
    let dry = floor();
    let mut water = floor_vertices();
    for v in &mut water {
        v.flags |= render_mesh::WATER;
    }
    let water = Surfaces::new(&water);
    let mut blood = blood(&dry);
    step(&mut blood, &dry, 1, Vec3::ZERO, false);
    assert!(blood.trails.feet.values().any(|t| t.wet > 0));
    step(&mut blood, &water, 2, Vec3::Z * 400.0, false);
    assert!(blood.trails.feet.is_empty());
    assert_eq!(blood.marks.len(), 1);
    step(&mut blood, &dry, 3, Vec3::ZERO, true);
    let mut vertices = floor_vertices();
    let mut wall = crate::render_effects::quad(
        [
            [-1000.0, -1000.0, 50.0],
            [1000.0, -1000.0, 50.0],
            [-1000.0, 0.0, 50.0],
            [1000.0, 0.0, 50.0],
        ],
        [[0.4; 3]; 4],
        None,
        0,
    );
    for v in &mut wall {
        v.flags = render_mesh::DOUBLE_SIDED;
    }
    vertices.extend(wall);
    step(
        &mut blood,
        &Surfaces::new(&vertices),
        4,
        Vec3::Z * 200.0,
        true,
    );
    assert!(blood.trails.bodies.is_empty());
    assert_eq!(blood.marks.len(), 1, "blood smeared through a wall");
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_RETAINED_REVIEW and GPU; optional T1 dragging, floor-anchored pool, smears and held rewind continuation"]
fn t1_dragging_leaves_blood_behind_and_rewinds_the_held_body() {
    use tenchu_core::{ids::ATTR_SUSPEND, input::*, math::Position};
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    // Reuse oracle::flat_terrain's isolated ACM fixture, as in audio fall tests.
    let mut bytes = vec![0u8; 48];
    bytes[2..4].copy_from_slice(&1i16.to_le_bytes());
    bytes[4..8].copy_from_slice(&32u32.to_le_bytes());
    for base in [8, 36] {
        for (i, value) in [-3000i16, -3000, 3000, 3000].into_iter().enumerate() {
            bytes[base + i * 2..base + i * 2 + 2].copy_from_slice(&value.to_le_bytes());
        }
    }
    bytes[44..46].copy_from_slice(&0x2000u16.to_le_bytes());
    bytes[46..48].copy_from_slice(&u16::MAX.to_le_bytes());
    game.mission.terrain = tenchu_assets::terrain::AreaMap::parse(bytes).unwrap();
    game = Game::new(
        game.mission.clone(),
        &tenchu_assets::executable::Executable::new(&assets.executable).unwrap(),
        0,
        1,
    )
    .unwrap();
    game.events = Default::default();
    game.teleport_player(Position::ZERO, true).unwrap();
    let source = game
        .roster
        .actors
        .iter()
        .flatten()
        .find(|a| (0x10..0x60).contains(&a.kind))
        .unwrap();
    let source = tenchu_assets::stage::imports::Actor {
        definition: source.definition,
        model: source.mesh_kind,
    };
    for actor in game
        .roster
        .actors
        .iter_mut()
        .flatten()
        .filter(|a| a.id != game.player_id)
    {
        actor.attribute |= ATTR_SUSPEND;
    }
    let victim = game
        .place_actor(
            source,
            tenchu_core::ai::programs::Programs::decode(0).unwrap(),
            Position::new(0, 0, -700),
            0,
            true,
        )
        .unwrap();
    game.roster.get_mut(victim).inventory.fill(0);
    let graphics = settings::Graphics {
        asset_pack: false,
        fog: false,
        blood: settings::Blood {
            footprints: false,
            drips: BloodStyle::Off,
            ..settings::Blood::modern()
        },
        ..Default::default()
    };
    let mut models = Models::build(&game.mission, &Default::default(), &graphics).unwrap();
    let surfaces = floor();
    let mut blood = Blood::default();
    blood.tick(&game, &models, &surfaces, &graphics.blood, None);
    game.kill_actor(victim).unwrap();
    for _ in 0..240 {
        game.step(0).unwrap();
        blood.tick(&game, &models, &surfaces, &graphics.blood, None);
    }
    assert!(!blood.marks.is_empty());
    let actor = game.roster.get(victim);
    let center = actor
        .motion
        .pose
        .matrices(&game.math, actor.root(&game.math))[0]
        .translation;
    game.teleport_player(Position::new(center.x, 0, center.z + 700), true)
        .unwrap();
    game.roster.get_mut(game.player_id).rotation = [0; 3];
    game.combat.dragging.configure(true);
    let marks_before = blood.marks.len();
    for _ in 0..20 {
        game.step(R1 | CIRCLE).unwrap();
        blood.tick(&game, &models, &surfaces, &graphics.blood, None);
    }
    assert_eq!(game.combat.dragging.actor(), Some(victim));
    for _ in 0..70 {
        game.step(R1 | CIRCLE | DOWN).unwrap();
        blood.tick(&game, &models, &surfaces, &graphics.blood, None);
    }
    assert!(
        blood.marks.len() > marks_before,
        "real dragging left no smear"
    );
    let mut game_capture = crate::rewind::Recorder::default();
    game.capture(&mut game_capture).unwrap();
    let game_snapshot = game_capture.finish().unwrap();
    assert_eq!(
        game_snapshot.bytes().unwrap(),
        postcard::to_allocvec(&game).unwrap()
    );
    let mut other: Game = game_snapshot.decode().unwrap();
    let mut other_blood: Blood =
        postcard::from_bytes(&postcard::to_allocvec(&blood).unwrap()).unwrap();
    for _ in 0..30 {
        game.step(R1 | CIRCLE | DOWN).unwrap();
        other.step(R1 | CIRCLE | DOWN).unwrap();
        blood.tick(&game, &models, &surfaces, &graphics.blood, None);
        other_blood.tick(&other, &models, &surfaces, &graphics.blood, None);
    }
    assert_eq!(
        postcard::to_allocvec(&game).unwrap(),
        postcard::to_allocvec(&other).unwrap()
    );
    assert_eq!(
        postcard::to_allocvec(&blood).unwrap(),
        postcard::to_allocvec(&other_blood).unwrap()
    );
    let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
    review.configure(graphics);
    models.bind(|m| review.renderer.bind_material(m));
    let terrain = review.renderer.upload(&floor_vertices());
    game.visible
        .retain(|&id| id == game.player_id || id == victim);
    let actors = review
        .renderer
        .upload(&render_mesh::characters(&game, Some(&models)));
    let center = Vec3::from(
        game.roster
            .get(victim)
            .position
            .to_array()
            .map(|n| n as f32),
    ) * 0.5;
    let eye = center + Vec3::new(2800.0, -3000.0, 3200.0);
    let d = center - eye;
    let camera = crate::debug::camera::Camera {
        position: eye,
        yaw: d.x.atan2(d.z),
        pitch: (-d.y).atan2(d.x.hypot(d.z)),
        fov: 55.0,
    };
    let effects = review.renderer.upload_effects(blood.geometry(
        &game,
        &models,
        None,
        Some(camera.source_view()),
        1.0,
    ));
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_RETAINED_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    review
        .capture(
            camera.matrix(1280.0 / 720.0),
            &[&terrain, &actors],
            Some(&effects),
            false,
            &output.join("170-t1-dragging.png"),
        )
        .unwrap();
}
