use super::*;
use std::{fs, path::Path};
use tenchu_core::terrain::{self, Cursor, NONE};

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("tenchu-map-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample(path: &Path) {
    fs::create_dir(path.join("textures")).unwrap();
    crate::visuals::write_texture(path, "red", [1, 1], &[255, 0, 0, 255]).unwrap();
    fs::write(
        path.join("art.mtl"),
        "newmtl roof\nmap_Kd textures/red.png\n",
    )
    .unwrap();
    fs::write(path.join("art.obj"),
        "mtllib art.mtl\nusemtl roof\nv -90 0 0 1 0 0\nv 90 0 0 0 1 0\nv 0 3 1 0 0 1\nvt 0 0\nvt 1 0\nvt .5 1\nf 1/1 2/2 3/3\n").unwrap();
    fs::write(path.join("collision.obj"),
        "usemtl wood\nv 0 0 0\nv 10 1 0\nv 0 1 10\nf 1 2 3\nusemtl wall\nv 2 4 0\nv 2 0 0\nv 2 0 5\nf 4 5 6\nusemtl vertex_flags\nv 15 0 0 .50588 .00392 0\nv 18 0 0 .50588 .00392 0\nv 15 0 3 .50588 .00392 0\nf -3 -2 -1\n").unwrap();
}

#[test]
fn obj_map_preserves_uvs_colour_and_an_independent_sloped_triangle() -> Result<()> {
    let tmp = Folder::new("sample");
    sample(&tmp.0);
    let files = Files::read_folder(&tmp.0)?;
    let scene = files.scene()?;
    assert!(scene.chunks.len() > 1);
    assert_eq!(scene.textures[1].rgba, [255, 0, 0, 255]);
    let vertices = scene
        .chunks
        .iter()
        .flat_map(|s| &s.triangles)
        .flat_map(|t| t.vertices);
    assert!(
        vertices.clone().any(|v| v.position == [0., -300., 100.]
            && v.color == [0, 0, 128]
            && v.uv == [0.5, 0.])
    );
    for chunk in &scene.chunks {
        for v in chunk.triangles.iter().flat_map(|t| t.vertices) {
            assert!(
                v.position
                    .into_iter()
                    .zip(chunk.position)
                    .all(|(a, b)| (a - f32::from(b)).abs() <= 3200.)
            );
        }
    }
    let collision = Imported::read(&files.collision)?;
    let map = collision.terrain(&[])?;
    let mut c = Cursor::new(&map);
    assert_eq!(
        terrain::level(&map, &mut c, [1000, -1000, 3000].into(), 0)?,
        -400
    );
    assert_eq!(c.attribute, 0x89);
    let surfaces = crate::debug::terrain::surfaces(&map)?;
    assert_eq!(surfaces.len(), 2);
    let hit =
        crate::debug::terrain::pick(&surfaces, Vec3::new(1000., -1000., 3000.), Vec3::Y).unwrap();
    assert_eq!(hit.y, -400);
    assert_eq!(
        terrain::level(&map, &mut c, [9000, -1000, 9000].into(), 0)?,
        NONE
    );
    assert!(
        map.darkness
            .as_ref()
            .unwrap()
            .blocked(&map, [1000, -1200, 1000], [3000, -1200, 1000])
    );
    assert_eq!(
        terrain::level(&map, &mut c, [15500, -100, 500].into(), 0)?,
        0
    );
    assert_eq!(c.attribute, 0x181);
    let first = collision.nodes()[&[0, 0]];
    let edited = collision.terrain(&[Edit {
        key: [0, 0],
        original: first,
        node: Node {
            attributes: 0x281,
            ..first
        },
        geometry: false,
    }])?;
    assert_eq!(
        terrain::level(&edited, &mut c, [1000, -1000, 3000].into(), 0)?,
        -400
    );
    assert_eq!(c.attribute, 0x281);
    fs::write(
        tmp.0.join("art.mtl"),
        "newmtl roof\nmap_Kd ../private.png\n",
    )
    .unwrap();
    assert!(Files::read_folder(&tmp.0).is_err());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_DISC, a registered Tenchu 2 disc and a T3 disc"]
fn obj_map_disc_roundtrip() -> Result<()> {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref())?;
    let exe = tenchu_assets::executable::Executable::new(&assets.executable)?;
    let tmp = Folder::new("discs");
    let mut editor = Editor::new(tmp.0.join("studio.json"));
    editor.ephemeral = true;
    editor.enter(&assets)?;
    sample(&tmp.0);
    editor.import_map(&assets, &tmp.0, false)?;
    let authored = editor.campaign_mission(&assets)?;
    assert!(authored.enemies.is_empty() && authored.placements.is_empty());
    let mut player = tenchu_core::game::Game::new(authored, &exe, 0, 1)?;
    for _ in 0..12 {
        player.step(0)?;
    }
    assert!(player.player().position.y.abs_diff(-666) < 30);
    editor.project.events.push(Default::default());
    let authored = editor.project.clone();
    fs::write(
        tmp.0.join("collision.obj"),
        "v 0 0 0\nv 4 0 0\nv 4 0 4\nv 0 0 4\nusemtl solid_0089\nf 1 2 3 4\n",
    )
    .unwrap();
    editor.import_map(&assets, &tmp.0, true)?;
    let edited = editor.campaign_mission(&assets)?;
    let triangles = &edited.terrain.darkness.as_ref().unwrap().source.triangles;
    assert_eq!(triangles.len(), 2);
    assert!(
        triangles
            .iter()
            .all(|t| t.attributes == FLOOR | WALL | 0x89)
    );
    assert_eq!(editor.project.events, authored.events);
    editor.undo(false);
    assert!(editor.project == authored);
    editor.undo(true);
    let previous = editor.project.clone();
    fs::write(tmp.0.join("collision.obj"), "v 0 0 0\nf 1 2 3\n").unwrap();
    assert!(editor.import_map(&assets, &tmp.0, true).is_err());
    assert!(editor.project == previous);
    let sources = super::super::ui::campaign_sources(&assets)?;
    let exhaustive = std::env::var_os("TENCHU_TEST_ALL_MAPS").is_some();
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (source, label) in sources {
        let key = match source {
            Source::Tenchu { stage, layout: 1 } => (1, 0, stage),
            Source::Tenchu2 { edition, map, .. } => (2, edition as usize, map),
            Source::Tenchu3 { stage, xbox } => (3, xbox as usize, stage as usize),
            _ => continue,
        };
        if !seen.insert((key.0, key.1, if exhaustive { key.2 } else { 0 })) {
            continue;
        }
        eprintln!("Round trip {label}");
        let check = || -> Result<()> {
            let cache = Cache::load(&assets, source, 0)?;
            let initial = cache.initial.clone();
            let original = cache.build(&initial)?;
            let floor = |map: &AreaMap| {
                terrain::level(
                    map,
                    &mut Cursor::new(map),
                    initial.start.into(),
                    terrain::STEP_DOWN | terrain::ALLOW_DEEP,
                )
            };
            let before = floor(&original.terrain)?;
            let game = tenchu_core::game::Game::new(original, &exe, 0, 1)?;
            editor.project.campaign = Some(initial.clone());
            editor.campaign_cache = Some(cache);
            let path = editor.export_map(&game, &tmp.0)?;
            drop(game);
            editor.import_map(&assets, &path, true)?;
            fs::remove_dir_all(path).unwrap();
            assert_eq!(
                initial.start,
                editor.project.campaign.as_ref().unwrap().start
            );
            let data = editor.project.encode()?;
            let saved = Project::decode(&data)?;
            assert!(saved == editor.project);
            editor.campaign_cache = None;
            editor.select(saved, &assets)?;
            let mission = editor.campaign_mission(&assets)?;
            let after = floor(&mission.terrain)?;
            if before.abs_diff(after) > 10 {
                return Err(format!(
                    "Floor mismatch at {:?}: {before} -> {after}",
                    initial.start
                ));
            }
            let scene = mission.darkness.as_ref().unwrap();
            eprintln!(
                "{} chunks, {} textures, {} faces, {} bytes",
                scene.chunks.len(),
                scene.textures.len(),
                editor.campaign_cache.as_ref().unwrap().nodes.len(),
                data.len()
            );
            assert!(!scene.chunks.is_empty() && scene.textures.len() > 1);
            let mut playable = tenchu_core::game::Game::new(mission, &exe, 0, 1)?;
            let models = crate::visuals::models::Models::build(
                &playable.mission,
                &Default::default(),
                &editor.project.graphics,
            )?;
            assert!(models.replacements >= playable.mission.map.len());
            let mesh = crate::render_mesh::stage(&playable.mission, &playable.math, Some(&models));
            if mesh.is_empty() {
                return Err("No opaque geometry".into());
            }
            for _ in 0..12 {
                playable.step(0)?;
            }
            Ok(())
        };
        if let Err(e) = check() {
            eprintln!("Failed {label}: {e}");
            failures.push((label, e));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    for i in 1..=3 {
        assert!(seen.iter().any(|k| k.0 == i), "missing game {i}");
    }
    Ok(())
}
