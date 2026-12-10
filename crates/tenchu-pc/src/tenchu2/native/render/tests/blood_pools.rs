use super::*;
use crate::{settings::BloodStyle, visuals::surfaces::Surfaces};
use tenchu_core::tenchu2::{actor::State, control::StealthAttack};

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; before/after mixed-style source palette captures"]
fn mixed_source_splatter_and_modern_pool_captures() {
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    for (name, palette) in [("before", 2), ("after", 0)] {
        let (mut session, victim) = crate::tenchu2::native::dismemberment_tests::fixture(1);
        let graphics = Graphics {
            fog: false,
            asset_pack: false,
            blob_shadows: false,
            blood: crate::settings::Blood {
                palette,
                hit: BloodStyle::Original,
                drips: BloodStyle::Off,
                death_gush: 0,
                spurts: 0,
                footprints: false,
                ..crate::settings::Blood::modern()
            },
            ..Default::default()
        };
        let vram = session.assets.sprites.vram.clone();
        capture_frame(
            &vram,
            &graphics,
            &output.join(format!("mixed-blood-{name}.png")),
            |renderer| {
                let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                let mut floor = render_effects::quad(
                    [
                        [-6000.0, 0.0, -6000.0],
                        [6000.0, 0.0, -6000.0],
                        [-6000.0, 0.0, 6000.0],
                        [6000.0, 0.0, 6000.0],
                    ],
                    [[0.4; 3]; 4],
                    None,
                    0,
                );
                for v in &mut floor {
                    v.flags = render_mesh::DOUBLE_SIDED | render_mesh::SCENERY;
                    v.normal = [0.0, -1.0, 0.0];
                }
                let mut environment = environment::Environment::new(
                    &session.assets.level,
                    &drawing.models.scenery,
                    &session.assets.resources.math,
                    renderer,
                );
                environment.surfaces = Surfaces::new(&floor);
                drawing.scene.environment = Some(environment);
                crate::tenchu2::native::dismemberment_tests::variants::start(
                    &mut session,
                    victim,
                    StealthAttack::Back,
                );
                for _ in 0..240 {
                    session.step_world(0, true)?;
                    drawing.tick(&session, &graphics)?;
                }
                let root = session.world.instances[victim].rig.root;
                let center = Vec3::from(
                    session.contact.corpses[&root]
                        .position
                        .to_array()
                        .map(|v| v as f32),
                );
                // Place the actual opaque source splat next to the settled Modern pool.
                let mut original = render_effects::quad(
                    [
                        [center.x - 2000.0, -1.0, center.z - 550.0],
                        [center.x - 900.0, -1.0, center.z - 550.0],
                        [center.x - 2000.0, -1.0, center.z + 550.0],
                        [center.x - 900.0, -1.0, center.z + 550.0],
                    ],
                    [[1.0; 3]; 4],
                    Some(session.assets.sprites.effects[1]),
                    0,
                );
                for v in &mut original {
                    v.flags = (v.flags & render_mesh::TEXTURED)
                        | render_mesh::SCENERY
                        | render_mesh::STAIN
                        | render_mesh::UNLIT
                        | render_mesh::DOUBLE_SIDED;
                    v.normal = [0.0, -1.0, 0.0];
                }
                let center = center - Vec3::X * 700.0;
                let eye = center + Vec3::new(1000.0, -4000.0, 2800.0);
                let forward = (center - eye).normalize();
                let camera = crate::debug::camera::Camera {
                    position: eye,
                    yaw: forward.x.atan2(forward.z),
                    pitch: (-forward.y).asin(),
                    fov: 50.0,
                };
                drawing.camera = Some(camera);
                drawing.show_hud = false;
                let before = postcard::to_allocvec(&session.world).unwrap();
                drawing.update(&session, renderer, None)?;
                assert_eq!(postcard::to_allocvec(&session.world).unwrap(), before);
                drawing.scene.terrain = renderer.upload(&floor);
                drawing.scene.props = renderer.upload(&original);
                drawing.scene.backgrounds.clear();
                Ok((drawing.scene, camera.source_view(), Vec::new()))
            },
        )
        .unwrap();
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; actual native carry inputs leave smears behind the original pool"]
fn native_carrying_leaves_blood_smears() {
    use tenchu_core::tenchu2::{
        actor::Velocity,
        input::{CROUCH, GUARD, UP},
    };
    let (mut session, victim) = crate::tenchu2::native::dismemberment_tests::fixture(2);
    let graphics = Graphics {
        fog: false,
        asset_pack: false,
        blob_shadows: false,
        blood: crate::settings::Blood {
            footprints: false,
            drips: BloodStyle::Off,
            death_gush: 0,
            spurts: 0,
            ..crate::settings::Blood::modern()
        },
        ..Default::default()
    };
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let vram = session.assets.sprites.vram.clone();
    capture_frame(
        &vram,
        &graphics,
        &output.join("169-native-carrying.png"),
        |renderer| {
            let mut drawing = Drawing::new(&session, &graphics, renderer)?;
            let mut floor = render_effects::quad(
                [
                    [-6000.0, 0.0, -6000.0],
                    [6000.0, 0.0, -6000.0],
                    [-6000.0, 0.0, 6000.0],
                    [6000.0, 0.0, 6000.0],
                ],
                [[0.3; 3]; 4],
                None,
                0,
            );
            for v in &mut floor {
                v.flags = render_mesh::DOUBLE_SIDED;
                v.normal = [0.0, -1.0, 0.0];
            }
            let mut environment = environment::Environment::new(
                &session.assets.level,
                &drawing.models.scenery,
                &session.assets.resources.math,
                renderer,
            );
            environment.surfaces = Surfaces::new(&floor);
            drawing.scene.environment = Some(environment);
            crate::tenchu2::native::dismemberment_tests::variants::start(
                &mut session,
                victim,
                StealthAttack::Back,
            );
            for _ in 0..360 {
                session.step_world(0, true)?;
                drawing.tick(&session, &graphics)?;
            }
            let root = session.world.instances[victim].rig.root;
            let pool = session.contact.corpses[&root].position;
            let body = session.world.actors[victim].actor.position;
            let player = session.world.player;
            for (id, agent) in session.world.actors.iter_mut().enumerate() {
                if id != player && id != victim {
                    agent.actor.position.x = 100_000;
                    agent.actor.previous = agent.actor.position;
                    agent.actor.flags |= 8 | 0x10;
                }
            }
            let actor = &mut session.world.actors[player].actor;
            actor.position = body;
            actor.position.z += 800;
            actor.previous = actor.position;
            actor.rotation = Default::default();
            actor.change_motion(0, Velocity::Stop, &session.assets.resources)?;
            actor.pad = Default::default();
            session.world.publish(player, &session.assets);
            assert!(
                session.world.actors[player].actor.can_carry(
                    &session.world.actors[victim].actor,
                    &session.world.instances[victim].rig,
                    &session.world.scene,
                    true
                ),
                "corpse cannot be carried: {:?}",
                session.world.actors[victim].actor
            );
            let before: usize = drawing
                .scene
                .environment
                .as_ref()
                .unwrap()
                .blood
                .pages()
                .map(|p| p.len())
                .sum();
            let mut picked_up = body;
            // Let the source's automatic corpse search finish before the fresh guard press.
            for buttons in std::iter::repeat_n(CROUCH, 100)
                .chain(std::iter::repeat_n(CROUCH | GUARD, 20))
                .chain(std::iter::repeat_n(CROUCH | GUARD | UP, 40))
                .enumerate()
            {
                let (step, buttons) = buttons;
                session.step_world(buttons, true)?;
                let source = postcard::to_allocvec(&session.world).unwrap();
                drawing.tick(&session, &graphics)?;
                assert_eq!(postcard::to_allocvec(&session.world).unwrap(), source);
                if step == 119 {
                    picked_up = session.world.actors[victim].actor.position;
                }
            }
            assert_eq!(session.world.actors[player].actor.motion.action, 0x120);
            assert_eq!(session.world.actors[victim].actor.motion.action, 0xb09);
            assert_ne!(session.world.actors[victim].actor.position, picked_up);
            assert_eq!(session.contact.corpses[&root].position, pool);
            let after: usize = drawing
                .scene
                .environment
                .as_ref()
                .unwrap()
                .blood
                .pages()
                .map(|p| p.len())
                .sum();
            assert!(
                after > before,
                "source carrying produced no smear: {before} -> {after}"
            );
            let center = Vec3::from(body.to_array().map(|v| v as f32));
            let eye = center + Vec3::new(2800.0, -5500.0, 4200.0);
            let d = center - eye;
            let camera = crate::debug::camera::Camera {
                position: eye,
                yaw: d.x.atan2(d.z),
                pitch: (-d.y).atan2(d.x.hypot(d.z)),
                fov: 55.0,
            };
            drawing.camera = Some(camera);
            drawing.show_hud = false;
            drawing.update(&session, renderer, None)?;
            drawing.scene.terrain = renderer.upload(&floor);
            drawing.scene.props = renderer.upload(&[]);
            drawing.scene.backgrounds.clear();
            Ok((drawing.scene, camera.source_view(), Vec::new()))
        },
    )
    .unwrap();
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; all native stealth tracks, persistent pools, source-timed extra blood, pause and restore"]
fn native_stealth_blood_pools_and_exaggerated_emissions() {
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut report = Vec::new();
    for hero in 0..3 {
        let (mut session, victim) = crate::tenchu2::native::dismemberment_tests::fixture(hero);
        let graphics = Graphics {
            fog: false,
            asset_pack: false,
            blob_shadows: false,
            blood: crate::settings::Blood {
                amount: 200,
                death_size: 200,
                seconds: 60,
                spurts: 200,
                death_gush: 200,
                gush_seconds: 15,
                marks: u16::MAX,
                ..crate::settings::Blood::modern()
            },
            ..Default::default()
        };
        let vram = session.assets.sprites.vram.clone();
        let initial = session.capture_state().unwrap();
        capture_frame(&vram, &graphics, &output.join(format!("hero-{hero}-persistent.png")), |renderer| {
            let mut drawing = Drawing::new(&session, &graphics, renderer)?;
            let mut floor = render_effects::quad(
                [[-6000.0, 0.0, -6000.0], [6000.0, 0.0, -6000.0], [-6000.0, 0.0, 6000.0], [6000.0, 0.0, 6000.0]],
                [[0.25; 3]; 4], None, 0);
            for vertex in &mut floor { vertex.flags = render_mesh::DOUBLE_SIDED; vertex.normal = [0.0, -1.0, 0.0]; }

            for style in [StealthAttack::Front, StealthAttack::Back, StealthAttack::Right, StealthAttack::Left,
                StealthAttack::Crouching, StealthAttack::Falling, StealthAttack::Drawing] {
                if hero == 2 && style == StealthAttack::Drawing { continue; }
                session.restore_state(&initial)?;
                drawing.wounds = Default::default();
                let mut environment = environment::Environment::new(&session.assets.level, &drawing.models.scenery, &session.assets.resources.math, renderer);
                environment.surfaces = Surfaces::new(&floor);
                drawing.scene.environment = Some(environment);
                drawing.tick(&session, &graphics)?;
                crate::tenchu2::native::dismemberment_tests::variants::start(&mut session, victim, style);
                let mut source_blood = false;
                let mut gush = false;
                let mut drops = false;
                for _ in 0..360 {
                    session.step_world(0, true)?;
                    source_blood |= session.contact.wounds.iter().any(|w| w.owner == victim);
                    let before = postcard::to_allocvec(&session.world).unwrap();
                    drawing.tick(&session, &graphics)?;
                    assert_eq!(postcard::to_allocvec(&session.world).unwrap(), before);
                    let blood = &drawing.scene.environment.as_ref().unwrap().blood;
                    gush |= blood.gush_parts().next().is_some();
                    drops |= blood.has_drops();
                    assert!(!gush || source_blood, "gush preceded authored blood");
                }
                let actor = &session.world.actors[victim].actor;
                assert_eq!(actor.state, State::Dead);
                assert_eq!(actor.motion.loops, i16::MIN, "hero={hero} style={style:?}");
                let root = session.world.instances[victim].rig.root;
                assert!(session.contact.corpses.contains_key(&root));
                let blood = &drawing.scene.environment.as_ref().unwrap().blood;
                let vertices: usize = blood.pages().map(|p| p.len()).sum();
                assert!(vertices > 0, "no persistent pool: hero={hero} style={style:?}");
                assert_eq!(gush, source_blood, "missing optional gush: hero={hero} style={style:?}");
                assert_eq!(drops, source_blood, "missing optional drops: hero={hero} style={style:?}");
                let before = postcard::to_allocvec(&drawing.scene.environment.as_ref().unwrap().capture_state()).unwrap();
                drawing.tick(&session, &graphics)?;
                assert_eq!(postcard::to_allocvec(&drawing.scene.environment.as_ref().unwrap().capture_state()).unwrap(), before);
                let environment = drawing.scene.environment.as_mut().unwrap();
                environment.restore_state(postcard::from_bytes(&before).unwrap());
                assert_eq!(postcard::to_allocvec(&environment.capture_state()).unwrap(), before);
                let original = session.contact.corpses[&root].position;
                session.world.actors[victim].actor.position.x += 2400;
                session.contact.record_corpses(&session.world);
                assert_eq!(session.contact.corpses[&root].position, original, "pool followed moved corpse");
                let saved_pages: Vec<_> = environment.blood.pages().cloned().collect();
                let mut no_emissions = graphics.clone();
                no_emissions.blood.drips = BloodStyle::Off;
                no_emissions.blood.death_gush = 0;
                session.world.tick += 1;
                drawing.tick(&session, &no_emissions)?;
                assert!(drawing.scene.environment.as_ref().unwrap().blood.pages().zip(&saved_pages).all(|(a,b)| bytemuck::cast_slice::<_, u8>(a) == bytemuck::cast_slice::<_, u8>(b)));
                report.push(serde_json::json!({"hero":hero,"style":format!("{style:?}"),"source_blood":source_blood,"gush":gush,"vertices":vertices}));

            }
            let center = Vec3::from(session.world.actors[victim].actor.position.to_array().map(|v| v as f32)) - Vec3::X * 2400.0;
            let eye = center + Vec3::new(2200.0, -2400.0, 2800.0);
            let forward = (center-eye).normalize();
            let camera = crate::debug::camera::Camera { position: eye, yaw:forward.x.atan2(forward.z), pitch:(-forward.y).asin(), fov:50.0 };
            drawing.camera = Some(camera);
            drawing.show_hud = false;
            drawing.update(&session, renderer, None)?;
            drawing.scene.terrain = renderer.upload(&floor);
            drawing.scene.props = renderer.upload(&[]);
            drawing.scene.backgrounds.clear();
            Ok((drawing.scene, camera.source_view(), Vec::new()))
        }).unwrap();
        let pixels = crate::visuals::pack::decode_png(
            &std::fs::read(output.join(format!("hero-{hero}-persistent.png"))).unwrap(),
        )
        .unwrap();
        assert!(
            pixels
                .rgba
                .chunks_exact(4)
                .filter(|p| p[0] > p[1].saturating_add(15) && p[0] > p[2].saturating_add(15))
                .count()
                > 100,
            "capture has no visible blood"
        );
    }
    std::fs::write(
        output.join("stealth-blood.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}
