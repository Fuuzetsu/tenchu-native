use super::*;
use tenchu_assets::darkness::props::Library;

#[test]
#[ignore = "requires RFD disc; validates the native prop palette used for remakes"]
fn native_scenery_library_preserves_all_disc_meshes() -> Result<()> {
    let disc = disc("TENCHU_RFD_DISC")?;
    let library = Library::open(&disc)?;
    let mut paths = std::collections::BTreeSet::new();
    let mut faces = 0;
    for id in 0..library.catalog.names.props.len() {
        let path = library.catalog.names.prop(id)?;
        if !path.to_ascii_lowercase().ends_with(".msh") || !paths.insert(path.to_ascii_lowercase())
        {
            continue;
        }
        let mesh = library.load(&disc, id)?;
        let triangles = mesh
            .materials
            .iter()
            .map(|m| m.indices.len() / 3)
            .sum::<usize>();
        let mut low = [f32::INFINITY; 3];
        let mut high = [f32::NEG_INFINITY; 3];
        for vertex in &mesh.vertices {
            for axis in 0..3 {
                low[axis] = low[axis].min(vertex.position[axis]);
                high[axis] = high[axis].max(vertex.position[axis]);
            }
        }
        eprintln!(
            "RFD prop {id} {path}: {triangles} triangles; {low:?}..{high:?}; {:?}",
            mesh.materials
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
        );
        faces += triangles;
    }
    assert!(paths.len() > 400);
    assert!(faces > 20_000);
    Ok(())
}

#[test]
#[ignore = "requires RFD disc; native scenery placement and release fixture"]
fn native_props_draw_with_their_rfd_materials_without_changing_collision() -> Result<()> {
    use crate::{Game, Pad, campaign, fixtures};
    use glam::{Mat4, Vec3};
    let disc = disc("TENCHU_RFD_DISC")?;
    let library = Library::open(&disc)?;
    let mut map = floor();
    map.texture_groups = vec!["mapobj00.con".into(), "st00_a00.con".into()];
    for surface in &mut map.surfaces {
        surface.texture = "tochi13".into();
    }
    let collision = map.collision();
    for (id, position) in [(107, [-180., 0., -350.]), (110, [180., 0., -350.])] {
        map.surfaces.extend(crate::extra::scenery::prop(
            &library.load(&disc, id)?,
            Mat4::from_translation(Vec3::from(position)),
        )?);
    }
    assert_eq!(map.collision(), collision);
    let names: std::collections::BTreeSet<_> = map
        .surfaces
        .iter()
        .map(|s| format!("{}.dds", s.texture))
        .collect();
    assert!(map.surfaces.len() > 100);
    let mut game = Game::open(disc, None, Box::new(fixtures::EndMovies))?;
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
    for name in &names {
        assert_ne!(
            game.host.files.texture(name),
            0,
            "Missing native scenery texture {name}"
        );
    }
    for _ in 0..60 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    assert!(
        game.frame()
            .commands
            .iter()
            .filter(|c| matches!(c,
                crate::Command::Draw(d) if d.layer == crate::EffectLayer::OpaqueStage
            ))
            .count()
            >= 3
    );
    let mut ram = game.runtime.memory();
    let player = ram.read::<u32>(game.host.layout.players)?;
    ram.write(player + 760, &2u16.to_le_bytes())?;
    for _ in 0..1200 {
        game.tick([Some(Pad::default()), None, None, None])?;
        if game.state().mode == 1 && game.state().title_phase == 1 {
            break;
        }
    }
    assert_eq!(game.state().mode, 1);
    for name in &names {
        assert_eq!(
            game.host.files.texture(name),
            0,
            "Leaked scenery texture {name}"
        );
    }
    Ok(())
}
