use super::*;
use tenchu_assets::darkness::props::Library;

#[test]
#[ignore = "requires T2/RFD discs; multiple native area meshes and cleanup fixture"]
fn large_tenchu2_construction_uses_multiple_native_area_slots() -> Result<()> {
    use crate::{Game, Pad, campaign, fixtures};
    use tenchu_assets::tenchu2::{layout::Layout, registry::Registry};
    let source = disc("TENCHU2_DISC")?;
    let layout = Layout::load(&source, 189)?;
    let preview =
        crate::extra::source::tenchu2_preview(&source, &layout, &Registry::load(&source)?)?;
    let visible = preview.map.surfaces.iter().filter(|s| s.visible).count();
    assert!(visible > crate::extra::FACES_PER_MESH);
    let textures = preview.map.textures.clone();
    let mut game = Game::open(
        disc("TENCHU_RFD_DISC")?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    game.advance_to_title()?;
    game.start_extra_stage(preview.map, campaign::Hero::Rikimaru, 1)?;
    fixtures::wait_for_mission(
        &mut game,
        campaign::Mission {
            stage: 31,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    assert_eq!(game.host.extra.as_ref().unwrap().meshes, 2);
    let mut buffers = Vec::new();
    let mut vertices = 0;
    for index in 0..2 {
        let mesh = 469056 + index * 153632;
        let ram = game.runtime.memory();
        assert_eq!(ram.read::<u32>(mesh + 4)?, 1);
        let groups = ram.read::<u32>(mesh + 0x1bc)?;
        for group in 0..groups {
            vertices += ram.read::<u32>(mesh + 0x2524 + group * 4)?;
            for slot in [mesh + 0x1c8 + group * 4, mesh + 0x1e0 + group * 4] {
                let buffer = ram.read::<u32>(slot)?;
                assert_ne!(buffer, 0);
                assert_eq!(ram.read::<u32>(buffer)?, 1);
                buffers.push(slot);
            }
        }
    }
    assert_eq!(vertices as usize, visible * 3);
    for _ in 0..60 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    assert!(game.state().players[0].health > 0.);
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
    assert!(!game.take_save_change());
    for texture in textures {
        assert_eq!(game.host.files.texture(&texture.path), 0);
    }
    for index in 0..2 {
        assert_eq!(
            game.runtime
                .memory()
                .read::<u32>(469056 + index * 153632 + 4)?,
            0
        );
    }
    for slot in buffers {
        assert_eq!(game.runtime.memory().read::<u32>(slot)?, 0);
    }
    Ok(())
}

#[test]
#[ignore = "requires T2 disc; construction coverage, not complete missions"]
fn tenchu2_construction_previews_keep_unfinished_coverage_explicit() -> Result<()> {
    use tenchu_assets::tenchu2::{layout::Layout, registry::Registry};
    let disc = disc("TENCHU2_DISC")?;
    let registry = Registry::load(&disc)?;
    let mut errors = Vec::new();
    for layout in Layout::available(&disc)? {
        match crate::extra::source::tenchu2_preview(&disc, &layout, &registry) {
            Ok(preview) => {
                eprintln!(
                    "T2 {} map {}: {} visible planes, {} native materials; unfinished {:?}; special actors {:?}",
                    layout.sequence,
                    layout.map,
                    preview.map.surfaces.iter().filter(|s| s.visible).count(),
                    preview.map.textures.len(),
                    preview.missing_props,
                    preview.special_actors
                );
                if let Err(e) = preview.map.validate() {
                    errors.push(format!("T2 {} map {}: {e}", layout.sequence, layout.map));
                }
            }
            Err(e) => errors.push(format!("T2 {} map {}: {e}", layout.sequence, layout.map)),
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

#[test]
#[ignore = "requires T1 disc; optional source-material images for private scenery review"]
fn gaisen_source_material_inventory() -> Result<()> {
    use tenchu_assets::{pixels::image_id, texture::face_region};
    let game = tenchu_assets::game::GameAssets::open(disc("TENCHU_DISC")?)?;
    let mut written = std::collections::BTreeSet::new();
    for stage in game.stages()? {
        let map = crate::extra::source::GaisenMap::load(&game, stage.id)?;
        let vram = map.textures(&game)?;
        for part in map.geometry(&game)? {
            for geometry in &part.geometry {
                for face in geometry.faces.iter().take_while(|f| f.flags & 1 != 0) {
                    let Some(region) = face_region(&vram, face) else {
                        continue;
                    };
                    let pixels = region.original_pixels(&vram);
                    if pixels.chunks_exact(4).all(|p| p[3] == 0) {
                        continue;
                    }
                    let id = image_id([region.rect[2], region.rect[3]], &pixels);
                    if !written.insert(id.clone()) {
                        continue;
                    }
                    eprintln!("T1 {} {id} {}x{}", stage.id, region.rect[2], region.rect[3]);
                    if let Some(directory) = std::env::var_os("TENCHU_EXTRA_MATERIALS") {
                        let file = std::fs::File::create(
                            std::path::PathBuf::from(directory).join(format!("{id}.png")),
                        )
                        .map_err(|e| e.to_string())?;
                        let mut encoder = png::Encoder::new(
                            file,
                            u32::from(region.rect[2]),
                            u32::from(region.rect[3]),
                        );
                        encoder.set_color(png::ColorType::Rgba);
                        encoder.set_depth(png::BitDepth::Eight);
                        encoder
                            .write_header()
                            .map_err(|e| e.to_string())?
                            .write_image_data(&pixels)
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
        }
    }
    assert!(written.len() > 600);
    Ok(())
}

#[test]
#[ignore = "requires T1/RFD discs; construction palette coverage, not complete missions"]
fn gaisen_construction_previews_keep_unfinished_prop_coverage_explicit() -> Result<()> {
    let game = tenchu_assets::game::GameAssets::open(disc("TENCHU_DISC")?)?;
    let rfd = disc("TENCHU_RFD_DISC")?;
    let library = Library::open(&rfd)?;
    let mut errors = Vec::new();
    for stage in game.stages()? {
        let map = crate::extra::source::GaisenMap::load(&game, stage.id)?;
        match map.preview(&game, &rfd, &library, 0, 1) {
            Ok(preview) => {
                eprintln!(
                    "T1 {}: {} visible planes; unresolved props {:?}",
                    stage.id,
                    preview.map.surfaces.iter().filter(|s| s.visible).count(),
                    preview.missing_props
                );
                if let Err(e) = preview.map.validate() {
                    errors.push(format!("T1 {}: {e}", stage.id));
                }
            }
            Err(e) => errors.push(format!("T1 {}: {e}", stage.id)),
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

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
    map.textures = vec![
        crate::extra::Texture {
            key: "prop_barrel".into(),
            path: "mapobj00.con/taru.dds".into(),
            cutout: false,
        },
        crate::extra::Texture {
            key: "area_barrel".into(),
            path: "st00_a00.con/taru.dds".into(),
            cutout: false,
        },
    ];
    map.surfaces[0].texture = "prop_barrel".into();
    map.surfaces[1].texture = "area_barrel".into();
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
        .map(|s| {
            map.texture(&s.texture)
                .map_or_else(|| format!("{}.dds", s.texture), |t| t.path.clone())
        })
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
    let mut ids = Vec::new();
    for path in ["mapobj00.con/taru.dds", "st00_a00.con/taru.dds", "taru.dds"] {
        let address = game.host.files.texture(path);
        ids.push(crate::Device::texture(&game.runtime.memory(), address)?);
    }
    let images: std::collections::BTreeMap<_, _> = game
        .textures()
        .map(|(id, t)| (id, (t.name.clone(), t.artwork_id())))
        .collect();
    let prop = &images[&ids[0]];
    let area = &images[&ids[1]];
    assert_ne!(ids[0], ids[1]);
    assert_eq!(prop.0.as_deref(), Some("taru.dds"));
    assert_eq!(area.0.as_deref(), Some("taru.dds"));
    assert_ne!(
        prop.1, area.1,
        "These two native barrel textures have different pixels"
    );
    assert_eq!(
        prop.1, images[&ids[2]].1,
        "The retail basename still belongs to the first loaded group"
    );
    for _ in 0..60 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    for &id in &ids[..2] {
        assert!(game.frame().commands.iter().any(|c| matches!(c,
            crate::Command::Draw(d) if d.layer == crate::EffectLayer::OpaqueStage && d.device.textures[0] == id
        )), "A scoped material did not reach the native stage renderer");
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
