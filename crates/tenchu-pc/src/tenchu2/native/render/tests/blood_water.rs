use super::*;
use tenchu_core::tenchu2::effects::{
    Effect,
    blood::{Blood, Drop},
    surface,
};

#[test]
#[ignore = "requires Japanese TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; real water landing, delayed presentation, pause/restore and full dissolution"]
fn native_water_blood_diffuses_from_source_contacts() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let layout = tenchu_assets::tenchu2::layout::Layout::available(&disc)
        .unwrap()
        .into_iter()
        .find(|l| l.map == 16)
        .unwrap();
    let mut session = super::super::super::Session::load(&disc, layout.sequence, 1).unwrap();
    for _ in 0..30 {
        session.step(0).unwrap();
    }
    let graphics = Graphics {
        asset_pack: false,
        fog: false,
        blood: crate::settings::Blood::modern(),
        ..Default::default()
    };
    let center = nearest_water(&session, &graphics);
    let eye = center + Vec3::new(700.0, -1000.0, 1100.0);
    let delta = center - eye;
    let camera = crate::debug::camera::Camera {
        position: eye,
        yaw: delta.x.atan2(delta.z),
        pitch: (-delta.y).atan2(delta.x.hypot(delta.z)),
        fov: 55.0,
    };
    session.world.effects.entries.clear();
    session.contact = Default::default();
    let mut drops = std::array::from_fn(|_| Drop {
        age: 180,
        ..Default::default()
    });
    drops[0] = Drop {
        position: (center - Vec3::Y * 400.0)
            .to_array()
            .map(|n| n as i32)
            .into(),
        velocity: [0, 30, 0].into(),
        radius: 100,
        plane: surface::Plane::flat(),
        ..Default::default()
    };
    session
        .world
        .effects
        .insert(Effect::Blood(Blood {
            parent: None,
            drops,
            lifetime: 180,
            gravity: 10,
        }))
        .unwrap();
    let mut landed = false;
    for _ in 0..90 {
        session.step_world(0, true).unwrap();
        if session
            .frame
            .effects
            .quads
            .iter()
            .any(|q| q.blood == Some(surface::Blood::Water))
        {
            landed = true;
            break;
        }
    }
    assert!(
        landed,
        "owned water fixture never produced source water blood"
    );
    let initial = session.capture_state().unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let vram = session.assets.sprites.vram.clone();
    for age in [0, 20, 60, 120] {
        session.restore_state(&initial).unwrap();
        for _ in 0..age {
            session.step_world(0, true).unwrap();
        }
        let before = postcard::to_allocvec(&session.world).unwrap();
        capture_frame(
            &vram,
            &graphics,
            &output.join(format!("t2-water-{age}.png")),
            |renderer| {
                let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                drawing.camera = Some(camera);
                drawing.show_hud = false;
                drawing.tick(&session, &graphics)?;
                let e = drawing.scene.environment.as_mut().unwrap();
                let geometry = e.blood.water_geometry(&e.surfaces, 0.0);
                assert_eq!(
                    geometry.vertices.is_empty(),
                    age == 120,
                    "delayed presentation lost or revived a cloud at {age}"
                );
                let saved = postcard::to_allocvec(&e.capture_state()).unwrap();
                e.restore_state(postcard::from_bytes(&saved).unwrap());
                drawing.tick(&session, &graphics)?;
                assert_eq!(
                    postcard::to_allocvec(
                        &drawing.scene.environment.as_ref().unwrap().capture_state()
                    )
                    .unwrap(),
                    saved,
                    "paused tick changed cloud history"
                );
                drawing.update(&session, renderer, None)?;
                Ok((drawing.scene, camera.source_view(), Vec::new()))
            },
        )
        .unwrap();
        assert_eq!(postcard::to_allocvec(&session.world).unwrap(), before);
    }
}
