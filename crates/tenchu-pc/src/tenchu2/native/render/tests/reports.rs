use super::*;

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; source pull rope and underwater palette captures"]
fn reported_pull_rope_and_underwater_palette() {
    use tenchu_core::tenchu2::items::{State, aim::Aim, grapple::Grapple};
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut session = super::super::super::Session::load(&disc, 119, 1).unwrap();
    for _ in 0..30 {
        session.step(0).unwrap();
    }
    let owner = session.world.player;
    let hand = session
        .world
        .scene
        .world(session.world.instances[owner].rig.joints[11])
        .unwrap()
        .translation;
    let direction = Position::new(1200, -2500, -4000);
    let target = hand.wrapping_add(direction);
    let mut aim = Aim {
        direction,
        target,
        reach: Some(5000),
        distance: 5000,
        phase: 1,
    };
    let mut hook = Grapple::launch(
        owner,
        hand,
        direction,
        &mut aim,
        &session.assets.resources.math,
    )
    .unwrap();
    for _ in 0..16 {
        hook.advance(target, hand, &session.assets.resources.math);
    }
    assert_ne!(
        hook.state,
        tenchu_core::tenchu2::items::grapple::State::Flying
    );
    assert!(hook.rope.len() > 2);
    assert_eq!(
        grapple_path(&hook, hand),
        vec![hand, hook.transform.translation]
    );
    // Inspect ascent after the hand passes its former flight trail.
    session.world.scene.models[session.world.instances[owner].rig.joints[11]]
        .local
        .translation
        .y -= 1400;
    session.world.scene.finish_tick();
    session
        .world
        .items
        .insert(
            State::Grapple(hook),
            &mut session.world.scene,
            &mut session.world.collision,
        )
        .unwrap();
    let mut camera = crate::debug::camera::Camera::from_view(session.world.camera.view, 300.0);
    let center = Vec3::from(
        hand.wrapping_add(direction.map(|v| v / 2))
            .to_array()
            .map(|v| v as f32),
    );
    camera.position = center + Vec3::new(4000.0, -2800.0, 2500.0);
    let forward = (center - camera.position).normalize();
    camera.yaw = forward.x.atan2(forward.z);
    camera.pitch = (-forward.y).asin();
    for (name, detailed, underwater) in [
        ("rope-original", false, false),
        ("rope-detailed", true, false),
        ("underwater", false, true),
    ] {
        session.world.camera.underwater = underwater;
        let mut graphics = Graphics {
            asset_pack: false,
            fog: false,
            ..Default::default()
        };
        graphics.models.grapple = detailed;
        let state = postcard::to_allocvec(&session.world).unwrap();
        capture_frame(
            &session.assets.sprites.vram,
            &graphics,
            &output.join(format!("{name}.png")),
            |renderer| {
                let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                drawing.camera = Some(camera);
                drawing.show_hud = false;
                drawing.update(&session, renderer, None)?;
                assert_eq!(postcard::to_allocvec(&session.world).unwrap(), state);
                Ok((drawing.scene, camera.source_view(), Vec::new()))
            },
        )
        .unwrap();
    }
}

#[test]
fn source_underwater_palette_caps_blue_without_changing_red_or_green() {
    let mut palette = Shading::default();
    palette.underwater();
    for index in 0..=255u8 {
        assert_eq!(
            palette.color(index),
            [index, index, (u16::from(index) + 32).min(247) as u8]
        );
    }
}
