use super::Assets;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_layouts() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut maps = std::collections::BTreeMap::new();
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let layout = assets.scenery_layout(&stage).unwrap();
        let mut resident = layout.initial();
        for request in &stage.initial {
            assert_eq!(resident.block(request.bank), Some(request.block));
            assert_eq!(resident.file(request.bank), Some(request.file));
        }
        maps.insert(
            stage.background,
            (0..24).filter(|&i| layout.contains(i)).count(),
        );
        match episode {
            0 => {
                assert_eq!(resident.block(8), Some(100));
                assert_eq!(resident.block(9), Some(110));
                assert!(!resident.load(&layout, 2, 0, 0, u32::MAX));
                assert_eq!(resident, layout.initial());
                let extra = (1 << 8) | (1 << 9) | (1 << 10);
                assert!(resident.load(&layout, 2, 3, 3, extra));
                assert_eq!(resident.block(10), Some(123));
                assert!(resident.load(&layout, 2, 7, 7, extra));
                assert_eq!(resident.block(10), None);
                assert_eq!(resident.block(8), Some(107));
                assert_eq!(resident.block(6), Some(101));
            }
            3 => {
                let entries = layout.entries(3);
                assert_eq!(entries.len(), 4);
                assert_eq!(entries[2].model, 12);
                assert_eq!(entries[3].model, 12);
                resident.install(&entries[2]);
                assert_ne!(resident, layout.initial());
                resident.install(&entries[3]);
                assert_eq!(resident, layout.initial());
            }
            16 => {
                assert!(resident.load(&layout, 0, 12, 12, 0));
                assert!(!resident.load(&layout, 0, 13, 12, 0));
                assert_eq!(resident.file(0), Some(12));
                resident.evict(1);
                assert!(resident.load(&layout, 0, 13, 12, 0));
                assert_eq!(resident.file(0), Some(13));
            }
            _ => {}
        }
    }
    assert_eq!(maps.len(), 17);
    assert_eq!(maps.values().sum::<usize>(), 79);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_geometry() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut counts = [0; 5];
    let mut maps = std::collections::BTreeSet::new();
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let textures = assets.scene_textures(episode).unwrap();
        let sky = textures.iter().find(|texture| texture.slot == 0).unwrap();
        assert_eq!(sky.page, 17);
        assert_eq!(sky.image.size, [256, 256]);
        if !maps.insert(stage.background.clone()) {
            continue;
        }
        let scene = assets.scenery(&stage).unwrap();
        let resident = scene.initial();
        let player = stage.start.position;
        let visible: Vec<_> = scene
            .visible(&resident, &stage, player, 0)
            .map(|i| scene.chunks[i].model)
            .collect();
        assert!(!visible.is_empty(), "no scenery for episode {episode}");
        assert!(
            scene
                .visible(&resident, &stage, player, 0x10)
                .next()
                .is_none()
        );
        if episode == 0 {
            assert_eq!(visible, [1, 2, 6, 8, 9]);
            let first = &scene.chunks[0].batches[0];
            assert_eq!(first.texture, Some(0));
            assert!(!first.translucent);
            assert_eq!(&first.indices[..6], &[0, 1, 2, 0, 2, 3]);
            assert_eq!(first.vertices[1].position, [1353., -1500., -8407.]);
            assert_eq!(first.vertices[1].uv, [1., 0.984375]);
            assert_eq!(first.vertices[1].color, [0.1875, 0.1875, 0.1875, 1.]);
            assert_eq!(scene.texture_names[0], "02iwa2");
            assert_eq!(
                &scene.textures[0].rgba[..8],
                &[93, 93, 93, 255, 122, 122, 121, 255]
            );
        }
        if episode == 15 {
            for (episode, judgment) in [(16, 5), (17, 4)] {
                let stage = assets.stage(episode).unwrap();
                let before = scene.visibility(&stage, stage.start.position, 1, judgment, 2);
                let after = scene.visibility(&stage, stage.start.position, 1, judgment, 3);
                assert_eq!((before.background, before.areas), (0x103, 0x1000));
                assert_eq!((after.background, after.areas), (0xc483c, 0xc00));
                let regular = scene.visibility(&stage, stage.start.position, 0, judgment, 3);
                assert_eq!((regular.background, regular.areas), (0x4090f, 0x60));
            }
        }
        counts[0] += scene.chunks.len();
        counts[1] += scene.textures.len();
        counts[2] += scene
            .textures
            .iter()
            .map(|t| t.rgba.len() / 4)
            .sum::<usize>();
        for chunk in &scene.chunks {
            for batch in &chunk.batches {
                assert!(batch.texture.is_some_and(|i| i < scene.textures.len()));
                assert!(batch.indices.len().is_multiple_of(3));
                assert!(
                    batch
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < batch.vertices.len())
                );
                counts[3] += batch.indices.len() / 3;
                if batch.translucent {
                    counts[4] += batch.indices.len() / 3;
                }
            }
        }
    }
    assert_eq!(counts, [245, 3456, 42862880, 1274493, 205905]);
}
