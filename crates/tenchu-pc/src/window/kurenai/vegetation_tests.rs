use super::*;
use crate::{
    capture,
    settings::{
        Settings,
        menu::{Item, Page, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    },
    window::kurenai::graphics::{
        Graphics, Scene,
        weather_tests::{checkpoint, step},
    },
};
use std::{collections::BTreeSet, path::Path};
use tenchu_assets::{
    Result,
    kurenai::{player::Hero, scenery::AlphaTest},
};
use tenchu_kurenai::{Assets, mission::Mission, player::View, save::Save};

#[test]
fn kurenai_vegetation_controls() {
    let mut settings = Settings::default();
    let runtime = Runtime::Kurenai;
    let page = Page::ModelRefinement;
    assert!(runtime.pages().contains(&page));
    let rows = rows_for(runtime, page, &settings, &Default::default(), false);
    for item in [Item::FoliageDetail, Item::VegetationVariation] {
        assert!(rows.iter().any(|r| r.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    let rows = rows_for(
        runtime,
        Page::ContactEffects,
        &settings,
        &Default::default(),
        false,
    );
    for item in [Item::FallingLeaves, Item::LeafDensity] {
        assert!(rows.iter().any(|r| r.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    for (preset, detail) in [(MODERN_HIGH, 3), (MODERN_ULTRA, 4)] {
        settings.graphics.set_preset(preset);
        let m = &settings.rendering().graphics.models;
        assert_eq!(m.foliage, detail);
        assert!(m.variation);
        let effects = &settings.rendering().graphics.effects;
        assert!(effects.leaves);
        assert_eq!(effects.leaf_density, if detail == 3 { 70 } else { 100 });
        settings.retro = true;
        let m = &settings.rendering().graphics.models;
        assert_eq!((m.foliage, m.variation), (0, false));
        assert!(!settings.rendering().graphics.effects.leaves);
        settings.retro = false;
    }
    settings.graphics.set_preset(0);
    assert!(!settings.rendering().graphics.effects.leaves);
    let m = &settings.rendering().graphics.models;
    assert_eq!((m.foliage, m.variation), (0, false));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_vegetation_pages() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut names = BTreeSet::new();
    let mut counts = [0; 40];
    for ep in (0..=17).chain(19..=39) {
        let scene = assets.scenery(&assets.stage(ep)?)?;
        for c in &scene.chunks {
            for b in &c.batches {
                let Some(i) = b.texture else { continue };
                let name = &scene.texture_names[i];
                if kind(ep, name).is_none() {
                    continue;
                }
                names.insert(name.clone());
                let image = &scene.textures[i];
                assert!(
                    image.rgba.chunks_exact(4).any(|p| p[3] < 32),
                    "{name} in {ep}"
                );
                assert_eq!((c.alpha, c.flags, c.animated_texture), (0x44, 0, None));
                assert!(matches!(b.test, AlphaTest::Greater(0 | 8 | 64 | 80)));
                assert!(
                    b.vertices
                        .iter()
                        .flat_map(|v| v.uv)
                        .all(|v| (-0.01..1.01).contains(&v))
                );
                counts[usize::from(ep)] += b.indices.len() / 3;
            }
        }
    }
    assert_eq!(names.len(), 137);
    assert_eq!(
        counts,
        [
            17302, 17302, 17302, 4082, 4082, 3054, 3054, 29542, 29542, 0, 0, 20780, 20780, 15090,
            15090, 21726, 21726, 21726, 0, 3022, 3022, 1366, 2644, 1366, 1366, 0, 0, 0, 204, 0,
            4534, 4534, 0, 2644, 2644, 1366, 0, 204, 0, 4534
        ]
    );
    assert_eq!(kind(5, "0ztree07"), Some(Kind::Autumn));
    assert_eq!(kind(15, "0ztree07"), None);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_vegetation_geometry() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut extended = BTreeSet::new();
    for ep in [0, 5, 7, 11, 13, 15, 19] {
        let mut scene = assets.scenery(&assets.stage(ep)?)?;
        let mut source = Mesh::default();
        for c in &scene.chunks {
            for b in &c.batches {
                source.scenery_batch(1, b, c.alpha, Vec3::ZERO, true);
            }
        }
        let base = source.vertices.len();
        let mut view = StageView::new(ep, 1, &mut scene, base);
        let leaves = view.canopies(&source);
        let expected = match ep {
            5 => vec!["0ztree07", "0ztree08", "6ztree07"],
            15 => vec!["7_zha"],
            _ => Vec::new(),
        };
        let names: BTreeSet<_> = leaves
            .keys()
            .map(|&i| scene.texture_names[i - 1].as_str())
            .collect();
        assert_eq!(names, expected.into_iter().collect());
        for (&image, grove) in &leaves {
            let (cells, dark) = match scene.texture_names[image - 1].as_str() {
                "0ztree07" => (12, 0),
                "0ztree08" => (11, 0),
                // The outer two branches in this gorge have zero baked RGB.
                "6ztree07" => (16, 2),
                "7_zha" => (9, 0),
                _ => unreachable!(),
            };
            assert_eq!(grove.len(), cells);
            assert_eq!(grove.iter().filter(|c| c.color == [0.; 3]).count(), dark);
            for c in grove {
                assert!(c.min.cmple(c.max).all());
                assert!(c.max.x - c.min.x <= 10000. && c.max.z - c.min.z <= 10000.);
                assert!(
                    c.color[0] >= c.color[2] && c.color[2] >= 0.,
                    "{ep} {:?}",
                    c.color
                );
            }
        }
        for detail in [1, 4] {
            view.configure_plants(&mut source, detail, true);
            let mut appended = 0;
            for (&image, plant) in &view.plants.textures {
                assert!(plant.patches.windows(2).all(|w| w[0].at < w[1].at));
                for patch in &plant.patches {
                    let at = patch.at as usize;
                    let original = &source.vertices[source.indices[at] as usize];
                    let triangles = patch.indices.len() / 3;
                    assert!(triangles >= 1 && patch.indices.len().is_multiple_of(3));
                    appended += patch.indices.len();
                    if triangles > 1 {
                        extended.insert(plant.kind);
                    }
                    let i = source
                        .batches
                        .partition_point(|b| b.indices.end <= patch.at);
                    let batch = &source.batches[i];
                    assert_eq!(batch.image, image);
                    assert_eq!(
                        Patch::within(&plant.patches, &(patch.at..patch.at + 3)).len(),
                        1
                    );
                    assert!(patch.indices.clone().all(|i| {
                        let v = &source.vertices[i as usize];
                        v.position[3] == 0.
                            && v.cutoff == original.cutoff
                            && v.position
                                .into_iter()
                                .chain(v.uv)
                                .chain(v.color)
                                .all(f32::is_finite)
                    }));
                }
            }
            assert_eq!(base + appended, source.vertices.len());
            assert!(appended > 0 && appended <= 524_288 + source.indices.len());
            view.configure_plants(&mut source, 0, false);
            assert!(
                source
                    .batches
                    .iter()
                    .all(|b| view.plants.patches(b.image).is_empty())
            );
        }
    }
    assert_eq!(
        extended,
        BTreeSet::from([Kind::Autumn, Kind::Leaves, Kind::Shrub, Kind::Grass])
    );
    Ok(())
}

fn changed(a: &[u8], b: &[u8]) -> usize {
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .filter(|(a, b)| a[..3] != b[..3])
        .count()
}

fn valley(
    assets: &Assets<impl tenchu_assets::ReadAt>,
    fields: u32,
) -> Result<(tenchu_kurenai::world::World, Graphics)> {
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let save = Save::default();
    let mut w = save.loadout(Hero::for_episode(5).unwrap()).load_world(
        assets,
        0,
        Mission::new(5, 1),
        &save,
    )?;
    w.enable_coop(assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..fields {
        step(&mut w)?
    }
    w.mission.game.screen = tenchu_kurenai::game::Screen::Playing;
    w.mission.game.hidden = false;
    w.mission.game.fade.alpha = 0.;
    g.options.hud = false;
    g.options.widescreen = true;
    g.options.cinematic = [
        ([1580., -1230., -6590.], [2230., -1420., -5660.]),
        ([2100., -1460., -6880.], [1330., -1350., -6200.]),
    ]
    .map(|(eye, target)| {
        Some((
            View {
                eye: Vec3::from(eye),
                target: Vec3::from(target),
                ..Default::default()
            },
            360.,
        ))
    });
    Ok((w, g))
}

fn draw_valley(
    assets: &Assets<impl tenchu_assets::ReadAt>,
    w: &tenchu_kurenai::world::World,
    g: &mut Graphics,
    tag: &str,
) -> Result<Vec<u8>> {
    let width = if g.options.network_view.is_some() {
        512
    } else {
        1024
    };
    let target = g.gpu.capture_target([width, 288]);
    g.draw(assets, w, &target)?;
    if !tag.is_empty()
        && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
    {
        capture::read_image(
            &g.gpu.device,
            &g.gpu.queue,
            &target,
            &Path::new(&path).join(format!("kurenai-vegetation-{tag}.png")),
        )?;
    }
    capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_vegetation_split() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let (w, mut g) = valley(&assets, 120)?;
    let before = checkpoint(&w)?;
    let draw = |g: &mut Graphics, tag: &str| draw_valley(&assets, &w, g, tag);
    let original = draw(&mut g, "original")?;
    g.options.variation = true;
    let varied = draw(&mut g, "varied")?;
    assert!(changed(&varied, &original) > 500);
    g.options.variation = false;
    let mut previous = Vec::new();
    for (detail, name) in [(1, "fuller"), (2, "dense"), (3, "botanical"), (4, "fine")] {
        g.options.foliage = detail;
        let image = draw(&mut g, name)?;
        for side in 0..2 {
            let changes: usize = image
                .chunks_exact(4096)
                .zip(original.chunks_exact(4096))
                .map(|(x, y)| changed(&x[side * 2048..][..2048], &y[side * 2048..][..2048]))
                .sum();
            assert!(changes > 100, "{name} side {side} pixels {changes}");
        }
        if !previous.is_empty() {
            assert!(changed(&image, &previous) > 100, "{name} matches previous");
        }
        previous = image;
    }
    let Scene::Stage(stage) = &g.scene else {
        unreachable!()
    };
    let active = &stage.projected.plants;
    assert!(active.active);
    for i in 0..2 {
        g.options.network_view = Some(i);
        let local = draw(&mut g, "")?;
        let difference: usize = local
            .chunks_exact(2048)
            .zip(previous.chunks_exact(4096))
            .flat_map(|(x, y)| x.iter().zip(&y[i * 2048..][..2048]))
            .map(|(x, y)| x.abs_diff(*y) as usize)
            .sum();
        assert!(difference < local.len(), "camera {i} error {difference}");
    }
    g.options.network_view = None;
    g.options.foliage = 0;
    assert!(original == draw(&mut g, "")?);
    g.options.foliage = 4;
    assert!(previous == draw(&mut g, "")?);
    assert!(before.bytes()? == checkpoint(&w)?.bytes()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_falling_leaves() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let (mut w, mut g) = valley(&assets, 420)?;
    let state = checkpoint(&w)?;
    let draw = |w: &tenchu_kurenai::world::World, g: &mut Graphics, tag: &str| {
        draw_valley(&assets, w, g, tag)
    };
    let original = draw(&w, &mut g, "native-leaves")?;
    g.options.effects.leaves = true;
    g.options.effects.leaf_density = 0;
    assert!(original == draw(&w, &mut g, "")?);
    g.options.effects.leaf_density = 100;
    let normal = draw(&w, &mut g, "autumn")?;
    g.options.effects.leaf_density = 200;
    let dense = draw(&w, &mut g, "autumn-dense")?;
    for side in 0..2 {
        let changes = |image: &[u8]| {
            image
                .chunks_exact(4096)
                .zip(original.chunks_exact(4096))
                .map(|(x, y)| changed(&x[side * 2048..][..2048], &y[side * 2048..][..2048]))
                .sum::<usize>()
        };
        let count = changes(&normal);
        let more = changes(&dense);
        assert!(
            more > count && count > 20,
            "camera {side} normal {count} dense {more}"
        );
    }
    g.options.motion.wind = 30;
    let windy = draw(&w, &mut g, "autumn-wind")?;
    assert!(changed(&dense, &windy) > 50);
    g.options.motion.wind = 0;
    assert!(dense == draw(&w, &mut g, "")?);
    for i in 0..2 {
        g.options.network_view = Some(i);
        let local = draw(&w, &mut g, "")?;
        let difference: usize = local
            .chunks_exact(2048)
            .zip(dense.chunks_exact(4096))
            .flat_map(|(x, y)| x.iter().zip(&y[i * 2048..][..2048]))
            .map(|(x, y)| x.abs_diff(*y) as usize)
            .sum();
        assert!(difference < local.len(), "camera {i} error {difference}");
    }
    g.options.network_view = None;
    g.options.effects.leaves = false;
    assert!(original == draw(&w, &mut g, "")?);
    assert!(state.bytes()? == checkpoint(&w)?.bytes()?);
    w.mission.game.paused = true;
    for _ in 0..5 {
        step(&mut w)?;
    }
    assert_eq!(w.mission.particles.stage.weather_fields(), 420);
    w.mission.game.paused = false;
    for _ in 0..45 {
        step(&mut w)?;
    }
    w.mission.game.hidden = false;
    g.options.effects.leaves = true;
    let advanced = draw(&w, &mut g, "")?;
    assert!(changed(&dense, &advanced) > 50);
    w.restore(state.decode::<tenchu_kurenai::checkpoint::WorldSnapshot>()?)?;
    assert!(dense == draw(&w, &mut g, "")?);
    Ok(())
}
