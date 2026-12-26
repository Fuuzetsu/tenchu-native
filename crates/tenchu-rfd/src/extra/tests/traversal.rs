use super::*;
use crate::{Game, Pad, campaign, extra::source, fixtures};
use glam::Vec3;
use tenchu_assets::model::{Corner, Face, Geometry, Part};

#[test]
#[ignore = "requires RFD disc; isolated wall/pit fixture, not ordinary-play validation"]
fn native_extra_stage_keeps_door_openings_and_resolves_falls() -> Result<()> {
    let panels: Vec<_> = [(-10_000, -1000), (1000, 10_000)]
        .into_iter()
        .map(|(left, right)| Part {
            parent: -1,
            child: -1,
            position: [0, 0, -200],
            geometry: vec![Geometry {
                vertices: vec![
                    [left, 0, 0],
                    [right, 0, 0],
                    [left, -4000, 0],
                    [right, -4000, 0],
                ],
                joints: Vec::new(),
                normals: Vec::new(),
                faces: vec![Face {
                    mode: 0,
                    flags: 1,
                    corners: (0..4)
                        .map(|vertex| Corner {
                            vertex,
                            normal: None,
                            color: [128; 3],
                            uv: [0; 2],
                        })
                        .collect(),
                    texture: None,
                    double_sided: false,
                    translucent: false,
                }],
            }],
        })
        .collect();
    let mut map = super::floor();
    map.surfaces.extend(source::architecture_walls(&panels)?);
    let mut game = Game::open(
        disc("TENCHU_RFD_DISC")?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    game.advance_to_title()?;
    game.start_extra_stage(map, campaign::Hero::Rikimaru, 1)?;
    fixtures::wait_for_mission(
        &mut game,
        campaign::Mission {
            stage: 31,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    for (x, blocked) in [(0., false), (200., true), (-200., true)] {
        for direction in [-1., 1.] {
            let origin = Vec3::new(x, -100., -200. + 200. * direction);
            assert_eq!(
                game.host
                    .collision
                    .segment(origin, Vec3::new(0., 0., -400. * direction), 0x40000, 0.)
                    .is_some(),
                blocked
            );
        }
    }
    let mut ram = game.runtime.memory();
    let actor = ram.read::<u32>(game.host.layout.players)?;
    crate::actors::position::place(&mut ram, actor, [1500., 0., 0.])?;
    let mut died = false;
    for tick in 0..1800 {
        game.tick([Some(Pad::default()), None, None, None])
            .map_err(|e| format!("extra pit tick {tick}: {e}"))?;
        died |= game.state().players[0].health <= 0. || game.state().mode == 5;
        assert!(!game.take_save_change());
        if game.state().mode == 1 && game.state().title_phase == 1 {
            break;
        }
    }
    assert!(died, "fall never resolved: {:?}", game.state());
    assert_eq!(
        game.state().mode,
        1,
        "fall must release the stage: {:?}",
        game.state()
    );
    assert!(game.host.extra.is_none());
    Ok(())
}
