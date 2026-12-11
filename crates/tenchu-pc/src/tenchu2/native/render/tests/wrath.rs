use super::*;

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_DISC and TENCHU_WOH_DISC; exercises all imported bodies on the three native T2 hero rigs"]
fn wrath_models_on_native_heroes() {
    use crate::settings::Settings;
    use crate::tenchu2::native::models;
    use crate::visuals::appearance::library::Library;
    use std::sync::Arc;
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let source =
        crate::source::open_disc(std::env::var_os("TENCHU_WOH_DISC").unwrap().as_ref()).unwrap();
    let pack = Arc::new(crate::wrath::models::load(&source).unwrap());
    let mut donor = models::donor(&gaisen).unwrap();
    let layouts = tenchu_assets::tenchu2::layout::Layout::available(&disc).unwrap();
    let output = std::env::var_os("TENCHU_WOH_REVIEW").map(std::path::PathBuf::from);
    let library = Library::default();
    for player in 0..3 {
        let sequence = layouts
            .iter()
            .find(|l| match player {
                0 => l.sequence < 100,
                1 => (100..185).contains(&l.sequence),
                _ => l.sequence >= 185,
            })
            .unwrap()
            .sequence;
        let mut session = super::super::super::Session::load(&disc, sequence, 1).unwrap();
        for tick in 0..60 {
            session
                .step(if (30..45).contains(&tick) {
                    tenchu_core::tenchu2::input::UP
                } else {
                    0
                })
                .unwrap();
        }
        let before = serde_json::to_vec(&session.world).unwrap();
        for id in pack.player_models.keys() {
            let settings = Settings {
                player_model: format!("pack:{id}"),
                ..Default::default()
            };
            assert!(
                session
                    .models
                    .sync(
                        &mut session.world,
                        &mut session.assets,
                        &mut donor,
                        &library,
                        &pack,
                        &settings
                    )
                    .unwrap()
            );
            assert_eq!(
                serde_json::to_vec(&session.world).unwrap(),
                before,
                "{id} changes simulation"
            );
        }
        let id = ["woh/00000000", "woh/005648d0", "woh/009c3f90"][player];
        let settings = Settings {
            player_model: format!("pack:{id}"),
            ..Default::default()
        };
        session
            .models
            .sync(
                &mut session.world,
                &mut session.assets,
                &mut donor,
                &library,
                &pack,
                &settings,
            )
            .unwrap();
        if let Some(output) = &output {
            let graphics = Graphics {
                fog: false,
                ..Default::default()
            };
            capture_frame(
                &session.assets.sprites.vram,
                &graphics,
                &output.join(format!("native-t2-{player}.png")),
                |renderer| {
                    let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                    assert!(drawing.models.player.is_some());
                    let actor = &session.world.actors[session.world.player].actor;
                    let center =
                        Vec3::from(actor.position.to_array().map(|v| v as f32)) - Vec3::Y * 900.0;
                    let mut camera =
                        crate::debug::camera::Camera::from_view(session.world.camera.view, 300.0);
                    camera.focus(center, false);
                    drawing.camera = Some(camera);
                    drawing.show_hud = false;
                    drawing.update(&session, renderer, None)?;
                    Ok((drawing.scene, camera.source_view(), Vec::new()))
                },
            )
            .unwrap();
        }
        assert_eq!(serde_json::to_vec(&session.world).unwrap(), before);
    }
}
