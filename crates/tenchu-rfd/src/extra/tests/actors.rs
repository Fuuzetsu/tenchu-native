use super::*;
use crate::{
    Game, Pad, campaign,
    extra::{Actor, Prepared, Surface, Waypoint},
    fixtures,
};

#[test]
#[ignore = "requires RFD disc; isolated native enemy loading and patrol fixture"]
fn native_extra_stage_loads_rfd_guards_civilians_and_patrols() -> Result<()> {
    let a = [-5000., 0., 5000.];
    let b = [5000., 0., 5000.];
    let c = [-5000., 0., -5000.];
    let d = [5000., 0., -5000.];
    let actors: Vec<_> = [(52, 29), (47, 24), (48, 25), (55, 32), (4, 2), (67, 43)]
        .into_iter()
        .enumerate()
        .map(|(i, (kind, response))| {
            let x = i as f32 * 400. - 1000.;
            Actor {
                source_slot: i,
                source_kind: i as i16,
                kind,
                response,
                start: [x, -1., 1000., 0.],
                patrol: vec![Waypoint {
                    position: [x, 1600.],
                    turn: 0,
                    wait: 30,
                }],
            }
        })
        .collect();
    let mut game = Game::open(
        disc("TENCHU_RFD_DISC")?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    game.advance_to_title()?;
    game.start_extra_stage(
        Prepared {
            name: "Native actor fixture".into(),
            start: [0., -1., -1000., 0.],
            surfaces: [[a, b, c], [c, b, d]]
                .map(|points| Surface {
                    points,
                    uv: [[0., 0.], [1., 0.], [0., 1.]],
                    colors: [0xffff_ffff; 3],
                    flags: 0x20000,
                    texture: "tochi13".into(),
                    visible: true,
                })
                .into(),
            animals: vec![crate::extra::Animal {
                source_slot: 20,
                source_kind: 0xa1,
                kind: tenchu_assets::darkness::animals::Kind::Cat,
                start: [0., 0., -800., 0.],
            }],
            texture_groups: vec!["st00_a00.con".into()],
            textures: Vec::new(),
            actors,
        },
        campaign::Hero::Rikimaru,
        1,
    )?;
    fixtures::wait_for_mission(
        &mut game,
        campaign::Mission {
            stage: 31,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    let roster = 2_586_640;
    let mut maximum = [0f32; 6];
    for tick in 0..480 {
        game.tick([Some(Pad::default()), None, None, None])
            .map_err(|e| format!("native enemy fixture tick {tick}: {e}"))?;
        for (i, distance) in maximum.iter_mut().enumerate() {
            let actor = game.runtime.memory().read::<u32>(roster + i as u32 * 4)?;
            assert_ne!(actor, 0, "missing enemy {i}");
            let p = game.runtime.memory().read::<[f32; 3]>(actor + 32)?;
            *distance = distance.max((p[2] - 1000.).abs());
        }
    }
    assert_eq!(game.state().actors, 6);
    for (i, distance) in maximum.into_iter().enumerate() {
        assert!(
            distance > 100.,
            "actor {i} never followed its native patrol: {distance}"
        );
    }
    let texture = game.host.files.texture("tochi13.dds");
    assert_ne!(texture, 0);
    let mut ram = game.runtime.memory();
    let player = ram.read::<u32>(game.host.layout.players)?;
    ram.write(player + 760, &2u16.to_le_bytes())?;
    for _ in 0..1200 {
        game.tick([Some(Pad::default()), None, None, None])?;
        assert!(!game.take_save_change());
        if game.state().mode == 1 && game.state().title_phase == 1 {
            break;
        }
    }
    assert!(game.host.extra.is_none());
    assert_eq!(game.host.files.texture("tochi13.dds"), 0);
    game.start_mission(campaign::Mission::default())?;
    fixtures::wait_for_mission(&mut game, campaign::Mission::default())?;
    Ok(())
}

#[test]
#[ignore = "requires source discs; inventories actors for explicit replacement mapping"]
fn source_actor_inventory() -> Result<()> {
    use std::collections::BTreeSet;
    let game = tenchu_assets::game::GameAssets::open(disc("TENCHU_DISC")?)?;
    let mut kinds = BTreeSet::new();
    for stage in game.stages()? {
        for layout in 1..=3 {
            kinds.extend(
                tenchu_assets::stage::Layout::load(&game, &stage, layout)?
                    .enemies
                    .into_iter()
                    .map(|a| a.kind),
            );
        }
    }
    eprintln!("T1 layout actor kinds: {kinds:x?}");
    let disc = disc("TENCHU2_DISC")?;
    let mut kinds = BTreeSet::new();
    for layout in tenchu_assets::tenchu2::layout::Layout::available(&disc)? {
        kinds.extend(layout.actors.into_iter().map(|a| a.kind));
    }
    let registry = tenchu_assets::tenchu2::registry::Registry::load(&disc)?;
    for actor in &registry.actors {
        if kinds.contains(&actor.kind) {
            eprintln!(
                "T2 kind {:3} 0x{:02x}: {} weapon {} hp {}",
                actor.kind, actor.kind, actor.model, actor.weapon, actor.health
            );
        }
    }
    Ok(())
}
