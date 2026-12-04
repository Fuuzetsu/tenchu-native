use super::*;

fn water() -> Surfaces {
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
    for (v, i) in vertices.iter_mut().zip([0, 1, 2, 1, 3, 2]) {
        v.flags = render_mesh::WATER | render_mesh::TEXTURED;
        v.uv = [
            if i & 1 == 0 { 0.0 } else { 63.0 },
            if i & 2 == 0 { 0.0 } else { 63.0 },
        ];
        v.normal = [0.0, -1.0, 0.0];
    }
    let mut surfaces = Surfaces::new(&vertices);
    surfaces.add_water_flow(&vertices, [0, 0, 16, 64], [0.01, 0.0]);
    surfaces
}
fn blood() -> Blood {
    Blood {
        tick: Some(0),
        settings: settings::Blood::modern(),
        ..Default::default()
    }
}
fn bounds(g: &Geometry) -> [Vec3; 2] {
    g.vertices.iter().fold(
        [Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)],
        |[a, b], v| {
            let p = Vec3::from(v.position);
            [a.min(p), b.max(p)]
        },
    )
}

#[test]
fn water_blood_spreads_drifts_and_dissolves_despite_retention() {
    let surfaces = water();
    assert!(surfaces.water_flow(Vec3::ZERO).x < 0.0);
    let mut blood = blood();
    blood.settings.retain_original = true;
    assert!(blood.stain(
        &[],
        &Receivers {
            world: &surfaces,
            hinges: Vec::new()
        },
        Vec3::NEG_Y * 100.0,
        Vec3::Y * 100.0,
        100.0,
        32
    ));
    assert!(blood.marks.is_empty() && blood.clouds.len() == 1);
    let early = blood.water_geometry(&surfaces, 0.0);
    blood.tick = Some(30);
    let middle = blood.water_geometry(&surfaces, 0.0);
    let [a, b] = bounds(&early);
    let [c, d] = bounds(&middle);
    assert!(
        (d - c).x > (b - a).x * 2.0,
        "effect only faded without diffusing"
    );
    assert!(
        (c + d).x < (a + b).x - 200.0,
        "authored current did not advect cloud"
    );
    assert!(
        middle
            .vertices
            .iter()
            .all(|v| v.opacity < early.vertices[0].opacity)
    );
    let saved = postcard::to_allocvec(&blood).unwrap();
    let mut recorder = crate::rewind::Recorder::default();
    blood.capture(&mut recorder).unwrap();
    let checkpoint = recorder.finish().unwrap();
    assert_eq!(checkpoint.bytes().unwrap(), saved);
    let mut restored: Blood = checkpoint.decode().unwrap();
    for tick in 30..=120 {
        blood.tick = Some(tick);
        restored.tick = Some(tick);
        blood.expire();
        restored.expire();
        let x = blood.water_geometry(&surfaces, 0.0);
        let y = restored.water_geometry(&surfaces, 0.0);
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&x.vertices),
            bytemuck::cast_slice::<_, u8>(&y.vertices)
        );
    }
    assert!(blood.clouds.is_empty() && blood.water_geometry(&surfaces, 0.0).vertices.is_empty());
    let frozen = postcard::to_allocvec(&blood).unwrap();
    for _ in 0..20 {
        blood.water_geometry(&surfaces, 1.0);
    }
    assert_eq!(postcard::to_allocvec(&blood).unwrap(), frozen);
}

#[test]
fn still_water_and_shorelines_bound_clouds_and_never_make_floor_stains() {
    let mut water_vertices = crate::render_effects::quad(
        [
            [0.0, 0.0, -2000.0],
            [2000.0, 0.0, -2000.0],
            [0.0, 0.0, 2000.0],
            [2000.0, 0.0, 2000.0],
        ],
        [[0.4; 3]; 4],
        None,
        0,
    );
    for v in &mut water_vertices {
        v.flags = render_mesh::WATER;
    }
    let surfaces = Surfaces::new(&water_vertices);
    assert_eq!(surfaces.water_flow(Vec3::X * 50.0), Vec3::ZERO);
    let mut blood = blood();
    for tick in 0..200 {
        blood.tick = Some(tick);
        blood.water_contact(
            &surfaces,
            Vec3::new(50.0, 0.0, if tick % 2 == 0 { -1000.0 } else { 1000.0 }),
            100.0,
            tick,
        );
        assert!(blood.clouds.len() <= CLOUD_LIMIT && blood.marks.is_empty());
    }
    let g = blood.water_geometry(&surfaces, 0.0);
    assert!(!g.vertices.is_empty());
    assert!(g.vertices.len() <= 65_536);
    assert!(
        g.vertices
            .iter()
            .all(|v| v.position[0] >= -0.01 && v.position[0] <= 2000.01)
    );
    blood.clear();
    assert!(blood.clouds.is_empty());
    blood.water_contact(&surfaces, Vec3::X * 50.0, 100.0, 200);
    let mut settings = blood.settings;
    settings.water_seconds = 0;
    blood.configure(&settings);
    assert!(blood.clouds.is_empty());
}

#[test]
#[ignore = "requires TENCHU_DISC and TENCHU_RETAINED_REVIEW, GPU; real T1 water contacts and diffusion screenshots"]
fn t1_source_droplets_diffuse_on_owned_water_and_expire() {
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let graphics = settings::Graphics {
        asset_pack: false,
        fog: false,
        blood: settings::Blood::modern(),
        ..Default::default()
    };
    let mut found = None;
    for stage in 0..11 {
        let game = crate::session::Options {
            mission: stage,
            ..Default::default()
        }
        .load(&assets)
        .unwrap();
        let models = Models::build(&game.mission, &Default::default(), &graphics).unwrap();
        let terrain = render_mesh::stage(&game.mission, &game.math, Some(&models));
        let center = terrain
            .chunks_exact(3)
            .filter(|t| {
                t[0].flags & (render_mesh::WATER | render_mesh::WATERFALL) == render_mesh::WATER
            })
            .filter(|t| {
                (t[0].position[1] - t[1].position[1]).abs() < 1.0
                    && (t[0].position[1] - t[2].position[1]).abs() < 1.0
            })
            .map(|t| t.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() / 3.0)
            .next();
        if let Some(center) = center {
            found = Some((game, models, center));
            break;
        }
    }
    let (mut game, mut models, center) = found.expect("owned T1 stages expose no water");
    let surfaces = Surfaces::stage(&game.mission, &game.math, Some(&models));
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_RETAINED_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    game.events = Default::default();
    game.effects = Default::default();
    let mut blood = Blood::default();
    blood.tick(&game, &models, &surfaces, &graphics.blood, None);
    game.effects.slots[0] = Some(Effect::Blood(tenchu_core::effects::Blood {
        hint: None,
        position: (center - Vec3::Y * 400.0)
            .to_array()
            .map(|n| n as i32)
            .into(),
        velocity: [0, 30, 0],
        scale: 3000,
        rotation: 0,
        time: 120,
        brightness: 128,
        sprite: 0,
        mode: 0,
        gore: false,
    }));
    let mut landed = None;
    for _ in 0..90 {
        game.step(0).unwrap();
        let before = postcard::to_allocvec(&game).unwrap();
        blood.tick(&game, &models, &surfaces, &graphics.blood, None);
        assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
        if !blood.clouds.is_empty() {
            landed = Some(game.tick);
            break;
        }
    }
    let landed = landed.expect("T1 source droplet never reached rendered water");
    assert!(blood.marks.is_empty());
    assert!(water::replaces_water_sprite(
        &game,
        Some(&models),
        &tenchu_core::effects::Billboard {
            graphic: tenchu_core::effects::Graphic::Blood {
                sprite: 0,
                stain: false,
                fading: false,
                airborne: false
            },
            position: center.to_array().map(|n| n as i32).into(),
            scale: [4096; 2],
            color: [128; 3],
            rotation: 0,
            gore_source: None
        }
    ));
    let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
    review.configure(graphics);
    models.bind(|m| review.renderer.bind_material(m));
    let terrain = review.renderer.upload(&render_mesh::stage(
        &game.mission,
        &game.math,
        Some(&models),
    ));
    let eye = center + Vec3::new(700.0, -1000.0, 1100.0);
    let delta = center - eye;
    let camera = crate::debug::camera::Camera {
        position: eye,
        yaw: delta.x.atan2(delta.z),
        pitch: (-delta.y).atan2(delta.x.hypot(delta.z)),
        fov: 55.0,
    };
    for age in [0, 20, 60, 120] {
        blood.tick = Some(landed + age);
        blood.expire();
        let geometry = blood.water_geometry(&surfaces, 0.0);
        assert_eq!(geometry.vertices.is_empty(), age == 120);
        let effects = review.renderer.upload_effects(geometry);
        review
            .capture(
                camera.matrix(1280.0 / 720.0),
                &[&terrain],
                Some(&effects),
                false,
                &output.join(format!("t1-water-{age}.png")),
            )
            .unwrap();
    }
}
