use super::*;
use crate::{settings::BloodStyle, visuals::surfaces::Surfaces};
use tenchu_core::tenchu2::{actor::State, control::StealthAttack};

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
